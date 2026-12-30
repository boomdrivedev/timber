//! The hour that a run of an apply may hold its start: from the run's begin,
//! each program that a profile starts is ended when that hour is over, with
//! every process that it started
//! (one-apply-of-an-installation-runs-at-a-time). The hour is counted by a
//! clock that counts the time that the computer sleeps, since the cloud's does.

use std::cell::RefCell;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Duration;

use super::{command, end_group, signal_group, Call, Ran, LOOK, OVER};

/// How long a run may hold its start.
pub(crate) const HOUR: Duration = Duration::from_secs(timber_core::runs::HOUR);

/// A clock: the time since a moment of its own.
pub(crate) type Clock = fn() -> Duration;

/// The time since the computer started, its sleep counted: the wall's clock
/// can be set, and Rust's `Instant` stands still while a Mac sleeps.
pub(crate) fn since_boot() -> Duration {
    #[cfg(target_os = "linux")]
    const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;
    #[cfg(not(target_os = "linux"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` writes one timespec, to the one it is given.
    // Neither clock can be missing on a system that timber is built for.
    unsafe { libc::clock_gettime(CLOCK, &raw mut now) };
    Duration::new(
        u64::try_from(now.tv_sec).unwrap_or_default(),
        u32::try_from(now.tv_nsec).unwrap_or_default(),
    )
}

/// The hour of one run.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hour {
    until: Duration,
    clock: Clock,
}

impl Hour {
    fn is_over(self) -> bool {
        (self.clock)() >= self.until
    }
}

thread_local! {
    /// The hour of the run that this thread works for. A command makes one
    /// apply, on one thread.
    static RUNS: RefCell<Option<Hour>> = const { RefCell::new(None) };
}

/// A run begins now, by `clock`: its hour holds until [`ends`].
pub(crate) fn begins(clock: Clock) {
    let until = clock() + HOUR;
    RUNS.set(Some(Hour { until, clock }));
}

/// The run is over, and no program after it is held to its hour.
pub(crate) fn ends() {
    RUNS.set(None);
}

/// The hour of the run that this thread works for, where one goes on.
pub(super) fn of_the_run() -> Option<Hour> {
    RUNS.with_borrow(|runs| *runs)
}

/// Whether the hour of the run is over.
pub(crate) fn is_over() -> bool {
    of_the_run().is_some_and(Hour::is_over)
}

/// `call` run as a child process until it ended or `hour` is over, and an
/// error of the kind `TimedOut` then. The child leads a process group of its
/// own, which is ended whole. At a terminal that group is the one in front, so
/// the person's keys reach it as they reach any program: an interrupt ends the
/// program, and timber goes on to record how the run ended.
pub(super) fn within_the_hour(call: &Call, hour: Hour) -> Result<Ran> {
    if hour.is_over() {
        return Err(Error::new(
            ErrorKind::TimedOut,
            "the hour of its run was over, so timber did not start it",
        ));
    }
    let front = Front::of_timber();
    let mut command = command(call);
    command.process_group(0).stderr(Stdio::piped());
    if call.terminal {
        command.stdin(Stdio::inherit()).stdout(Stdio::inherit());
    } else {
        let fed = call.input.is_some();
        command
            .stdin(if fed { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped());
    }
    if let Some(front) = &front {
        let terminal = front.terminal.as_raw_fd();
        // SAFETY: the closure runs in the child before its program and calls
        // only `getpid`, `signal` and `tcsetpgrp`, each async-signal-safe.
        unsafe {
            command.pre_exec(move || give(terminal, libc::getpid()));
        }
    }
    let mut child = command.spawn()?;
    if let (Some(mut stdin), Some(input)) = (child.stdin.take(), call.input.clone()) {
        std::thread::spawn(move || {
            // A program that exits before it read this says why itself.
            let _ = stdin.write_all(&input);
            let mut input = input;
            zeroize::Zeroize::zeroize(&mut input);
        });
    }
    let stdout = child.stdout.take().map(|pipe| read(pipe, false));
    let stderr = child.stderr.take().map(|pipe| read(pipe, call.terminal));
    let (mut printed, mut said) = (None, None);
    loop {
        // The child is waited for last: until then its id names its group.
        if closed(stdout.as_ref(), &mut printed)? && closed(stderr.as_ref(), &mut said)? {
            if let Some(status) = child.try_wait()? {
                return Ok(Ran {
                    code: status.code(),
                    status: status.to_string(),
                    stdout: printed.unwrap_or_default(),
                    stderr: said.unwrap_or_default(),
                });
            }
        }
        if hour.is_over() {
            end_group(&mut child)?;
            return Err(Error::new(ErrorKind::TimedOut, OVER));
        }
        if let Some(front) = &front {
            front.follow_a_stop(&child)?;
        }
        std::thread::sleep(LOOK);
    }
}

/// What `pipe` gives until it closes, read apart from the run and, where it is
/// `shown`, copied to timber's own stderr as it comes.
fn read(mut pipe: impl Read + Send + 'static, shown: bool) -> Receiver<Result<Vec<u8>>> {
    let (tells, told) = channel();
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut chunk = [0u8; 8192];
        let whole = loop {
            match pipe.read(&mut chunk) {
                Ok(0) => break Ok(kept),
                Ok(n) => {
                    if shown {
                        let mut stderr = std::io::stderr().lock();
                        let _ = stderr.write_all(&chunk[..n]).and_then(|()| stderr.flush());
                    }
                    kept.extend_from_slice(&chunk[..n]);
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => break Err(e),
            }
        };
        // No one waits for it once the hour is over.
        let _ = tells.send(whole);
    });
    told
}

/// Whether the pipe that `told` tells of closed, what it gave then in `held`.
fn closed(told: Option<&Receiver<Result<Vec<u8>>>>, held: &mut Option<Vec<u8>>) -> Result<bool> {
    let Some(told) = told.filter(|_| held.is_none()) else {
        return Ok(true);
    };
    match told.try_recv() {
        Ok(whole) => {
            *held = Some(whole?);
            Ok(true)
        }
        Err(TryRecvError::Empty) => Ok(false),
        Err(TryRecvError::Disconnected) => Err(Error::other("the read of its output ended")),
    }
}

/// Puts the process group `group` in front at `terminal`.
fn give(terminal: libc::c_int, group: libc::pid_t) -> Result<()> {
    // SAFETY: each call takes integers alone. A group that is not in front is
    // stopped by SIGTTOU where it changes that, so it is ignored for the call.
    unsafe {
        let before = libc::signal(libc::SIGTTOU, libc::SIG_IGN);
        let given = libc::tcsetpgrp(terminal, group);
        let said = Error::last_os_error();
        libc::signal(libc::SIGTTOU, before);
        if given == 0 {
            Ok(())
        } else {
            Err(said)
        }
    }
}

/// timber's terminal while a program of the run is in front there, given back
/// to timber's own group at the end.
struct Front {
    terminal: File,
    timber: libc::pid_t,
}

impl Front {
    /// None where timber has no terminal, or is not in front there itself.
    fn of_timber() -> Option<Front> {
        let terminal = File::options()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .ok()?;
        // SAFETY: `getpgrp` and `tcgetpgrp` take and answer integers alone.
        let (timber, front) = unsafe { (libc::getpgrp(), libc::tcgetpgrp(terminal.as_raw_fd())) };
        (front == timber).then_some(Front { terminal, timber })
    }

    /// Where the person stopped `child`, as Ctrl-Z does, timber stops with it,
    /// so the shell takes the terminal back, and both go on together.
    fn follow_a_stop(&self, child: &Child) -> Result<()> {
        // SAFETY: a zeroed `siginfo_t` is a valid one, which `waitid` writes.
        // It asks for a stop alone, so the child's exit is left to `try_wait`.
        let stopped = unsafe {
            let mut info: libc::siginfo_t = std::mem::zeroed();
            let asked = libc::WSTOPPED | libc::WNOHANG;
            libc::waitid(libc::P_PID, child.id(), &raw mut info, asked) == 0 && info.si_signo != 0
        };
        if !stopped {
            return Ok(());
        }
        let terminal = self.terminal.as_raw_fd();
        give(terminal, self.timber)?;
        // SAFETY: `raise` takes an integer. timber goes on from here once the
        // shell continues it.
        unsafe { libc::raise(libc::SIGSTOP) };
        let group = libc::pid_t::try_from(child.id()).map_err(Error::other)?;
        // Continued in the background, the program is not put in front.
        // SAFETY: `tcgetpgrp` takes and answers integers alone.
        if unsafe { libc::tcgetpgrp(terminal) } == self.timber {
            give(terminal, group)?;
        }
        signal_group(child, libc::SIGCONT)
    }
}

impl Drop for Front {
    fn drop(&mut self) {
        let _ = give(self.terminal.as_raw_fd(), self.timber);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    use super::super::{Tool, OVER};
    use super::*;
    use timber_seams::{Seam, Source};

    thread_local! {
        static NOW: Cell<Duration> = const { Cell::new(Duration::ZERO) };
    }

    /// The test's own clock, which no time that passes moves.
    fn given() -> Duration {
        NOW.get()
    }

    thread_local! {
        /// The file that a test's program writes once it started another.
        static WRITTEN: RefCell<PathBuf> = const { RefCell::new(PathBuf::new()) };
    }

    /// The test's own clock, at the hour's end once that file is written.
    fn over_once_written() -> Duration {
        let written = WRITTEN.with_borrow(|file| std::fs::read_to_string(file));
        match written.is_ok_and(|pid| pid.ends_with('\n')) {
            true => HOUR,
            false => Duration::ZERO,
        }
    }

    fn sh(script: &str) -> Call {
        let sh = Tool::new("sh", Source::new(Seam::Target, "sh"));
        sh.call(Some(Path::new("/")), &["-c", script], &[], &[])
    }

    // As a limit's own tests, these start `sh`: a stand-in ends no process.

    #[test]
    fn a_run_ends_its_programs_an_hour_after_its_begin() {
        let folder = tempfile::tempdir().unwrap();
        let pid = folder.path().join("pid");
        WRITTEN.set(pid.clone());
        let script = format!("sleep 20 & echo $! > '{}'; wait", pid.display());
        let from = Instant::now();
        let long = Duration::from_secs(20);
        begins(over_once_written);
        let ended = within_the_hour(&sh(&script), of_the_run().unwrap()).unwrap_err();
        assert!(is_over());
        ends();
        assert_eq!(ended.kind(), ErrorKind::TimedOut);
        assert_eq!(ended.to_string(), OVER);
        let started: libc::pid_t = std::fs::read_to_string(&pid)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // The process it started is no child of this one, so the system
        // reaps it, a moment after its end.
        // SAFETY: `kill` with no signal asks alone whether the process is there.
        while unsafe { libc::kill(started, 0) } == 0 {
            assert!(from.elapsed() < long, "the process it started still runs");
            std::thread::sleep(LOOK);
        }
        assert!(from.elapsed() < long, "the program was waited for");
    }

    /// The clock, not the time that passes here, says when the hour is over:
    /// 50 minutes that the computer slept count.
    #[test]
    fn an_hour_counts_the_time_that_the_computer_slept() {
        NOW.set(Duration::from_secs(100));
        begins(given);
        assert!(!is_over());
        NOW.set(NOW.get() + Duration::from_secs(50 * 60));
        assert!(!is_over());
        NOW.set(NOW.get() + Duration::from_secs(10 * 60));
        assert!(is_over());
        ends();
    }

    #[test]
    fn a_program_that_ends_within_the_hour_answers_what_it_printed_and_its_exit() {
        begins(since_boot);
        let hour = of_the_run().unwrap();
        ends();
        let mut call = sh("read -r a; echo \"$a\"; echo warned >&2; exit 3");
        call.input = Some(b"fed\n".to_vec());
        let ran = within_the_hour(&call, hour).unwrap();
        assert_eq!(ran, Ran::exited(3, "fed\n", "warned\n"));
    }

    #[test]
    fn the_clock_of_a_run_goes_forward() {
        assert!(since_boot() > Duration::ZERO);
    }
}
