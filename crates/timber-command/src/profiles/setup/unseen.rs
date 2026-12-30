//! The terminal showing nothing that is typed, from before `timber init`
//! looks at anything until it ends. The setup looks for some seconds before
//! it asks, and a person who pastes a key meanwhile would leave it in the
//! window and its history (no-tool-repeats-a-secret-or-a-private-name).
//!
//! The terminal is put back as it was at each end: where [`Unseen`] drops,
//! and where a signal that can be caught ends the process, whether timber is
//! at a question or not. What was typed and not read is dropped there, since
//! the shell that reads the terminal next would show it, and before each
//! question, since a person who sees nothing of a paste pastes it again.
//!
//! The handlers of the signals call only what POSIX lets a handler call:
//! `tcgetattr`, `tcsetattr`, `tcflush`, `tcgetpgrp`, `getpgrp`, `write` and
//! `raise`, beside atomics.

use std::io;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

use libc::{c_int, termios, STDERR_FILENO, STDIN_FILENO};

/// How the terminal was before it was hushed; null while it is not. What it
/// names is never freed, since a handler may be reading it.
static BEFORE: AtomicPtr<termios> = AtomicPtr::new(ptr::null_mut());

/// Whether a question stands, which `inquire` asks with the paste of a
/// terminal in brackets and, while it draws, with the cursor hidden.
static ASKING: AtomicBool = AtomicBool::new(false);

/// Brackets around a paste turned off, and the cursor shown.
const NO_QUESTION: &[u8] = b"\x1b[?2004l\x1b[?25h";

/// The signals that end a process by default and that it can catch.
const ENDS: [c_int; 8] = [
    libc::SIGHUP,
    libc::SIGINT,
    libc::SIGQUIT,
    libc::SIGTERM,
    libc::SIGABRT,
    libc::SIGALRM,
    libc::SIGUSR1,
    libc::SIGUSR2,
];

/// The terminal on stdin shows nothing typed until this drops.
#[must_use]
pub struct Unseen(());

impl Unseen {
    /// The terminal on stdin hushed, and put back at each end of timber.
    pub fn begin() -> io::Result<Unseen> {
        let before = modes()?;
        BEFORE.store(Box::into_raw(Box::new(before)), Ordering::SeqCst);
        let unseen = Unseen(());
        for signal in ENDS {
            catch(signal, ended, libc::SA_RESETHAND)?;
        }
        // A shell can put its own modes on a terminal while a program is
        // stopped, so they are hushed again as it goes on.
        catch(libc::SIGCONT, went_on, libc::SA_RESTART)?;
        hush()?;
        Ok(unseen)
    }
}

impl Drop for Unseen {
    fn drop(&mut self) {
        put_back();
    }
}

/// `question` asked with nothing typed before it as its answer.
pub fn asked<T>(question: impl FnOnce() -> T) -> T {
    drop_unread();
    ASKING.store(true, Ordering::SeqCst);
    let answer = question();
    ASKING.store(false, Ordering::SeqCst);
    answer
}

fn done(answered: c_int) -> io::Result<()> {
    if answered == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// How the terminal on stdin stands.
fn modes() -> io::Result<termios> {
    // SAFETY: a termios of zeros is a value of its type, and `tcgetattr`
    // writes to it alone.
    unsafe {
        let mut modes = std::mem::zeroed();
        done(libc::tcgetattr(STDIN_FILENO, &mut modes))?;
        Ok(modes)
    }
}

/// Whether timber may change the terminal: a program in the background is
/// stopped where it does, and the terminal is then the shell's. One that is
/// not timber's controlling terminal answers no group, and stops nobody.
fn is_ours() -> bool {
    // SAFETY: neither call touches memory.
    let (front, own) = unsafe { (libc::tcgetpgrp(STDIN_FILENO), libc::getpgrp()) };
    front == -1 || front == own
}

/// Shows nothing typed from now on, every other mode left as it is.
fn hush() -> io::Result<()> {
    if !is_ours() {
        return Ok(());
    }
    let mut now = modes()?;
    now.c_lflag &= !(libc::ECHO | libc::ECHONL);
    // SAFETY: `now` is a termios that `tcgetattr` filled.
    done(unsafe { libc::tcsetattr(STDIN_FILENO, libc::TCSANOW, &now) })
}

/// Drops what was typed and not read.
fn drop_unread() {
    if is_ours() {
        // SAFETY: `tcflush` takes two integers.
        unsafe { libc::tcflush(STDIN_FILENO, libc::TCIFLUSH) };
    }
}

/// The terminal as it was before [`Unseen::begin`], once.
fn put_back() {
    let before = BEFORE.swap(ptr::null_mut(), Ordering::SeqCst);
    if before.is_null() || !is_ours() {
        return;
    }
    drop_unread();
    // SAFETY: `before` came from a box that is never freed.
    unsafe { libc::tcsetattr(STDIN_FILENO, libc::TCSANOW, before) };
}

/// `signal` handled by `handler`, but where whoever started timber has it
/// ignored, as `nohup` does.
fn catch(signal: c_int, handler: extern "C" fn(c_int), flags: c_int) -> io::Result<()> {
    // SAFETY: a sigaction of zeros is a value of its type, each call reads
    // and writes the ones it is given, and both handlers call only what a
    // handler may.
    unsafe {
        let mut held: libc::sigaction = std::mem::zeroed();
        done(libc::sigaction(signal, ptr::null(), &mut held))?;
        if held.sa_sigaction == libc::SIG_IGN {
            return Ok(());
        }
        let mut new: libc::sigaction = std::mem::zeroed();
        new.sa_sigaction = handler as *const () as libc::sighandler_t;
        new.sa_flags = flags;
        done(libc::sigemptyset(&mut new.sa_mask))?;
        done(libc::sigaction(signal, &new, ptr::null_mut()))
    }
}

/// Puts the terminal back and ends the process by `signal`, whose handling
/// is the system's own again (`SA_RESETHAND`) as this returns.
extern "C" fn ended(signal: c_int) {
    if ASKING.load(Ordering::SeqCst) && is_ours() {
        // SAFETY: the bytes are a constant's.
        unsafe {
            libc::write(
                STDERR_FILENO,
                NO_QUESTION.as_ptr().cast(),
                NO_QUESTION.len(),
            )
        };
    }
    put_back();
    // SAFETY: `raise` takes an integer.
    unsafe { libc::raise(signal) };
}

/// Hushes the terminal again as the process goes on. The program's own
/// `errno` stays as it was.
extern "C" fn went_on(_: c_int) {
    // SAFETY: each thread's `errno` is its own, and lives as long as it.
    let errno = unsafe { &mut *errno() };
    let before = *errno;
    if !BEFORE.load(Ordering::SeqCst).is_null() {
        let _ = hush();
    }
    *errno = before;
}

#[cfg(target_os = "macos")]
unsafe fn errno() -> *mut c_int {
    libc::__error()
}

#[cfg(not(target_os = "macos"))]
unsafe fn errno() -> *mut c_int {
    libc::__errno_location()
}
