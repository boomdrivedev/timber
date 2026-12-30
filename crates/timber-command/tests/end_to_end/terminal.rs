//! A pseudo-terminal of a test's own, the stdin, stdout and stderr of a
//! program, as a person or flume runs it: what it shows is read as it comes,
//! and the test types there, or leaves it with nobody.

use std::fs::File;
use std::io::{Read as _, Write as _};
use std::os::fd::{FromRawFd as _, OwnedFd};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long a program may show nothing that the test waits for.
const LIMIT: Duration = Duration::from_secs(120);

/// A program in a terminal.
pub struct Terminal {
    child: Child,
    keys: File,
    shown: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
}

impl Terminal {
    /// `command` started in a terminal of its own.
    pub fn run(mut command: Command) -> Terminal {
        let (mut leader, mut follower) = (0, 0);
        let opened = unsafe {
            libc::openpty(
                &mut leader,
                &mut follower,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(opened, 0, "{}", std::io::Error::last_os_error());
        let (leader, follower) =
            unsafe { (OwnedFd::from_raw_fd(leader), OwnedFd::from_raw_fd(follower)) };
        command
            .stdin(Stdio::from(follower.try_clone().unwrap()))
            .stdout(Stdio::from(follower.try_clone().unwrap()))
            .stderr(Stdio::from(follower));
        let child = command.spawn().expect("the program runs");
        // The terminal ends for the test once the program and its runs
        // close it, so no copy of it stays here.
        drop(command);

        let shown = Arc::new(Mutex::new(Vec::new()));
        let mut screen = File::from(leader.try_clone().unwrap());
        let kept = shown.clone();
        let reader = std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            // A terminal no one holds any more reads as its end, or as an
            // error on some systems.
            while let Ok(n @ 1..) = screen.read(&mut chunk) {
                kept.lock().unwrap().extend_from_slice(&chunk[..n]);
            }
        });
        Terminal {
            child,
            keys: File::from(leader),
            shown,
            reader,
        }
    }

    /// All that the terminal has shown.
    pub fn shown(&self) -> String {
        String::from_utf8_lossy(&self.shown.lock().unwrap()).into_owned()
    }

    /// Waits until the terminal shows `asked`.
    pub fn waits_for(&mut self, asked: &str) {
        let until = Instant::now() + LIMIT;
        while !self.shown().contains(asked) {
            if let Some(status) = self.child.try_wait().unwrap() {
                panic!("it exited {status} before {asked:?}: {}", self.shown());
            }
            assert!(
                Instant::now() < until,
                "it never showed {asked:?}: {}",
                self.shown()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// `answer` and a newline typed.
    pub fn types(&mut self, answer: &str) {
        writeln!(self.keys, "{answer}").unwrap();
    }

    /// The program's exit, and all that the terminal showed. One that still
    /// runs at the limit is ended, and fails the test with what it showed.
    pub fn ended(mut self) -> (Option<i32>, String) {
        let status = self.exit();
        let shown = self.shown.clone();
        drop(self.keys);
        self.reader.join().unwrap();
        let shown = String::from_utf8_lossy(&shown.lock().unwrap()).into_owned();
        (status.code(), shown)
    }

    fn exit(&mut self) -> ExitStatus {
        let until = Instant::now() + LIMIT;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            if Instant::now() > until {
                self.child.kill().unwrap();
                self.child.wait().unwrap();
                panic!("it still ran at the limit: {}", self.shown());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}
