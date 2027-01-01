//! The hour that a run of an apply may hold its start: from the run's begin,
//! each program that a profile starts is ended when that hour is over, with
//! every process that it started
//! (one-apply-of-an-installation-runs-at-a-time). The hour is counted by a
//! clock that counts the time that the computer sleeps, since the cloud's does.
//!
//! A program of a run leads a process group of its own, which no signal to
//! timber's reaches, so a [`Watcher`] ends that group where timber itself is
//! ended first: nothing else would keep the hour, and a later run could begin
//! beside the program.

use std::cell::RefCell;
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use super::{command, signal_group, Call, Ran, LOOK, OVER};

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
    /// The hour of the run that this thread works for. A command makes its
    /// applies on one thread, one after the other.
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

/// The time left of the run that this thread works for, where one goes on.
pub(crate) fn left() -> Option<Duration> {
    let hour = of_the_run()?;
    Some(hour.until.saturating_sub((hour.clock)()))
}

/// How long ago the run that this thread works for began, also once its hour is
/// over: nothing where none goes on.
pub(crate) fn passed() -> Duration {
    of_the_run().map_or(Duration::ZERO, |hour| {
        ((hour.clock)() + HOUR).saturating_sub(hour.until)
    })
}

/// Whether the hour of the run is over.
pub(crate) fn is_over() -> bool {
    of_the_run().is_some_and(Hour::is_over)
}

/// A small program that ends a process group once timber is gone. It reads a
/// pipe that timber alone holds open: the group's id, and then a word that the
/// group is over. A pipe that closes without that word says that timber ended,
/// however it did, since the system closes it.
struct Watcher {
    child: Child,
    pipe: Option<ChildStdin>,
}

impl Watcher {
    /// What the watcher runs: `kill` of the group, where no word came.
    const SCRIPT: &'static str =
        "read -r group || exit 0; read -r over || kill -s KILL -- \"-$group\"";

    /// A watcher that waits for its group, in a group of its own, so that what
    /// ends timber's does not end it.
    fn new() -> Result<Watcher> {
        let mut child = Command::new("/bin/sh")
            .args(["-c", Watcher::SCRIPT])
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        let pipe = child.stdin.take();
        Ok(Watcher { child, pipe })
    }

    fn tell(&mut self, line: &str) -> Result<()> {
        match &mut self.pipe {
            Some(pipe) => writeln!(pipe, "{line}"),
            None => Ok(()),
        }
    }

    /// Watches the group that `leader` leads.
    fn watches(&mut self, leader: &Child) -> Result<()> {
        self.tell(&leader.id().to_string())
    }

    /// The group is over, so the watcher ends with nothing done. It is told
    /// before its leader is waited for, since until then no other group has its
    /// id.
    fn over(&mut self) {
        // A watcher that is gone has nothing left to end.
        let _ = self.tell("over");
        self.pipe = None;
    }
}

impl Drop for Watcher {
    /// Closes the pipe and waits for the watcher, which ends the group where it
    /// was not told that it is over: also where timber stops waiting for the
    /// program by an error.
    fn drop(&mut self) {
        self.pipe = None;
        let _ = self.child.wait();
    }
}

/// A program that leads a process group of its own, and the watcher of that
/// group where the program is one of a run.
pub(super) struct Leads {
    pub(super) child: Child,
    watcher: Option<Watcher>,
}

impl Leads {
    /// `command`, which leads its group, started, and watched where a run goes
    /// on.
    pub(super) fn start(command: &mut Command) -> Result<Leads> {
        let watcher = of_the_run().map(|_| Watcher::new()).transpose()?;
        let child = command.spawn()?;
        let mut leads = Leads { child, watcher };
        if let Some(watcher) = &mut leads.watcher {
            if let Err(not) = watcher.watches(&leads.child) {
                leads.end()?;
                return Err(not);
            }
        }
        Ok(leads)
    }

    /// How the program exited, once it did; none where it still runs at `until`.
    pub(super) fn exited(&mut self, until: Instant) -> Result<Option<ExitStatus>> {
        while !has_exited(&self.child)? {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            std::thread::sleep(LOOK.min(left));
        }
        self.over().map(Some)
    }

    /// Ends each process of the group, and waits for the program.
    pub(super) fn end(&mut self) -> Result<()> {
        signal_group(&self.child, libc::SIGKILL)?;
        self.over().map(|_| ())
    }

    /// The watcher told that the group is over, and then the program waited for.
    fn over(&mut self) -> Result<ExitStatus> {
        if let Some(watcher) = &mut self.watcher {
            watcher.over();
        }
        self.child.wait()
    }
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
    let mut leads = Leads::start(&mut command)?;
    if let (Some(mut stdin), Some(input)) = (leads.child.stdin.take(), call.input.clone()) {
        std::thread::spawn(move || {
            // A program that exits before it read this says why itself.
            let _ = stdin.write_all(&input);
            let mut input = input;
            zeroize::Zeroize::zeroize(&mut input);
        });
    }
    let stdout = leads.child.stdout.take().map(|pipe| read(pipe, false));
    let stderr = leads
        .child
        .stderr
        .take()
        .map(|pipe| read(pipe, call.terminal));
    let (mut printed, mut said) = (None, None);
    loop {
        // The child is waited for last: until then its id names its group.
        let quiet = closed(stdout.as_ref(), &mut printed)? && closed(stderr.as_ref(), &mut said)?;
        if quiet && has_exited(&leads.child)? {
            let status = leads.over()?;
            return Ok(Ran {
                code: status.code(),
                status: status.to_string(),
                stdout: printed.unwrap_or_default(),
                stderr: said.unwrap_or_default(),
            });
        }
        if hour.is_over() {
            leads.end()?;
            return Err(Error::new(ErrorKind::TimedOut, OVER));
        }
        if let Some(front) = &front {
            front.follow_a_stop(&leads.child)?;
        }
        std::thread::sleep(LOOK);
    }
}

/// Whether `child` exited, asked so that it is still to be waited for and its id
/// names no other process.
fn has_exited(child: &Child) -> Result<bool> {
    // SAFETY: a zeroed `siginfo_t` is a valid one, which `waitid` writes, and
    // `WNOWAIT` leaves the child to be waited for.
    let (answered, info) = unsafe {
        let mut info: libc::siginfo_t = std::mem::zeroed();
        let asked = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
        let answered = libc::waitid(libc::P_PID, child.id(), &raw mut info, asked);
        (answered, info)
    };
    match answered {
        0 => Ok(info.si_signo != 0),
        _ => Err(Error::last_os_error()),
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

    use std::ffi::OsStr;

    use super::super::{fed_within, git_call, within, Tool, OVER};
    use super::*;
    use timber_core::{GitCommand, GitRan};
    use timber_seams::{Seam, SeamError, SeamResult, SharedHistory, Source};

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

    /// The core's git, held to the hour of the run as `started` holds it, and
    /// asked nothing of the git settings of the test's own environment.
    fn git_of_the_run(args: &[&OsStr], env: &[(&str, &OsStr)]) -> Result<GitRan> {
        let mut call = git_call(args, env);
        call.env
            .retain(|(name, _)| !name.to_string_lossy().starts_with("GIT_"));
        within_the_hour(&call, of_the_run().unwrap()).map(GitRan::from)
    }

    /// The refs asked of a remote that never answers, by the core's git: its
    /// ssh starts another program, writes that one's id to `pid` and waits.
    fn asked_of_a_silent_remote(pid: &Path) -> SeamResult<Vec<(String, String)>> {
        let folder = pid.parent().unwrap();
        let (repository, ssh) = (folder.join("repository"), folder.join("ssh"));
        let script = format!("sleep 20 & echo $! > '{}'; wait", pid.display());
        std::fs::write(&ssh, script).unwrap();
        let made = git2::Repository::init(&repository).unwrap();
        let mut config = made.config().unwrap();
        let command = format!("sh '{}'", ssh.display());
        config.set_str("core.sshCommand", &command).unwrap();
        config.set_str("ssh.variant", "simple").unwrap();
        made.remote("origin", "ssh://silent.invalid/app").unwrap();
        let git = GitCommand::run_by(git_of_the_run);
        git.list(&repository, "origin", "refs/timber/root", "the roots")
    }

    // As a limit's own tests, these start `sh`, and git for the core's own: a
    // stand-in ends no process.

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

    /// The core's own git ends at the hour too, with the ssh that it started,
    /// though its remote never answers.
    #[test]
    fn the_cores_git_ends_an_hour_after_the_begin_of_its_run() {
        let folder = tempfile::tempdir().unwrap();
        let pid = folder.path().join("pid");
        WRITTEN.set(pid.clone());
        let (from, long) = (Instant::now(), Duration::from_secs(15));
        begins(over_once_written);
        let ended = asked_of_a_silent_remote(&pid);
        ends();
        let Err(SeamError::Unreadable(not)) = ended else {
            panic!("answered {ended:?}")
        };
        assert_eq!(not.said.as_deref(), Some(OVER));
        let written = std::fs::read_to_string(&pid).unwrap();
        let started: libc::pid_t = written.trim().parse().unwrap();
        // SAFETY: `kill` with no signal asks alone whether the process is there.
        while unsafe { libc::kill(started, 0) } == 0 {
            assert!(from.elapsed() < long, "what the ssh started still runs");
            std::thread::sleep(LOOK);
        }
    }

    /// A program that leads a group of its own and started another, whose id it
    /// writes to `pid`.
    fn leads(pid: &Path) -> Child {
        let script = format!("sleep 20 & echo $! > '{}'; wait", pid.display());
        let mut leads = Command::new("/bin/sh");
        leads.args(["-c", &script]).process_group(0);
        let child = leads.spawn().unwrap();
        while !std::fs::read_to_string(pid).is_ok_and(|pid| pid.ends_with('\n')) {
            std::thread::sleep(LOOK);
        }
        child
    }

    /// The pipe closes with no word, as it does where timber is killed: the
    /// program and what it started end, long before their own 20 seconds.
    #[test]
    fn a_program_ends_with_the_timber_that_started_it() {
        let folder = tempfile::tempdir().unwrap();
        let from = Instant::now();
        let mut child = leads(&folder.path().join("pid"));
        let mut watcher = Watcher::new().unwrap();
        watcher.watches(&child).unwrap();
        drop(watcher);
        let ended = child.wait().unwrap();
        assert_eq!(ended.code(), None, "a signal ends it: {ended}");
        assert!(
            from.elapsed() < Duration::from_secs(15),
            "it was waited for"
        );
    }

    /// A watcher that is told that its group is over ends nothing.
    #[test]
    fn a_watcher_that_is_told_that_its_group_is_over_ends_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let mut child = leads(&folder.path().join("pid"));
        let mut watcher = Watcher::new().unwrap();
        watcher.watches(&child).unwrap();
        watcher.over();
        drop(watcher);
        assert!(child.try_wait().unwrap().is_none(), "the program was ended");
        signal_group(&child, libc::SIGKILL).unwrap();
        child.wait().unwrap();
    }

    /// The variable that names the file for a program's id, in the process that
    /// [`each_program_of_a_run_ends_with_a_timber_that_is_killed`] kills.
    const KILLED: &str = "TIMBER_TEST_KILLED";

    /// The ways a program of a run starts: with a limit, fed with one, with the
    /// hour alone, and as the core's own git.
    const WAYS: [&str; 4] = ["limit", "fed", "hour", "git"];

    /// The process that is killed: it runs a program of a run, in the way that
    /// the variable names, and waits for it.
    fn is_killed(way: &str, pid: &str) {
        let long = Duration::from_secs(20);
        let mut call = sh(&format!("sleep 20 & echo $! > '{pid}'; wait"));
        begins(since_boot);
        if way == "git" {
            let asked = asked_of_a_silent_remote(Path::new(pid));
            panic!("it was not killed: {asked:?}");
        }
        let ran = match way {
            "limit" => within(&call, long),
            "fed" => {
                call.input = Some(b"fed\n".to_vec());
                fed_within(&call, long)
            }
            _ => within_the_hour(&call, of_the_run().unwrap()),
        };
        panic!("it was not killed: {ran:?}");
    }

    /// This test's own program, started again, stands in for a timber that is
    /// killed with no word to anything.
    #[test]
    fn each_program_of_a_run_ends_with_a_timber_that_is_killed() {
        if let Ok(killed) = std::env::var(KILLED) {
            let (way, pid) = killed.split_once(' ').unwrap();
            return is_killed(way, pid);
        }
        let (_, module) = module_path!().split_once("::").unwrap();
        let this = format!("{module}::each_program_of_a_run_ends_with_a_timber_that_is_killed");
        for way in WAYS {
            let folder = tempfile::tempdir().unwrap();
            let pid = folder.path().join("pid");
            let from = Instant::now();
            let long = Duration::from_secs(15);
            let mut timber = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &this])
                .env(KILLED, format!("{way} {}", pid.display()))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let started: libc::pid_t = loop {
                let written = std::fs::read_to_string(&pid).unwrap_or_default();
                if let Some(pid) = written.strip_suffix('\n') {
                    break pid.parse().unwrap();
                }
                assert!(from.elapsed() < long, "{way}: no program started");
                std::thread::sleep(LOOK);
            };
            timber.kill().unwrap();
            timber.wait().unwrap();
            // SAFETY: `kill` with no signal asks alone whether the process is there.
            while unsafe { libc::kill(started, 0) } == 0 {
                assert!(from.elapsed() < long, "{way}: the program still runs");
                std::thread::sleep(LOOK);
            }
        }
    }

    /// A program with a limit has no watcher where no run goes on, and one that
    /// ends by itself in a run answers as it does outside one.
    #[test]
    fn a_program_with_a_limit_answers_in_a_run_as_outside_one() {
        let long = Duration::from_secs(20);
        let call = sh("echo printed; echo warned >&2; exit 3");
        let outside = within(&call, long).unwrap();
        begins(since_boot);
        let inside = within(&call, long).unwrap();
        let ended = within(&sh("sleep 20"), Duration::ZERO).unwrap_err();
        ends();
        assert_eq!(inside, outside);
        assert_eq!(ended.kind(), ErrorKind::TimedOut);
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
