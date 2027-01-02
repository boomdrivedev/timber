//! A pseudo-terminal of a test's own, the stdin, stdout and stderr of a
//! program, as a person or flume runs it: what it shows is read as it comes,
//! and the test types there, or leaves it with nobody.

use std::fs::File;
use std::io::{Read as _, Write as _};
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long a program may show nothing that the test waits for.
const LIMIT: Duration = Duration::from_secs(120);

/// How a terminal stands: its input, output, control and local modes, and
/// how many bytes typed there wait for the next program to read them.
#[derive(Debug, PartialEq, Eq)]
pub struct Stands {
    modes: [libc::tcflag_t; 4],
    unread: libc::c_int,
}

impl Stands {
    /// Whether the terminal shows what is typed.
    pub fn shows_what_is_typed(&self) -> bool {
        self.modes[3] & libc::ECHO != 0
    }
}

/// A program in a terminal.
pub struct Terminal {
    child: Child,
    keys: File,
    /// The program's side of the terminal, by which a test reads its state.
    side: OwnedFd,
    shown: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
}

impl Terminal {
    /// `command` started in a terminal of its own.
    pub fn run(mut command: Command) -> Terminal {
        let (mut leader, mut follower) = (0, 0);
        // Wide enough that no question of a test's is broken over two lines.
        let mut size = libc::winsize {
            ws_row: 50,
            ws_col: 200,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let opened = unsafe {
            libc::openpty(
                &mut leader,
                &mut follower,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            )
        };
        assert_eq!(opened, 0, "{}", std::io::Error::last_os_error());
        let (leader, follower) =
            unsafe { (OwnedFd::from_raw_fd(leader), OwnedFd::from_raw_fd(follower)) };
        let side = follower.try_clone().unwrap();
        command
            .stdin(Stdio::from(follower.try_clone().unwrap()))
            .stdout(Stdio::from(follower.try_clone().unwrap()))
            .stderr(Stdio::from(follower));
        let child = command.spawn().expect("the program runs");
        // The terminal ends for the test once the program and its runs
        // close it, and `ended` the side kept here, so no other copy stays.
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
            side,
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

    /// `text` pasted, with no newline after it.
    pub fn pastes(&mut self, text: &str) {
        self.keys.write_all(text.as_bytes()).unwrap();
    }

    /// How the terminal stands now.
    pub fn stands(&self) -> Stands {
        let side = self.side.as_raw_fd();
        let mut unread = 0;
        // SAFETY: `side` is open, a termios of zeros is a value of its type,
        // and each call writes to the one place it is given.
        let modes = unsafe {
            let mut modes: libc::termios = std::mem::zeroed();
            assert_eq!(libc::tcgetattr(side, &mut modes), 0);
            assert_eq!(libc::ioctl(side, libc::FIONREAD, &mut unread), 0);
            modes
        };
        // The system sets PENDIN by itself as it takes up lines again.
        let local = modes.c_lflag & !libc::PENDIN;
        Stands {
            modes: [modes.c_iflag, modes.c_oflag, modes.c_cflag, local],
            unread,
        }
    }

    /// Sends the program `signal`.
    pub fn signals(&self, signal: libc::c_int) {
        let id = libc::pid_t::try_from(self.child.id()).unwrap();
        // SAFETY: `kill` takes two integers. The child is not reaped, so its
        // id names no other process.
        assert_eq!(unsafe { libc::kill(id, signal) }, 0);
    }

    /// The program's exit, and all that the terminal showed. One that still
    /// runs at the limit is ended, and fails the test with what it showed.
    pub fn ended(mut self) -> (Option<i32>, String) {
        let status = self.exit();
        let shown = self.shown.clone();
        drop(self.side);
        drop(self.keys);
        self.reader.join().unwrap();
        let shown = String::from_utf8_lossy(&shown.lock().unwrap()).into_owned();
        (status.code(), shown)
    }

    /// How the program exited, waited for until the limit.
    pub fn exit(&mut self) -> ExitStatus {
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
