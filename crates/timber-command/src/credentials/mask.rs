//! The masks that a job asks timber's action for: one for each line of each key
//! that timber read for its apply, and one for the Base64 of a key of more lines, so that no program that repeats a key shows it
//! in the job's log (no-tool-repeats-a-secret-or-a-private-name). timber reads the
//! keys itself, so the action knows none of them until it is asked.
//!
//! timber prints no key, since what it prints is no command of the job: GitHub
//! would show such a line and mask nothing. It asks over a socket that the action
//! opened for this alone, whose number the job's variable [`MASKS`] gives. For each
//! line timber writes `mask <the line in Base64>` and a newline, and waits for
//! `masked` and a newline before it goes on. No program that timber starts has the
//! socket or the variable.

use std::ffi::OsString;
use std::io::{ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::fd::{FromRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use timber_seams::{is_too_short_to_hide, lines_of_a_key};
use zeroize::Zeroizing;

use crate::profiles::setup::kept::in_a_job;

/// The variable that holds the number of the open socket.
pub const MASKS: &str = "TIMBER_MASKS_FD";

/// How long the action has for each answer.
const WAIT: Duration = Duration::from_secs(10);

/// The most that an answer holds.
const LONGEST: usize = 64;

/// The socket that this job's action opened, or why there is none.
static TAKEN: OnceLock<Result<UnixStream, String>> = OnceLock::new();

/// In a job, the socket taken and [`MASKS`] taken out of this process's variables;
/// nothing outside a job. `main` calls it before any thread or program starts.
pub fn take() {
    if !in_a_job(&|name: &str| std::env::var_os(name)) {
        return;
    }
    let number = std::env::var_os(MASKS);
    std::env::remove_var(MASKS);
    let _ = TAKEN.set(opened(number));
}

/// The socket of the number `number`, closed from now on for each program that
/// timber starts.
fn opened(number: Option<OsString>) -> Result<UnixStream, String> {
    let Some(number) = number else {
        return Err(format!(
            "timber's action gave no {MASKS}, through which timber asks it to hide each key in \
             the job's log: an older action, or a workflow with a step of its own. Take the \
             newest timber-action, with `timber init actions --force`"
        ));
    };
    let wrong = || format!("the job's {MASKS} is {number:?}, which is no open socket of timber's");
    let socket: RawFd = number
        .to_str()
        .and_then(|number| number.parse().ok())
        .filter(|number| *number > 2)
        .ok_or_else(wrong)?;
    // SAFETY: it changes a flag of the descriptor and no memory, and fails where
    // none is open.
    if unsafe { libc::fcntl(socket, libc::F_SETFD, libc::FD_CLOEXEC) } == -1 {
        return Err(wrong());
    }
    // SAFETY: it is open, and the action gave it to timber, which takes it once.
    let socket = UnixStream::from(unsafe { OwnedFd::from_raw_fd(socket) });
    // Only a socket has an address.
    socket.local_addr().map_err(|_| wrong())?;
    socket.set_nonblocking(false).map_err(|_| wrong())?;
    Ok(socket)
}

/// Who masks a job's keys.
pub struct Masks {
    /// The socket to the action, or why there is none.
    to: Result<UnixStream, String>,
    wait: Duration,
}

impl Masks {
    /// The action of this job, once [`take`] took its socket.
    pub fn bound() -> Masks {
        let to = match TAKEN.get() {
            Some(Ok(socket)) => socket.try_clone().map_err(|not| not.to_string()),
            Some(Err(not)) => Err(not.clone()),
            None => opened(None),
        };
        Masks { to, wait: WAIT }
    }

    /// The one at the other end of `to`, which has `wait` for each answer.
    #[cfg(test)]
    pub(crate) fn over(to: UnixStream, wait: Duration) -> Masks {
        Masks { to: Ok(to), wait }
    }

    /// Why no key can be masked, asked before one is read.
    pub fn ready(&self) -> Result<(), String> {
        self.to.as_ref().map(|_| ()).map_err(Clone::clone)
    }

    /// Each line of `value`, without the spaces around it, masked, and of a value of
    /// more lines the Base64 of the whole, which is that of no line: as it is, and
    /// as a variable holds it. Or why one may not be. A line of fewer than four
    /// characters is left ([`lines_of_a_key`]), and so is a whole value of so few.
    /// The words hold nothing of the value.
    pub fn ask(&self, value: &[u8]) -> Result<(), String> {
        let to = self.to.as_ref().map_err(Clone::clone)?;
        let of_more_lines = value
            .trim_ascii()
            .iter()
            .any(|b| matches!(b, b'\n' | b'\r'));
        let mut whole: Vec<Zeroizing<String>> = Vec::new();
        if of_more_lines && !is_too_short_to_hide(value) {
            for written in [value.trim_ascii_end(), value] {
                let written = Zeroizing::new(STANDARD.encode(written));
                if !whole.contains(&written) {
                    whole.push(written);
                }
            }
        }
        let mut lines = lines_of_a_key(value);
        lines
            .try_for_each(|line| self.one(to, line))
            .and_then(|()| {
                let mut whole = whole.iter();
                whole.try_for_each(|text| self.one(to, text.as_bytes()))
            })
            .map_err(|not| {
                // A late answer would count for the next line.
                let _ = to.shutdown(Shutdown::Both);
                format!("timber's action masked no key in the job's log: {not}")
            })
    }

    /// `line` masked by the other end of `to`.
    fn one(&self, mut to: &UnixStream, line: &[u8]) -> Result<(), String> {
        let until = Instant::now() + self.wait;
        let failed = |not: std::io::Error| match not.kind() {
            ErrorKind::WouldBlock | ErrorKind::TimedOut => {
                format!("there was no answer in {} seconds", self.wait.as_secs())
            }
            // macOS answers so where the other end is closed.
            ErrorKind::InvalidInput => "it closed the socket".into(),
            _ => format!("its socket failed: {not}"),
        };
        let line = Zeroizing::new(STANDARD.encode(line));
        let asked = Zeroizing::new(format!("mask {}\n", *line));
        to.set_write_timeout(Some(self.wait)).map_err(failed)?;
        to.write_all(asked.as_bytes()).map_err(failed)?;

        let mut answer = Vec::new();
        while answer.last() != Some(&b'\n') && answer.len() < LONGEST {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(failed(ErrorKind::TimedOut.into()));
            }
            to.set_read_timeout(Some(left)).map_err(failed)?;
            let mut byte = [0];
            match to.read(&mut byte) {
                Ok(0) => return Err("it closed the socket".into()),
                Ok(_) => answer.push(byte[0]),
                Err(not) if not.kind() == ErrorKind::Interrupted => {}
                Err(not) => return Err(failed(not)),
            }
        }
        match answer.as_slice() {
            b"masked\n" => Ok(()),
            _ => Err("it gave another answer than `masked`".into()),
        }
    }
}

/// The action's side for a test: what it was asked to mask, in order, each told to
/// `asked`, and `answer` for each.
#[cfg(test)]
pub(crate) fn answering(
    answer: &'static str,
    mut asked: impl FnMut(&str) + Send + 'static,
) -> Masks {
    use std::io::BufRead;

    let (timbers, actions) = UnixStream::pair().unwrap();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(actions.try_clone().unwrap()).lines() {
            let Ok(line) = line else { return };
            let line = line.strip_prefix("mask ").expect("timber asks for a mask");
            let line = STANDARD.decode(line).expect("the line in Base64");
            asked(&String::from_utf8(line).unwrap());
            if (&actions).write_all(answer.as_bytes()).is_err() {
                return;
            }
        }
    });
    Masks::over(timbers, WAIT)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    fn asked(value: &str) -> Vec<String> {
        let log = Arc::new(Mutex::new(Vec::new()));
        let kept = log.clone();
        let masks = answering("masked\n", move |line| {
            kept.lock().unwrap().push(line.to_string());
        });
        masks.ask(value.as_bytes()).unwrap();
        let asked = log.lock().unwrap().clone();
        asked
    }

    // Requirement: A job has each key masked before a program has it

    #[test]
    fn each_line_of_a_key_has_a_mask_of_its_own() {
        assert_eq!(asked("cf-made-up\n"), ["cf-made-up"]);
        let lines = asked("-----BEGIN-----\r\n  bWFkZQ== \n\n \n::up%25\rlast");
        assert_eq!(
            lines[..4],
            ["-----BEGIN-----", "bWFkZQ==", "::up%25", "last"]
        );
        assert_eq!(asked(" \n"), [""; 0]);
    }

    /// GitHub masks the Base64 of each line, and the Base64 of the whole key is that
    /// of no line. A file of the key ends with a line's end, and its variable with
    /// none.
    #[test]
    fn a_key_of_two_lines_is_masked_as_one_base64() {
        let base64 = |text: &str| STANDARD.encode(text);
        assert_eq!(
            asked("made\nup-too\n"),
            [
                "made",
                "up-too",
                &base64("made\nup-too"),
                &base64("made\nup-too\n")
            ]
        );
        assert_eq!(
            asked("made\nup-too"),
            ["made", "up-too", &base64("made\nup-too")]
        );
    }

    /// A mask of `{` would put `***` all over the log.
    #[test]
    fn a_short_line_of_a_key_has_no_mask_of_its_own() {
        let json = "{\n  \"key\": \"made-up\"\n}";
        assert_eq!(
            asked(json),
            ["\"key\": \"made-up\"", &STANDARD.encode(json)]
        );
        for short in ["abc", "443\n", "a\nb"] {
            assert_eq!(asked(short), [""; 0], "the whole key is short");
        }
    }

    /// A late answer would count for the next key, so after one failure the socket
    /// takes no other.
    #[test]
    fn a_key_with_no_answer_or_another_is_not_masked() {
        let silent = || {
            let (timbers, actions) = UnixStream::pair().unwrap();
            let wait = Duration::from_millis(1);
            (Masks::over(timbers, wait), Some(actions))
        };
        let gone = || {
            let (timbers, _) = UnixStream::pair().unwrap();
            (Masks::over(timbers, WAIT), None)
        };
        let other = || (answering("no\n", |_| ()), None);
        for (made, said) in [
            (silent(), "no answer"),
            (gone(), "socket"),
            (other(), "another answer"),
        ] {
            let (masks, actions) = made;
            let not = masks.ask(b"made-up").unwrap_err();
            assert!(not.contains(said), "no {said} in {not}");
            assert!(!not.contains("made-up"), "{not}");
            if let Some(mut actions) = actions {
                let _ = actions.write_all(b"masked\n");
            }
            masks.ask(b"made-up-too").unwrap_err();
        }
    }

    // Requirement: A job whose action can mask no key reads none

    #[test]
    fn no_socket_says_what_to_update() {
        let not = opened(None).unwrap_err();
        for part in [MASKS, "timber-action", "`timber init actions --force`"] {
            assert!(not.contains(part), "no {part} in {not}");
        }
        for number in ["", "x", "-1", "2", "1000000"] {
            let not = opened(Some(number.into())).unwrap_err();
            assert!(not.contains(MASKS), "{not}");
        }
    }

    /// Node gives the socket without the flag that closes it for a program.
    #[test]
    fn no_program_that_timber_starts_has_the_socket() {
        use std::os::fd::{AsRawFd, IntoRawFd};

        let (timbers, _actions) = UnixStream::pair().unwrap();
        let socket = timbers.into_raw_fd();
        // SAFETY: the descriptor is this test's own, and open.
        assert_eq!(unsafe { libc::fcntl(socket, libc::F_SETFD, 0) }, 0);
        let taken = opened(Some(socket.to_string().into())).unwrap();
        // SAFETY: as above, and `taken` holds it.
        let flags = unsafe { libc::fcntl(taken.as_raw_fd(), libc::F_GETFD) };
        assert_eq!(flags, libc::FD_CLOEXEC);
    }
}
