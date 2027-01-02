//! The one way the profiles run a tool, git or moon, answering what it
//! printed or unreadable with the tool's own words
//! (absent-refused-and-unreadable-are-three-answers). A run is given
//! `/dev/null` or what it is fed on its stdin and its output is kept;
//! a run of an adapter's apply, where timber runs in a terminal, has that
//! terminal instead, so a person sees what it shows and answers what it
//! asks. A run that tells a tool of a deploy has a limit, at which it is
//! ended with each process it started, and each run that an apply makes after
//! its begin is ended at that run's hour ([`hour`]).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;

use timber_core::GitRan;
use timber_seams::{without_keys, without_keys_in, Ended, SeamError, SeamResult, Source};

pub(crate) mod hour;

/// The variables that point git at another repository, work tree or
/// index than the one a profile names, as a hook or a gate running
/// timber may have set them: every profile's git, and moon, runs with
/// them removed.
pub(crate) const GIT_REPOSITORY_ENV: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_PREFIX",
];

/// The variables of the host's that each program of an adapter sees, whoever
/// wrote the adapter and whichever branch the version is of; one that ends `*`
/// is each variable that it begins. The page on targets says for each why it is
/// here, and `pass_env` names any other
/// (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@bebb593f4dac).
pub(crate) const SEEN: [&str; 25] = [
    // Where programs, the person's files and a program's own files are.
    "PATH",
    "HOME",
    "TMPDIR",
    // The folder of proto's tools, which a setup of timber's action makes for its run:
    // a program that proto starts is found by it alone. And the registry that proto's
    // plugins were fetched from, by whose name it finds each in that folder. The setups
    // nix and devenv give theirs on PATH, and what else they set names the checkout or a
    // person's settings.
    "PROTO_HOME",
    "PROTO_BUILTIN_REGISTRY_NAMESPACE",
    // The locale: how text is read, sorted and shown.
    "LANG",
    "LANGUAGE",
    "LC_*",
    "LOCALE_ARCHIVE",
    // The certificates that a program trusts a server by.
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NIX_SSL_CERT_FILE",
    "NODE_EXTRA_CA_CERTS",
    "CURL_CA_BUNDLE",
    "REQUESTS_CA_BUNDLE",
    "GIT_SSL_CAINFO",
    "AWS_CA_BUNDLE",
    // The proxy that a network is reached through.
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
];

/// Those that each terminal or login sets and that no deploy turns on: how a program
/// shows its words, and whose session it is. A run sees one that somebody named, and
/// timber says nothing of one that it held back.
pub(crate) const SESSIONS: [&str; 9] = [
    "TERM",
    "COLORTERM",
    "TERM_PROGRAM",
    "TERM_PROGRAM_VERSION",
    "NO_COLOR",
    "FORCE_COLOR",
    "USER",
    "LOGNAME",
    "SHELL",
];

/// A program a profile runs, and the source its answers name: the seam
/// and the profile that ran it.
#[derive(Clone, Debug)]
pub(crate) struct Tool {
    program: PathBuf,
    source: Source,
    /// The variables of timber's own environment that its runs see, none
    /// where they see all but those that a run removes.
    seen: Option<Vec<String>>,
}

/// Variables set for one run alone, each a name and its value, set after
/// those the run removes, so one set under a removed prefix is seen.
pub(crate) type EnvSet<'a> = &'a [(&'a str, &'a OsStr)];

/// What a tool's run printed, and the exit it ended with, `None` when a
/// signal ended it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ran {
    pub code: Option<i32>,
    /// The exit as the operating system words it.
    pub status: String,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// Its stderr before a key was taken out of it.
    pub facts: Facts,
}

impl Ran {
    /// A run that ended with `status`, having printed `stdout` and said `stderr`.
    fn of(status: ExitStatus, stdout: Vec<u8>, stderr: Vec<u8>) -> Ran {
        Ran {
            code: status.code(),
            status: status.to_string(),
            stdout,
            facts: Facts(stderr.clone().into()),
            stderr,
        }
    }
}

/// What a program said, a key that it repeated in it. It answers only whether it
/// says a thing, so a fact is read as the program told it, and no word of it gets
/// into an answer.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Facts(zeroize::Zeroizing<Vec<u8>>);

impl Facts {
    /// Whether `says` finds it in what the program said.
    pub fn say(&self, says: impl FnOnce(&str) -> bool) -> bool {
        says(&String::from_utf8_lossy(&self.0))
    }
}

impl std::fmt::Debug for Facts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Facts")
    }
}

/// One run of a program as the runner starts it: the program, its
/// arguments, the folder it runs in where one is given, the whole
/// environment it starts with, what it is fed on its stdin, `/dev/null`
/// where nothing is, whether it has timber's terminal: its stdin and
/// stdout timber's own, and its stderr shown on timber's own as it is
/// kept, in place of `/dev/null` and its output kept; and how long it may
/// run, where it has a limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Call {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub dir: Option<PathBuf>,
    pub env: Vec<(OsString, OsString)>,
    pub input: Option<Vec<u8>>,
    pub terminal: bool,
    pub limit: Option<Duration>,
    /// The path of another terminal than timber's, which the run has as its
    /// controlling terminal, its output still kept; only a run with a limit
    /// that is fed its stdin has one.
    pub apart: Option<PathBuf>,
}

/// Whether timber's stdin is a terminal. It says nothing of who is there:
/// whether an apply may ask a person is the command's question alone
/// (`commands::apply::question::person_there`).
#[cfg(not(test))]
pub(crate) fn in_terminal() -> bool {
    std::io::IsTerminal::is_terminal(&std::io::stdin())
}

/// Whether a unit test runs in a terminal: only inside
/// [`stand_in::at_terminal`], so no test answers by how it was started.
#[cfg(test)]
pub(crate) fn in_terminal() -> bool {
    stand_in::TERMINAL.with(std::cell::Cell::get)
}

/// Whether `pattern` names the variable `name`: by its whole name, or, where
/// it ends `*`, by what the name begins with.
pub(crate) fn names(pattern: &str, name: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => name == pattern,
    }
}

/// The environment a run starts with: timber's own, or those of it that
/// `seen` names where it names some, less each variable `env_drop` names, a
/// name ending `*` naming every variable it begins, and then each of
/// `env_set`, so one set under a dropped prefix is seen.
fn environment(
    seen: Option<&[String]>,
    env_drop: &[&str],
    env_set: EnvSet<'_>,
) -> Vec<(OsString, OsString)> {
    let mut env: Vec<(OsString, OsString)> = std::env::vars_os()
        .filter(|(name, _)| {
            let name = name.to_string_lossy();
            seen.is_none_or(|seen| seen.iter().any(|one| names(one, &name)))
                && !env_drop.iter().any(|drop| names(drop, &name))
        })
        .collect();
    for (name, value) in env_set {
        env.retain(|(held, _)| held != OsStr::new(name));
        env.push((OsString::from(name), value.to_os_string()));
    }
    env
}

/// The program of `call` with its arguments, its environment and its
/// folder, not started.
fn command(call: &Call) -> Command {
    let mut command = Command::new(&call.program);
    command
        .args(&call.args)
        .env_clear()
        .envs(call.env.iter().map(|(name, value)| (name, value)));
    if let Some(dir) = &call.dir {
        command.current_dir(dir);
    }
    command
}

/// How long a run with a limit goes between two looks at whether it ended.
const LOOK: Duration = Duration::from_millis(20);

/// `call` run as a child process for at most `limit`, stdin from
/// `/dev/null`: what it printed and how it exited, or an error of the kind
/// `TimedOut` with the last line it said, where it had not ended by then.
/// The child leads a process group of its own, which is ended whole at the
/// limit, and its output goes to files, so neither the child nor a process
/// it left holding its output keeps timber past the limit. In a run that
/// group ends with timber too ([`hour::Leads`]).
fn within(call: &Call, limit: Duration) -> std::io::Result<Ran> {
    use std::os::unix::process::CommandExt;

    let until = std::time::Instant::now() + limit;
    let (stdout, stderr) = (tempfile::tempfile()?, tempfile::tempfile()?);
    let mut watched = command(call);
    watched
        .stdin(Stdio::null())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .process_group(0);
    let mut leads = hour::Leads::start(&mut watched)?;
    let Some(status) = leads.exited(until)? else {
        leads.end()?;
        let mut said = OVER.to_string();
        if let Some(line) = last_line(&printed(&stderr)?) {
            said = format!("{said}; its last words: {line}");
        }
        return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, said));
    };
    Ok(Ran::of(status, printed(&stdout)?, printed(&stderr)?))
}

/// What an answer shows for an argument of more than one line.
const SCRIPT: &str = "<script>";

/// What is said of a run that was ended at its limit.
const OVER: &str = "it had not ended when its time was over, and timber ended it";

/// `call` run as [`within`] runs it, but fed its input, and with its output
/// read from pipes and written to no file, since it can be a secret
/// (timber-keeps-no-credential). The run is over once its output is closed
/// and it has exited, and its group is ended whole where that is not so at
/// the limit. A run with a terminal apart from timber's leads a session of
/// its own there, and so a group too.
pub(crate) fn fed_within(call: &Call, limit: Duration) -> std::io::Result<Ran> {
    use std::io::{Read, Write};
    use std::os::unix::process::CommandExt;

    let until = std::time::Instant::now() + limit;
    let mut watched = command(call);
    watched
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Held until the run is over.
    let _terminal = match &call.apart {
        Some(terminal) => Some(on_a_terminal_apart(&mut watched, terminal)?),
        None => {
            watched.process_group(0);
            None
        }
    };
    let mut leads = hour::Leads::start(&mut watched)?;
    let child = &mut leads.child;
    if let (Some(mut stdin), Some(input)) = (child.stdin.take(), call.input.clone()) {
        // A program that exits before it read this says why itself.
        std::thread::spawn(move || stdin.write_all(&input));
    }
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        let (tells, read) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut said = Vec::new();
            let whole = pipe.map_or(Ok(0), |mut pipe| pipe.read_to_end(&mut said));
            // No one waits for it once the limit is over.
            let _ = tells.send(whole.map(|_| said));
        });
        read
    };
    let stdout = read(child.stdout.take().map(|pipe| Box::new(pipe) as _));
    let stderr = read(child.stderr.take().map(|pipe| Box::new(pipe) as _));
    let left = || until.saturating_duration_since(std::time::Instant::now());
    let said = stdout
        .recv_timeout(left())
        .and_then(|stdout| Ok((stdout, stderr.recv_timeout(left())?)));
    let status = match &said {
        Ok(_) => leads.exited(until)?,
        Err(_) => None,
    };
    let (Ok((stdout, stderr)), Some(status)) = (said, status) else {
        leads.end()?;
        return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, OVER));
    };
    Ok(Ran::of(status, stdout?, stderr?))
}

/// Has `command` begin a session of its own whose controlling terminal is
/// the one at `terminal`: that terminal, to be held while the command runs. On
/// macOS an earlier run's end closed every hold on it, and a terminal that
/// nothing holds open is no run's.
fn on_a_terminal_apart(command: &mut Command, terminal: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::process::CommandExt;

    let held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(terminal)?;

    let path = std::ffi::CString::new(terminal.as_os_str().as_bytes())?;
    let done = |answered: libc::c_int| match answered {
        -1 => Err(std::io::Error::last_os_error()),
        answered => Ok(answered),
    };
    // SAFETY: between the fork and the exec the closure calls `setsid`,
    // `open`, `ioctl` and `close` alone, each of which a forked child may
    // call, over a path made before the fork.
    unsafe {
        command.pre_exec(move || {
            done(libc::setsid())?;
            let side = done(libc::open(path.as_ptr(), libc::O_RDWR))?;
            done(libc::ioctl(side, libc::TIOCSCTTY as _, 0))?;
            done(libc::close(side))?;
            Ok(())
        });
    }
    Ok(held)
}

fn signal_group(child: &std::process::Child, signal: libc::c_int) -> std::io::Result<()> {
    let group = libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
    // SAFETY: `kill` takes two integers and touches no memory. The child is
    // not reaped, so its id names no other process's group.
    if unsafe { libc::kill(-group, signal) } == 0 {
        return Ok(());
    }
    match std::io::Error::last_os_error() {
        // The whole group ended since it was last looked at.
        e if e.raw_os_error() == Some(libc::ESRCH) => Ok(()),
        // macOS answers so for a group whose every process has ended.
        e if e.raw_os_error() == Some(libc::EPERM) => Ok(()),
        e => Err(e),
    }
}

/// What `file` holds from its start, read apart from the place that a
/// process still writing it is at.
fn printed(file: &std::fs::File) -> std::io::Result<Vec<u8>> {
    use std::os::unix::fs::FileExt;

    let mut held = vec![0; usize::try_from(file.metadata()?.len()).map_err(std::io::Error::other)?];
    let mut at = 0;
    while at < held.len() {
        match file.read_at(&mut held[at..], at as u64)? {
            0 => break,
            n => at += n,
        }
    }
    held.truncate(at);
    Ok(held)
}

/// The last line of `said` that holds more than whitespace, trimmed.
pub(crate) fn last_line(said: &[u8]) -> Option<String> {
    let said = String::from_utf8_lossy(said);
    let line = said.lines().map(str::trim).rfind(|line| !line.is_empty());
    line.map(str::to_string)
}

/// `call` run, what it printed and how it exited; the operating system's error
/// where it cannot start. Its stderr and its last words hold no key that timber
/// read (no-tool-repeats-a-secret-or-a-private-name), and its facts are of its
/// stderr as it came. Its stdout is as it was
/// printed, since it is what a caller reads, as the keys themselves are.
fn started(call: &Call) -> std::io::Result<Ran> {
    match child(call) {
        Ok(ran) => Ok(Ran {
            stderr: without_keys_in(ran.stderr),
            ..ran
        }),
        // The system's own words are of no program.
        Err(e) if e.raw_os_error().is_some() => Err(e),
        Err(e) => Err(std::io::Error::new(e.kind(), without_keys(e.to_string()))),
    }
}

/// `call` run as a child process, its words as they came.
#[cfg(not(test))]
fn child(call: &Call) -> std::io::Result<Ran> {
    match call.limit {
        Some(limit) if call.input.is_some() => return fed_within(call, limit),
        Some(limit) => return within(call, limit),
        None => {}
    }
    if let Some(hour) = hour::of_the_run() {
        return hour::within_the_hour(call, hour);
    }
    let mut command = command(call);
    if call.terminal {
        return on_terminal(command);
    }
    command
        .stdin(if call.input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let stdin = child.stdin.take();
    let out = std::thread::scope(|scope| {
        if let (Some(mut stdin), Some(input)) = (stdin, &call.input) {
            // A tool that exits before reading it all says why on
            // its stderr, which is the answer.
            scope.spawn(move || std::io::Write::write_all(&mut stdin, input));
        }
        child.wait_with_output()
    })?;
    Ok(Ran::of(out.status, out.stdout, out.stderr))
}

/// `command` run with timber's own stdin and stdout, so the person at the
/// terminal sees what it shows and answers what it asks, and its stderr
/// copied to timber's own as it comes and kept, so a run that fails
/// answers in its own words. What it printed on its stdout is the
/// person's and is not kept.
#[cfg(not(test))]
fn on_terminal(mut command: Command) -> std::io::Result<Ran> {
    use std::io::{ErrorKind, Read, Write};

    command
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let mut stderr = child.stderr.take().expect("the run's stderr is piped");
    let mut kept = Vec::new();
    let mut chunk = [0u8; 8192];
    let read = loop {
        match stderr.read(&mut chunk) {
            Ok(0) => break Ok(()),
            Ok(n) => {
                let mut shown = std::io::stderr().lock();
                let _ = shown.write_all(&chunk[..n]).and_then(|()| shown.flush());
                kept.extend_from_slice(&chunk[..n]);
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => break Err(e),
        }
    };
    let status = child.wait()?;
    read?;
    Ok(Ran::of(status, Vec::new(), kept))
}

/// `call` answered by the stand-in this thread holds for its program, in
/// a unit test, which starts no program; one with no stand-in panics,
/// naming it (logic-is-tested-as-units-and-few-tests-run-the-binary,
/// timbers-unit-tests-answer-each-program-with-a-stand-in).
#[cfg(test)]
fn child(call: &Call) -> std::io::Result<Ran> {
    stand_in::answer(call).unwrap_or_else(|| {
        panic!(
            "a unit test starts no program, and {} has no stand-in on this thread",
            call.program.display()
        )
    })
}

/// The run of git that the core's own git command asks for
/// ([`timber_core::GitCommand`]), with `env` beside timber's environment.
fn git_call(args: &[&OsStr], env: EnvSet<'_>) -> Call {
    Tool::new("git", Source::history(timber_core::LOCAL)).call(None, args, &[], env)
}

/// The core's own git run as each program here is, so in a run of an apply it
/// ends at the run's hour, and with timber.
pub(crate) fn git(args: &[&OsStr], env: EnvSet<'_>) -> std::io::Result<GitRan> {
    started(&git_call(args, env)).map(GitRan::from)
}

impl From<Ran> for GitRan {
    fn from(ran: Ran) -> GitRan {
        GitRan {
            code: ran.code,
            stdout: ran.stdout,
            stderr: ran.stderr,
        }
    }
}

impl Tool {
    /// `program`, a path or a name found on `PATH`, answering as `source`.
    pub fn new(program: impl Into<PathBuf>, source: Source) -> Tool {
        Tool {
            program: program.into(),
            source,
            seen: None,
        }
    }

    /// The tool whose runs see, of timber's own environment, the variables of
    /// [`SEEN`] and those that `named` names, each by its whole name, and no
    /// other: a program of an adapter sees what it needs and what somebody
    /// named for it.
    pub fn seeing<S: AsRef<str>>(self, named: impl IntoIterator<Item = S>) -> Tool {
        let named = named.into_iter().map(|name| name.as_ref().to_string());
        let few = SEEN.into_iter().map(str::to_string);
        Tool {
            seen: Some(few.chain(named).collect()),
            ..self
        }
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    /// The tool run with `args`, in `dir` where one is given, stdin from
    /// `/dev/null`, every variable of timber's own environment that
    /// `env_drop` names removed, a name ending `*` naming every variable
    /// it begins, and then each of `env_set` set for this run alone. A
    /// run that exits with one of `allowed` answers what it
    /// printed; one that cannot start is unreadable carrying the
    /// operating system's words, and one that exits otherwise is
    /// unreadable carrying its stderr, trimmed, or its exit where it
    /// printed nothing.
    pub fn output<S: AsRef<OsStr>>(
        &self,
        dir: Option<&Path>,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
        allowed: &[i32],
    ) -> SeamResult<Ran> {
        let ran = self.ran(dir, args, env_drop, env_set)?;
        if ran.code.is_some_and(|code| allowed.contains(&code)) {
            return Ok(ran);
        }
        Err(self.failed(args, &ran))
    }

    /// The tool run as [`output`](Tool::output) runs it, whatever it
    /// exits with: unreadable only when it cannot start.
    pub fn ran<S: AsRef<OsStr>>(
        &self,
        dir: Option<&Path>,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
    ) -> SeamResult<Ran> {
        self.spawn(args, self.call(dir, args, env_drop, env_set))
    }

    /// The tool run as [`ran`](Tool::ran) runs it, with `input` on its
    /// stdin in place of `/dev/null`.
    pub fn fed<S: AsRef<OsStr>>(
        &self,
        dir: Option<&Path>,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
        input: &[u8],
    ) -> SeamResult<Ran> {
        let mut call = self.call(dir, args, env_drop, env_set);
        call.input = Some(input.to_vec());
        self.spawn(args, call)
    }

    /// The tool run as [`ran`](Tool::ran) runs it for at most `limit`, or
    /// one line of why it did not run to its end: the operating system's
    /// words where it cannot start, or that it was ended at the limit with
    /// each process it started.
    pub fn within<S: AsRef<OsStr>>(
        &self,
        limit: Duration,
        dir: &Path,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
    ) -> Result<Ran, String> {
        let ran = self.limited(limit, dir, args, env_drop, env_set);
        ran.map_err(|e| e.to_string())
    }

    /// [`within`](Tool::within), whose error keeps its kind: `TimedOut` where the
    /// run was ended at the limit, and else the operating system's.
    pub fn limited<S: AsRef<OsStr>>(
        &self,
        limit: Duration,
        dir: &Path,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
    ) -> std::io::Result<Ran> {
        let mut call = self.call(Some(dir), args, env_drop, env_set);
        call.limit = Some(limit);
        started(&call)
            .map_err(|e| std::io::Error::new(e.kind(), format!("{}: {e}", self.program.display())))
    }

    /// The tool run where timber runs for at most `limit`, as
    /// [`within`](Tool::within) runs it, but fed `input`, and with what it
    /// printed held in memory alone.
    pub fn fed_within<S: AsRef<OsStr>>(
        &self,
        limit: Duration,
        args: &[S],
        input: &[u8],
    ) -> Result<Ran, String> {
        let mut call = self.call(None, args, &[], &[]);
        call.input = Some(input.to_vec());
        call.limit = Some(limit);
        started(&call).map_err(|e| format!("{}: {e}", self.program.display()))
    }

    /// The tool run in `dir` for at most `limit`, fed nothing, and with what it
    /// printed held in memory alone, since it can be a secret; its controlling
    /// terminal is the one at `apart` where one is given.
    pub fn unseen_within<S: AsRef<OsStr>>(
        &self,
        limit: Duration,
        dir: &Path,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
        apart: Option<&Path>,
    ) -> std::io::Result<Ran> {
        let mut call = self.call(Some(dir), args, env_drop, env_set);
        call.input = Some(Vec::new());
        call.limit = Some(limit);
        call.apart = apart.map(Path::to_path_buf);
        started(&call)
    }

    /// The tool run as [`output`](Tool::output) runs it, but with timber's
    /// terminal: its stdin and stdout timber's own, so the person there
    /// sees what it shows and answers what it asks, and its stderr shown
    /// on timber's own as it is kept. It answers no stdout, which was the
    /// person's.
    pub fn attended<S: AsRef<OsStr>>(
        &self,
        dir: Option<&Path>,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
        allowed: &[i32],
    ) -> SeamResult<Ran> {
        let mut call = self.call(dir, args, env_drop, env_set);
        call.terminal = true;
        let ran = self.spawn(args, call)?;
        if ran.code.is_some_and(|code| allowed.contains(&code)) {
            return Ok(ran);
        }
        Err(self.failed(args, &ran))
    }

    /// One run of the tool, with no stdin, no terminal and no limit.
    fn call<S: AsRef<OsStr>>(
        &self,
        dir: Option<&Path>,
        args: &[S],
        env_drop: &[&str],
        env_set: EnvSet<'_>,
    ) -> Call {
        Call {
            program: self.program.clone(),
            args: args.iter().map(|a| a.as_ref().to_os_string()).collect(),
            dir: dir.map(Path::to_path_buf),
            env: environment(self.seen.as_deref(), env_drop, env_set),
            input: None,
            terminal: false,
            limit: None,
            apart: None,
        }
    }

    fn spawn<S: AsRef<OsStr>>(&self, args: &[S], mut call: Call) -> SeamResult<Ran> {
        let ran = started(&call);
        // What a run is fed can be a secret, so the copy the call kept is
        // wiped (timber-keeps-no-credential).
        if let Some(input) = &mut call.input {
            zeroize::Zeroize::zeroize(input);
        }
        ran.map_err(|e| {
            let not = self.unreadable(args, e.to_string());
            // One that was ended at its time can say the program's last words.
            match e.kind() {
                std::io::ErrorKind::TimedOut => not,
                _ => not.by_the_system(),
            }
        })
    }

    /// Unreadable naming the command `ran` came from, carrying its
    /// stderr, trimmed, or its exit where it printed nothing, and the code
    /// that it exited with beside them.
    pub fn failed<S: AsRef<OsStr>>(&self, args: &[S], ran: &Ran) -> SeamError {
        let words = String::from_utf8_lossy(&ran.stderr).trim().to_string();
        self.unreadable(
            args,
            if words.is_empty() {
                ran.status.clone()
            } else {
                words
            },
        )
        .ended(ran.code.map(Ended::Code))
    }

    /// Unreadable naming the command run and carrying `said`; an argument of
    /// more than one line, which is a script or a text, is named and not shown.
    pub fn unreadable<S: AsRef<OsStr>>(&self, args: &[S], said: String) -> SeamError {
        let mut what = self.program.display().to_string();
        for arg in args {
            what.push(' ');
            let arg = arg.as_ref().to_string_lossy();
            what.push_str(if arg.contains('\n') { SCRIPT } else { &arg });
        }
        SeamError::unreadable(&self.source, what, Some(said))
    }
}

/// What `f` answers with each of `set` set in timber's own environment,
/// as a host's may set them; one such test at a time, since the
/// variables are the process's, and each as it was after.
#[cfg(test)]
pub(crate) fn under_env<T>(set: &[(&str, &str)], f: impl FnOnce() -> T) -> T {
    static ENVIRONMENT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _environment = ENVIRONMENT.lock().unwrap_or_else(|e| e.into_inner());
    let before: Vec<_> = set
        .iter()
        .map(|(name, _)| (*name, std::env::var_os(name)))
        .collect();
    for (name, value) in set {
        std::env::set_var(name, value);
    }
    let answer = f();
    for (name, value) in before {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
    answer
}

/// Stand-ins for the programs the profiles run, for their unit tests: a
/// unit test starts no program, so each run of a program is answered in
/// the test's own process by the stand-in the test made for it, which
/// keeps every call it was handed
/// (logic-is-tested-as-units-and-few-tests-run-the-binary). A stand-in
/// answers runs on the thread that made it, until it is dropped; the
/// newest one made for a program answers it.
#[cfg(test)]
pub(crate) mod stand_in {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::os::unix::process::ExitStatusExt;
    use std::path::{Path, PathBuf};
    use std::process::ExitStatus;
    use std::rc::Rc;

    use super::{Call, Ran};

    type Answer = Rc<dyn Fn(&Call) -> std::io::Result<Ran>>;

    struct Standing {
        id: u64,
        program: PathBuf,
        answer: Answer,
        calls: Rc<RefCell<Vec<Call>>>,
    }

    thread_local! {
        static STANDING: RefCell<Vec<Standing>> = const { RefCell::new(Vec::new()) };
        static MADE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
        /// Whether this thread's test runs timber in a terminal.
        pub(super) static TERMINAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// What `f` answers with timber in a terminal, as a person runs it,
    /// on this thread alone; and no terminal after.
    pub(crate) fn at_terminal<T>(f: impl FnOnce() -> T) -> T {
        TERMINAL.with(|terminal| terminal.set(true));
        let answer = f();
        TERMINAL.with(|terminal| terminal.set(false));
        answer
    }

    /// A stand-in for one program, answering each run of it on this
    /// thread until it is dropped.
    pub(crate) struct StandIn {
        id: u64,
        program: PathBuf,
        calls: Rc<RefCell<Vec<Call>>>,
    }

    impl StandIn {
        /// A stand-in for `program`, a path or a name as a profile is
        /// handed it, answering each run with what `answer` answers for
        /// it: an error where the program cannot start.
        pub(crate) fn new(
            program: impl Into<PathBuf>,
            answer: impl Fn(&Call) -> std::io::Result<Ran> + 'static,
        ) -> StandIn {
            let id = MADE.with(|made| {
                made.set(made.get() + 1);
                made.get()
            });
            let program = program.into();
            let calls = Rc::new(RefCell::new(Vec::new()));
            STANDING.with(|standing| {
                standing.borrow_mut().push(Standing {
                    id,
                    program: program.clone(),
                    answer: Rc::new(answer),
                    calls: calls.clone(),
                });
            });
            StandIn { id, program, calls }
        }

        /// A stand-in for `program` that exits 0 and prints nothing.
        pub(crate) fn quiet(program: impl Into<PathBuf>) -> StandIn {
            StandIn::new(program, |_| Ok(Ran::exited(0, "", "")))
        }

        /// A stand-in for `program` that cannot start, as a program that
        /// is not there, with the operating system's words for it.
        pub(crate) fn missing(program: impl Into<PathBuf>) -> StandIn {
            StandIn::new(program, |_| Err(std::io::Error::from_raw_os_error(2)))
        }

        /// The program this stands in for, as a profile is handed it.
        pub(crate) fn program(&self) -> &Path {
            &self.program
        }

        /// Every call this stand-in answered, in order.
        pub(crate) fn calls(&self) -> Vec<Call> {
            self.calls.borrow().clone()
        }
    }

    impl Drop for StandIn {
        fn drop(&mut self) {
            let _ = STANDING.try_with(|standing| {
                standing.borrow_mut().retain(|s| s.id != self.id);
            });
        }
    }

    /// What the newest stand-in on this thread for `call`'s program
    /// answers, the call kept; none where there is none.
    pub(super) fn answer(call: &Call) -> Option<std::io::Result<Ran>> {
        let found = STANDING.with(|standing| {
            standing
                .borrow()
                .iter()
                .rev()
                .find(|s| s.program == call.program)
                .map(|s| (s.answer.clone(), s.calls.clone()))
        });
        let (answer, calls) = found?;
        calls.borrow_mut().push(call.clone());
        Some(answer(call))
    }

    impl Ran {
        /// A run that exited with `code`, having printed `stdout` and
        /// said `stderr`, its exit worded as the operating system words it.
        pub(crate) fn exited(
            code: i32,
            stdout: impl Into<Vec<u8>>,
            stderr: impl Into<Vec<u8>>,
        ) -> Ran {
            Ran::of(
                ExitStatus::from_raw(code << 8),
                stdout.into(),
                stderr.into(),
            )
        }
    }

    impl Call {
        /// The arguments, each as text.
        pub(crate) fn args_text(&self) -> Vec<String> {
            self.args
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect()
        }

        /// The value of the variable `name` in the run's environment.
        pub(crate) fn var(&self, name: &str) -> Option<&OsStr> {
            self.env
                .iter()
                .find(|(held, _)| held == name)
                .map(|(_, value)| value.as_os_str())
        }
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::Seam;

    use super::stand_in::StandIn;
    use super::*;

    fn tool(program: &Path) -> Tool {
        Tool::new(program, Source::new(Seam::Build, "a tool"))
    }

    fn said(answer: SeamResult<Ran>) -> String {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, Source::new(Seam::Build, "a tool"));
                u.said.expect("the tool's words")
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    // A stand-in ends no process, so only a real child proves that a limit
    // ends one: these start `sh`, apart from
    // timbers-unit-tests-answer-each-program-with-a-stand-in.

    /// `script` run by `sh` for at most `limit`, in `/`.
    fn deadline(script: &str, limit: Duration) -> std::io::Result<Ran> {
        let sh = tool(Path::new("sh"));
        within(
            &sh.call(Some(Path::new("/")), &["-c", script], &[], &[]),
            limit,
        )
    }

    const LONG: Duration = Duration::from_secs(20);

    #[test]
    fn deadline_not_reached_answers_what_it_printed_and_its_exit() {
        let ran = deadline("echo printed; echo warned >&2; exit 3", LONG).unwrap();
        assert_eq!(ran, Ran::exited(3, "printed\n", "warned\n"));
    }

    #[test]
    fn deadline_is_not_waited_for_by_a_process_left_holding_the_output() {
        let from = std::time::Instant::now();
        let ran = deadline("sleep 5 & echo left", LONG).unwrap();
        assert_eq!(ran.stdout, b"left\n");
        assert!(from.elapsed() < Duration::from_secs(5), "waited for it");
    }

    #[test]
    fn deadline_ends_the_program_and_each_process_it_started() {
        let folder = tempfile::tempdir().unwrap();
        let pid = folder.path().join("pid");
        let script = format!(
            "sleep 20 & echo $! > '{}'; echo waiting >&2; wait",
            pid.display()
        );
        let from = std::time::Instant::now();
        let ended = deadline(&script, Duration::from_secs(2)).unwrap_err();
        assert!(from.elapsed() < LONG, "the limit did not end it");
        assert_eq!(ended.kind(), std::io::ErrorKind::TimedOut);
        assert_eq!(
            ended.to_string(),
            "it had not ended when its time was over, and timber ended it; its last words: waiting"
        );
        let started: libc::pid_t = std::fs::read_to_string(&pid)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // The process it started is no child of this one, so the system
        // reaps it, a moment after its end.
        // SAFETY: `kill` with no signal asks alone whether the process is there.
        let runs = || unsafe { libc::kill(started, 0) } == 0;
        while runs() {
            assert!(from.elapsed() < LONG, "the process it started still runs");
            std::thread::sleep(LOOK);
        }
    }

    /// [`deadline`] with `input` fed to the script.
    fn fed(script: &str, input: &[u8], limit: Duration) -> std::io::Result<Ran> {
        let sh = tool(Path::new("sh"));
        let mut call = sh.call(Some(Path::new("/")), &["-c", script], &[], &[]);
        call.input = Some(input.to_vec());
        fed_within(&call, limit)
    }

    #[test]
    fn deadline_of_a_fed_run_answers_what_it_printed_and_its_exit() {
        let ran = fed("read -r a; echo \"$a\"; echo no >&2; exit 3", b"reg", LONG).unwrap();
        assert_eq!(ran, Ran::exited(3, "reg\n", "no\n"));
    }

    /// A process that the run left holds its output, so it is over at the
    /// limit, which ends that process too.
    #[test]
    fn deadline_ends_a_fed_run_and_each_process_it_started() {
        let folder = tempfile::tempdir().unwrap();
        let pid = folder.path().join("pid");
        let from = std::time::Instant::now();
        let script = format!("sleep 20 & echo $! > '{}'", pid.display());
        let ended = fed(&script, b"", Duration::from_secs(1)).unwrap_err();
        assert_eq!(ended.kind(), std::io::ErrorKind::TimedOut);
        let started: libc::pid_t = std::fs::read_to_string(&pid)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // SAFETY: `kill` with no signal asks alone whether the process is there.
        while unsafe { libc::kill(started, 0) } == 0 {
            assert!(from.elapsed() < LONG, "the process it started still runs");
            std::thread::sleep(LOOK);
        }
    }

    #[test]
    fn a_command_that_fails_carries_its_own_words_trimmed_and_unchanged() {
        let git = StandIn::new("git", |_| {
            Ok(Ran::exited(
                128,
                "",
                "fatal: cannot change to '/gone': No such file or directory\n",
            ))
        });
        let args = ["-C", "/gone", "rev-parse", "--git-common-dir"];
        let unreadable = tool(git.program()).output(None, &args, &[], &[], &[0]);
        let Err(SeamError::Unreadable(u)) = &unreadable else {
            panic!("answered {unreadable:?}, not unreadable");
        };
        assert_eq!(u.what, "git -C /gone rev-parse --git-common-dir");
        assert_eq!(u.ended, Some(Ended::Code(128)));
        assert_eq!(
            said(unreadable),
            "fatal: cannot change to '/gone': No such file or directory"
        );
    }

    #[test]
    fn an_exit_the_caller_allows_answers_its_output() {
        let sh = StandIn::new("sh", |call| {
            let code = if call.args_text() == ["quiet"] { 4 } else { 3 };
            Ok(Ran::exited(
                code,
                "printed\n",
                if code == 3 { "warned\n" } else { "" },
            ))
        });
        let ran = tool(sh.program())
            .output(None, &["loud"], &[], &[], &[0, 3])
            .unwrap();
        assert_eq!(ran, Ran::exited(3, "printed\n", "warned\n"));
        assert_eq!(
            said(tool(sh.program()).output(None, &["loud"], &[], &[], &[0])),
            "warned"
        );
        assert_eq!(
            said(tool(sh.program()).output(None, &["quiet"], &[], &[], &[0])),
            "exit status: 4"
        );
    }

    #[test]
    fn what_it_is_fed_is_its_stdin_and_otherwise_nothing() {
        let sh = StandIn::quiet("sh");
        tool(sh.program())
            .fed(None, &["-c", "cat"], &[], &[], b"fed\n")
            .unwrap();
        tool(sh.program())
            .ran(None, &["-c", "cat"], &[], &[])
            .unwrap();
        let inputs: Vec<Option<Vec<u8>>> = sh.calls().into_iter().map(|c| c.input).collect();
        assert_eq!(inputs, [Some(b"fed\n".to_vec()), None]);
        assert!(sh.calls().iter().all(|c| !c.terminal));
    }

    #[test]
    fn an_attended_run_has_the_terminal_and_fails_in_its_own_words() {
        let sh = StandIn::new("sh", |call| {
            Ok(match call.args_text().as_slice() {
                [no] if no == "no" => Ran::exited(1, "", "not deployed\n"),
                _ => Ran::exited(0, "", ""),
            })
        });
        tool(sh.program())
            .attended(None, &["yes"], &[], &[], &[0])
            .unwrap();
        assert_eq!(
            said(tool(sh.program()).attended(None, &["no"], &[], &[], &[0])),
            "not deployed"
        );
        let calls = sh.calls();
        assert!(calls.iter().all(|c| c.terminal && c.input.is_none()));
    }

    #[test]
    fn it_runs_in_the_folder_it_is_given_with_the_variables_dropped_gone() {
        let sh = StandIn::quiet("sh");
        under_env(
            &[
                ("TIMBER_RUN_LOGNAME", "a"),
                ("TIMBER_RUN_HOME", "b"),
                ("TIMBER_RUN_HOMER", "c"),
            ],
            || {
                tool(sh.program())
                    .output(
                        Some(Path::new("/")),
                        &["-c", "env"],
                        &["TIMBER_RUN_LOGNAME", "TIMBER_RUN_HOM*"],
                        &[],
                        &[0],
                    )
                    .unwrap()
            },
        );
        let call = sh.calls().remove(0);
        assert_eq!(call.dir.as_deref(), Some(Path::new("/")));
        for dropped in ["TIMBER_RUN_LOGNAME", "TIMBER_RUN_HOME", "TIMBER_RUN_HOMER"] {
            assert_eq!(call.var(dropped), None, "{dropped}");
        }
        assert!(
            call.var("PATH").is_some(),
            "the rest of timber's own is kept"
        );
    }

    #[test]
    fn a_tool_that_sees_a_few_sees_those_named_and_no_other() {
        let sh = StandIn::quiet("sh");
        let host = [
            ("LC_TIME", "C"),
            ("https_proxy", "http://proxy.example:3128"),
            ("TIMBER_RUN_NAMED", "a"),
            ("TIMBER_RUN_NAMED_TOO", "b"),
            ("TIMBER_RUN_OTHER", "c"),
        ];
        let run = tool(sh.program()).seeing(["TIMBER_RUN_NAMED"]);
        under_env(&host, || {
            run.ran::<&str>(None, &[], &["LC_*"], &[]).unwrap();
            run.ran::<&str>(None, &[], &[], &[("TIMBER_RUN_OTHER", OsStr::new("set"))])
                .unwrap();
        });
        let [less, set] = sh.calls().try_into().unwrap();
        for call in [&less, &set] {
            assert!(call.var("PATH").is_some());
            assert_eq!(call.var("TIMBER_RUN_NAMED"), Some(OsStr::new("a")));
            assert_eq!(call.var("TIMBER_RUN_NAMED_TOO"), None);
            assert!(call.var("https_proxy").is_some());
        }
        assert_eq!(less.var("LC_TIME"), None);
        assert_eq!(less.var("TIMBER_RUN_OTHER"), None);
        assert_eq!(set.var("LC_TIME"), Some(OsStr::new("C")));
        assert_eq!(set.var("TIMBER_RUN_OTHER"), Some(OsStr::new("set")));
    }

    #[test]
    fn a_variable_set_outlives_a_dropped_prefix() {
        let sh = StandIn::quiet("sh");
        let hosts = [
            ("GH_HOST", "the host's own"),
            ("GH_TOKEN", "the host's token"),
        ];
        under_env(&hosts, || {
            tool(sh.program()).output(
                None,
                &["-c", "env"],
                &["GH_*"],
                &[("GH_TOKEN", OsStr::new("the run's own"))],
                &[0],
            )
        })
        .unwrap();
        let call = sh.calls().remove(0);
        assert_eq!(call.var("GH_TOKEN"), Some(OsStr::new("the run's own")));
        assert_eq!(call.var("GH_HOST"), None);
        let tokens = call
            .env
            .iter()
            .filter(|(name, _)| name == "GH_TOKEN")
            .count();
        assert_eq!(tokens, 1);
    }

    #[test]
    #[should_panic(expected = "a unit test starts no program, and git has no stand-in")]
    fn a_program_with_no_stand_in_is_never_started() {
        let _ = tool(Path::new("git")).output(None, &["--version"], &[], &[], &[0]);
    }
}
