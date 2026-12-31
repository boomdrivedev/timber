//! The runs that make a thing, each a program that the definition names at a
//! version, started in an empty folder outside the checkout.
//!
//! A run sees the shell's variables less those that any definition of timber's
//! drops, so no program is handed another provider's secret; then the `env` that
//! stands beside it, and never the adapter's own `env`; and a
//! `PATH` with no folder of the checkout, so a program there that starts
//! another finds none of the repository's. Its output is held in memory.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;
use tempfile::TempDir;
use timber_seams::{Seam, SeamError, Source};
use zeroize::Zeroizing;

use super::apart::Apart;
use super::session::{fresh, Begun, Held, Record, Records};
use super::{Cause, Hidden, Item, Known, Maker, Not, Of};
use crate::profiles::run::{Ran, Tool};
use crate::profiles::sent::{one_line, Sent};
use crate::profiles::target::adapter::definition::{filled, Definition, Run};
use crate::profiles::target::adapter::making::{Consent, Items, Key, PLACE};

/// How long one run may take: a person answers their provider meanwhile.
pub const LIMIT: Duration = Duration::from_secs(5 * 60);

/// How long a key just made may be refused before it counts as refused, and
/// how long between two tries.
const SETTLES: Duration = Duration::from_secs(30);
const BETWEEN: Duration = Duration::from_secs(2);

const NPM: &str = "npm";

/// What a run names its session by, filled from the record where a session that
/// was recorded is ended, and else with this run's own.
const SESSION: &str = "session";

/// A program that is had, and the folder that it was fetched into.
#[derive(Debug)]
struct Had {
    path: PathBuf,
    _folder: Option<TempDir>,
}

/// The programs of timber's own definitions, run on this computer.
pub struct Programs {
    checkout: PathBuf,
    shipped: Vec<Definition>,
    /// None where this computer has no state folder, so nothing is made.
    records: Option<Records>,
    /// The empty folder that every run runs in.
    empty: OnceCell<TempDir>,
    had: RefCell<BTreeMap<(String, String), Had>>,
    terminals: RefCell<BTreeMap<String, Apart>>,
    lock: RefCell<Option<Held>>,
    open: RefCell<Vec<Record>>,
    /// Why each session that may have opened, and was refused, is not known to
    /// be closed, until it is said.
    left: RefCell<Vec<String>>,
    /// The name of this run's sessions.
    session: OnceCell<String>,
    wait: fn(Duration),
}

impl Programs {
    /// The programs of `shipped`, run for the checkout that `at` is in, their
    /// sessions recorded in `state`.
    pub fn new(at: &Path, shipped: Vec<Definition>, state: Option<&Path>) -> Programs {
        let at = at.canonicalize().unwrap_or_else(|_| at.to_path_buf());
        let root = at.ancestors().find(|folder| folder.join(".git").exists());
        Programs {
            checkout: root.unwrap_or(&at).to_path_buf(),
            shipped,
            records: state.map(Records::of),
            empty: OnceCell::new(),
            had: RefCell::default(),
            terminals: RefCell::default(),
            lock: RefCell::default(),
            open: RefCell::default(),
            left: RefCell::default(),
            session: OnceCell::new(),
            wait: std::thread::sleep,
        }
    }

    /// The same, with `wait` in place of the time between two tries.
    #[cfg(test)]
    pub fn waiting(mut self, wait: fn(Duration)) -> Programs {
        self.wait = wait;
        self
    }

    /// The name of this run's sessions, of its own.
    pub fn session(&self) -> Result<&str, Not> {
        if self.session.get().is_none() {
            let made = fresh();
            let made = made.map_err(|e| Not::no_program(format!("no name for a session: {e}")))?;
            let _ = self.session.set(made);
        }
        Ok(self.session.get().expect("it was just made"))
    }

    fn records(&self) -> Result<&Records, Not> {
        self.records.as_ref().ok_or_else(|| {
            Not::no_program("no state folder for the record of what is made: neither XDG_STATE_HOME nor HOME is set")
        })
    }

    fn is_the_checkouts(&self, path: &Path) -> bool {
        path.canonicalize()
            .is_ok_and(|path| path.starts_with(&self.checkout))
    }

    /// Each folder of `PATH` that lies outside the checkout.
    fn folders(&self) -> Vec<PathBuf> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path)
            .filter(|folder| folder.is_absolute() && !self.is_the_checkouts(folder))
            .collect()
    }

    /// The first `name` on `PATH` that neither lies in the checkout nor leads
    /// there. It is started by the name found, since a program can be one file
    /// under several names.
    fn on_path(&self, name: &str) -> Result<PathBuf, Not> {
        let runs = |path: &PathBuf| {
            let found = path.metadata();
            found.is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
        };
        self.folders()
            .into_iter()
            .map(|folder| folder.join(name))
            .find(|path| runs(path) && !self.is_the_checkouts(path))
            .ok_or_else(|| Not::no_program(format!("no {name} is on PATH outside the checkout")))
    }

    fn empty(&self) -> Result<&Path, Not> {
        if self.empty.get().is_none() {
            let _ = self.empty.set(folder()?);
        }
        Ok(self.empty.get().expect("it was just made").path())
    }

    /// The program `name` of `definition`, at the version that it names.
    fn program(&self, definition: &Definition, name: &str) -> Result<PathBuf, Not> {
        let key = (definition.name.clone(), name.to_string());
        if let Some(had) = self.had.borrow().get(&key) {
            return Ok(had.path.clone());
        }
        let program = definition.making.programs.get(name);
        let program = program.ok_or_else(|| Not::no_program(format!("no version of {name}")))?;
        let had = if program.by_npm {
            self.fetched(name, &program.version)?
        } else {
            let path = self.on_path(name)?;
            let ran = self.started(&path, &["--version".into()], &self.dropped(), &[], None);
            let ran = ran.map_err(|e| Not::no_program(format!("{name} --version: {e}")))?;
            let version = version_in(&ran.stdout);
            if !version.as_deref().is_some_and(|v| program.takes(v)) {
                return Err(Not::no_program(format!(
                    "{name} on PATH is at {}, and timber runs it at {}",
                    version.as_deref().unwrap_or("no version that it says"),
                    program.version
                )));
            }
            Had {
                path,
                _folder: None,
            }
        };
        let path = had.path.clone();
        self.had.borrow_mut().insert(key, had);
        Ok(path)
    }

    /// `name` fetched by npm at `version` into a folder of its own, with no
    /// install script run.
    fn fetched(&self, name: &str, version: &str) -> Result<Had, Not> {
        let npm = self.on_path(NPM)?;
        let folder = folder()?;
        let args = [
            "install".into(),
            "--prefix".into(),
            folder.path().to_string_lossy().into_owned(),
            "--ignore-scripts".into(),
            "--no-audit".into(),
            "--no-fund".into(),
            format!("{name}@{version}"),
        ];
        let not = |said: String| Not::no_program(format!("npm install {name}@{version}: {said}"));
        let ran = self.started(&npm, &args, &self.dropped(), &[], None);
        let ran = ran.map_err(|e| not(e.to_string()))?;
        if ran.code != Some(0) {
            return Err(not(words(&ran, &Sent::default())));
        }
        let path = folder.path().join("node_modules/.bin").join(name);
        if !path.exists() {
            return Err(not(format!("it holds no program {name}")));
        }
        Ok(Had {
            path,
            _folder: Some(folder),
        })
    }

    /// `program` run with `args` in the empty folder for at most [`LIMIT`],
    /// `set` beside what `drop` leaves of the shell's variables.
    fn started(
        &self,
        program: &Path,
        args: &[String],
        drop: &[&str],
        set: &[(&str, &OsStr)],
        apart: Option<&Path>,
    ) -> std::io::Result<Ran> {
        let empty = self
            .empty()
            .map_err(|not| std::io::Error::other(not.said))?;
        let path = self.path();
        let set: Vec<(&str, &OsStr)> = set.iter().copied().chain([("PATH", &*path)]).collect();
        tool(program).unseen_within(LIMIT, empty, args, drop, &set, apart)
    }

    /// The variables of the shell's that the runs of `of` do not see: those of
    /// [`Programs::dropped`], but where a place's items are read by the person's
    /// own session, which its own definition drops for every other run, and so may
    /// another's.
    fn dropped_for<'d>(&'d self, of: Of<'d>) -> Vec<&'d str> {
        let Of::Held(definition, place) = of else {
            return self.dropped();
        };
        let others = self.shipped.iter().filter(|it| it.name != definition.name);
        let is_its_own = |name: &&String| {
            definition
                .drop
                .iter()
                .any(|own| match own.strip_suffix('*') {
                    Some(start) => name.starts_with(start),
                    None => own == *name,
                })
        };
        let drops = others.flat_map(|it| &it.drop);
        let drops = drops.filter(|name| !is_its_own(name));
        let drops = drops.chain(&place.held.drop);
        drops.map(String::as_str).collect()
    }

    /// The variables of the shell's that no run that makes a thing sees: each
    /// that a definition of timber's drops, whichever's run it is.
    fn dropped(&self) -> Vec<&str> {
        let drops = self.shipped.iter().flat_map(|definition| &definition.drop);
        drops.map(String::as_str).collect()
    }

    fn path(&self) -> OsString {
        std::env::join_paths(self.folders()).unwrap_or_default()
    }

    /// The terminal of the runs of `of`, where its provider asks the person
    /// once for each: one for each place, and one for each key.
    fn terminal(&self, of: Of<'_>, known: &Known) -> Result<Option<PathBuf>, Not> {
        if of.consent() != Some(Consent::Fingerprint) {
            return Ok(None);
        }
        let place = known.get(PLACE).map(String::as_str);
        let name = of.variable().or(place).unwrap_or_default();
        let name = format!("{}\n{name}", of.definition().name);
        let mut terminals = self.terminals.borrow_mut();
        if !terminals.contains_key(&name) {
            let made = Apart::new()
                .map_err(|e| Not::no_program(format!("no terminal for its runs: {e}")))?;
            terminals.insert(name.clone(), made);
        }
        Ok(Some(terminals[&name].path().to_path_buf()))
    }

    /// `runs` in their order, `key` in its variable where one is given; what
    /// the last printed. `values` are the pointers of what it prints that no
    /// words may hold.
    fn run(
        &self,
        of: Of<'_>,
        runs: &[Run],
        known: &Known,
        key: Option<&Hidden>,
        values: &[&str],
    ) -> Result<Zeroizing<Vec<u8>>, Not> {
        let drop = self.dropped_for(of);
        let mut last = Zeroizing::default();
        for run in runs {
            let name = named(run);
            let ran = self.one(of, run, known, key, |program, args, set, apart| {
                self.started(program, args, &drop, set, apart)
            })?;
            let mut ran = ran.map_err(|e| Not {
                said: format!("{name}: {e}"),
                // What it was ended at, it may have done.
                cause: match e.kind() {
                    ErrorKind::TimedOut => Cause::Left,
                    _ => Cause::NoProgram,
                },
            })?;
            let printed = Zeroizing::new(std::mem::take(&mut ran.stdout));
            if ran.code != Some(0) {
                let printed = values.iter().filter_map(|at| value(&printed, at).ok());
                let hidden: Vec<Hidden> = printed.chain(key.cloned()).collect();
                let texts = hidden.iter().map(|v| text(v).to_string());
                let said = words(&ran, &Sent::of(texts));
                return Err(Not::refused(format!("{name}: {said}")));
            }
            last = printed;
        }
        Ok(last)
    }

    /// One run of `of`, its arguments and its variables filled, started by
    /// `start`.
    fn one<T>(
        &self,
        of: Of<'_>,
        run: &Run,
        known: &Known,
        key: Option<&Hidden>,
        start: impl FnOnce(&Path, &[String], &[(&str, &OsStr)], Option<&Path>) -> T,
    ) -> Result<T, Not> {
        use std::os::unix::ffi::OsStrExt as _;

        let mut known = known.clone();
        if !known.contains_key(SESSION) {
            known.insert(SESSION.into(), self.session()?.into());
        }
        let program = self.program(of.definition(), &run[0])?;
        let args: Option<Vec<String>> = run[1..].iter().map(|arg| filled(arg, &known)).collect();
        let args = args.ok_or_else(|| {
            Not::refused(format!("{}: what it is given is not known", named(run)))
        })?;
        // A variable that names what is not known yet is not set.
        let env: Vec<(&String, String)> = of
            .env()
            .iter()
            .filter_map(|(variable, text)| Some((variable, filled(text, &known)?)))
            .collect();
        let env = env.iter().map(|(v, text)| (v.as_str(), OsStr::new(text)));
        let key = of.variable().zip(key);
        let key = key.map(|(variable, key)| (variable, OsStr::from_bytes(key.secret())));
        let passed: Vec<(&str, OsString)> = of
            .pass()
            .iter()
            .filter_map(|name| Some((name.as_str(), std::env::var_os(name)?)))
            .collect();
        let passed = passed
            .iter()
            .map(|(name, value)| (*name, value.as_os_str()));
        let set: Vec<(&str, &OsStr)> = passed.chain(env).chain(key).collect();
        let apart = self.terminal(of, &known)?;
        Ok(start(&program, &args, &set, apart.as_deref()))
    }

    fn items(
        &self,
        of: Of<'_>,
        items: &Items,
        known: &Known,
        key: Option<&Hidden>,
    ) -> Result<Vec<Item>, Not> {
        let printed = self.run(of, &items.run, known, key, &[])?;
        let last = items.run.last().map(named).unwrap_or_default();
        let read = || -> Option<Vec<Item>> {
            let listed: Value = serde_json::from_slice(&printed).ok()?;
            let one = |item: &Value| {
                let at = |pointer: &str| Some(item.pointer(pointer)?.as_str()?.to_string());
                Some(Item {
                    id: at(&items.id)?,
                    name: at(&items.name)?,
                })
            };
            listed.as_array()?.iter().map(one).collect()
        };
        read().ok_or_else(|| {
            Not::refused(format!(
                "{last}: its answer is no list with {} and {} in each item",
                items.id, items.name
            ))
        })
    }

    /// The value at `at` of what `runs` print, which make a thing.
    fn made(
        &self,
        of: Of<'_>,
        runs: &[Run],
        known: &Known,
        at: &[&str],
    ) -> Result<Vec<Hidden>, Not> {
        let printed = self.run(of, runs, known, None, at)?;
        let last = runs.last().map(named).unwrap_or_default();
        let read = |at: &&str| {
            value(&printed, at).map_err(|said| Not {
                said: format!("{last}: {said}"),
                cause: Cause::Left,
            })
        };
        at.iter().map(read).collect()
    }

    /// The records' lock taken for the rest of this run, and each session left
    /// there closed as it is first taken; why not for each that would not.
    fn locked(&self, records: &Records) -> std::io::Result<Vec<String>> {
        if self.lock.borrow().is_some() {
            return Ok(Vec::new());
        }
        let held = records.lock(|| {
            eprintln!("another timber init is at work at a provider: this one waits for its end");
        })?;
        self.lock.replace(Some(held));
        let mut not = Vec::new();
        for record in records.all()? {
            if let Err(said) = self.end(records, &record) {
                not.push(said);
            }
        }
        Ok(not)
    }

    /// The session of `record` ended, and its record dropped. One that its
    /// provider's program no longer lists is ended too: a run cut off as it
    /// closed one, or a person, may have ended it before.
    fn end(&self, records: &Records, record: &Record) -> Result<(), String> {
        let of = self.shipped.iter().find_map(|definition| {
            if definition.name != record.adapter {
                return None;
            }
            match &record.variable {
                None => Some(Of::Place(definition, definition.making.place.as_ref()?)),
                Some(variable) => {
                    let (variable, key) = definition.making.keys.get_key_value(variable)?;
                    Some(Of::Key(definition, variable, key))
                }
            }
        });
        let session = of.and_then(Of::session);
        let known = Known::from([(SESSION.to_string(), record.session.clone())]);
        let closed = match (of, session) {
            (Some(of), Some(session)) => self
                .run(of, &session.close, &known, None, &[])
                .map_err(|not| (of.provider(), not.said)),
            _ => Err((
                record.adapter.as_str(),
                "this timber knows no way to close it".to_string(),
            )),
        };
        let is_gone = || {
            let (Some(of), Some(session)) = (of, session) else {
                return false;
            };
            let there = self.items(of, &session.list, &known, None);
            there.is_ok_and(|there| there.iter().all(|it| it.name != record.session))
        };
        if let (Err((provider, said)), false) = (&closed, closed.is_ok() || is_gone()) {
            let is = if record.opened { "is" } else { "may be" };
            return Err(format!(
                "timber's session {} with {provider} {is} still open: {said}; the next timber init closes it",
                record.session
            ));
        }
        let dropped = records.drop_one(record);
        dropped.map_err(|e| format!("the record of timber's session {}: {e}", record.session))
    }
}

impl Maker for Programs {
    fn close_left(&self) -> Vec<String> {
        let Some(records) = &self.records else {
            return Vec::new();
        };
        let left = match records.all() {
            Ok(left) if left.is_empty() => return Vec::new(),
            Ok(_) => self.locked(records),
            Err(e) => Err(e),
        };
        left.unwrap_or_else(|e| vec![format!("the records of timber's sessions: {e}")])
    }

    fn open(&self, of: Of<'_>) -> Result<(), Not> {
        let Some(session) = of.session() else {
            return Ok(());
        };
        let name = self.session()?;
        let record = |opened| Record {
            adapter: of.definition().name.clone(),
            variable: of.variable().map(str::to_string),
            session: name.into(),
            opened,
        };
        if self.open.borrow().contains(&record(true)) {
            return Ok(());
        }
        let records = self.records()?;
        let not = |e: std::io::Error| Not::no_program(format!("the record of a session: {e}"));
        self.locked(records).map_err(not)?;
        let left = records.all().map_err(not)?;
        if let Some(left) = left.iter().find(|left| left.is_of(&record(true))) {
            return Err(Not::refused(format!(
                "timber's session {}, which an earlier run left there, is still open",
                left.session
            )));
        }
        // The program is had before the record, so one that cannot be leaves none.
        let runs = session.open.iter().chain(&session.close);
        for run in runs.chain(&session.list.run) {
            self.program(of.definition(), &run[0])?;
        }
        records.write(&record(false)).map_err(not)?;
        let opened = self.opened(of, &session.open);
        let opened = opened.and_then(|()| records.write(&record(true)).map_err(not));
        if let Err(refused) = opened {
            // It may have signed in and failed after, or been ended at its limit.
            let left = self.end(records, &record(false)).err();
            self.left.borrow_mut().extend(left);
            return Err(refused);
        }
        self.open.borrow_mut().push(record(true));
        Ok(())
    }

    fn close(&self) -> Vec<String> {
        let Some(records) = &self.records else {
            return Vec::new();
        };
        let open = self.open.take();
        let ended = open.iter().map(|record| self.end(records, record));
        let mut not = self.left.take();
        not.extend(ended.filter_map(Result::err));
        not
    }

    fn accounts(&self, of: Of<'_>, known: &Known, key: Option<&Hidden>) -> Result<Vec<Item>, Not> {
        let accounts = of.accounts();
        accounts.map_or(Ok(Vec::new()), |items| self.items(of, items, known, key))
    }

    fn list(&self, of: Of<'_>, known: &Known) -> Result<Vec<Item>, Not> {
        match of {
            Of::Place(_, place) => self.items(of, &place.list, known, None),
            Of::Key(..) | Of::Held(..) => Ok(Vec::new()),
        }
    }

    fn held(&self, of: Of<'_>, known: &Known) -> Result<Vec<Item>, Not> {
        match of {
            Of::Held(_, place) => self.items(of, &place.held.items, known, None),
            Of::Place(..) | Of::Key(..) => Ok(Vec::new()),
        }
    }

    fn mark(&self, of: Of<'_>, known: &Known) -> Result<String, Not> {
        let Of::Place(_, place) = of else {
            return Ok(String::new());
        };
        let printed = self.run(of, &place.mark.run, known, None, &[])?;
        // A place with no words says nothing of who made it.
        Ok(value(&printed, &place.mark.at)
            .map(|said| text(&said).to_string())
            .unwrap_or_default())
    }

    fn make_place(&self, of: Of<'_>, known: &Known) -> Result<String, Not> {
        let Of::Place(_, place) = of else {
            return Err(Not::refused("a key's definition makes no place"));
        };
        let made = self.made(of, &place.create.run, known, &[&place.create.at])?;
        Ok(made
            .first()
            .map(|id| text(id).to_string())
            .unwrap_or_default())
    }

    fn make_sign_in(&self, of: Of<'_>, known: &Known) -> Result<BTreeMap<String, Hidden>, Not> {
        let Of::Place(_, place) = of else {
            return Err(Not::refused("a key's definition makes no sign-in"));
        };
        let (names, at): (Vec<&String>, Vec<&str>) = place
            .sign_in
            .values
            .iter()
            .map(|(name, at)| (name, at.as_str()))
            .unzip();
        let made = self.made(of, &place.sign_in.run, known, &at)?;
        Ok(names.into_iter().cloned().zip(made).collect())
    }

    fn make_key(&self, of: Of<'_>, known: &Known) -> Result<Hidden, Not> {
        let makes = match of {
            Of::Key(_, _, key) => key.makes.as_ref(),
            Of::Place(..) | Of::Held(..) => None,
        };
        let makes = makes.ok_or_else(|| Not::refused("the definition makes no key"))?;
        let mut made = self.made(of, &makes.create.run, known, &[&makes.create.at])?;
        made.pop().ok_or_else(|| Not::refused("no key was made"))
    }

    fn try_key(&self, of: Of<'_>, known: &Known, key: &Hidden, just_made: bool) -> Result<(), Not> {
        let Of::Key(
            _,
            _,
            Key {
                tries: Some(runs), ..
            },
        ) = of
        else {
            return Ok(());
        };
        let (begun, mut waited) = (Instant::now(), Duration::ZERO);
        loop {
            let tried = self.run(of, runs, known, Some(key), &[]);
            let refused = matches!(&tried, Err(not) if not.cause == Cause::Refused);
            if !refused || !just_made || waited.max(begun.elapsed()) >= SETTLES {
                return tried.map(|_| ());
            }
            (self.wait)(BETWEEN);
            waited += BETWEEN;
        }
    }

    fn begin(&self, begun: &Begun) -> Result<String, Not> {
        let records = self.records()?;
        let recorded = self.locked(records).and_then(|_| records.begin(begun));
        recorded.map_err(|e| Not::no_program(format!("the record of a {}: {e}", begun.what)))
    }

    fn forget(&self, record: &str) {
        if let Some(records) = &self.records {
            // One that stays is named by the next run, which costs a look.
            let _ = records.forget(record);
        }
    }

    fn left(&self) -> Result<BTreeMap<String, Begun>, String> {
        let Some(records) = &self.records else {
            return Ok(BTreeMap::new());
        };
        let left = match records.begun() {
            Ok(left) if left.is_empty() => Ok(left),
            // A run that is at work now may yet keep what it began.
            Ok(_) => self.locked(records).and_then(|_| records.begun()),
            Err(e) => Err(e),
        };
        left.map_err(|e| format!("the records of what timber began to make: {e}"))
    }

    fn account_of(&self, address: &str) -> Option<String> {
        self.records.as_ref()?.accounts().remove(address)
    }

    fn keep_account(&self, address: &str, account: &str) {
        if let Some(records) = &self.records {
            let _ = records.keep_account(address, account);
        }
    }
}

impl Programs {
    /// The runs that open a session: in timber's own terminal where the
    /// provider asks on its page, and apart where its app does.
    fn opened(&self, of: Of<'_>, runs: &[Run]) -> Result<(), Not> {
        if of.consent() == Some(Consent::Fingerprint) {
            return self.run(of, runs, &Known::new(), None, &[]).map(|_| ());
        }
        let empty = self.empty()?;
        let path = self.path();
        let drop = self.dropped();
        for run in runs {
            let ran = self.one(of, run, &Known::new(), None, |program, args, set, _| {
                let set: Vec<_> = set.iter().copied().chain([("PATH", &*path)]).collect();
                tool(program).attended(Some(empty), args, &drop, &set, &[0])
            })?;
            ran.map_err(|not| {
                let said = match not {
                    SeamError::Unreadable(unread) => unread.said.unwrap_or_default(),
                    not => not.to_string(),
                };
                Not::refused(format!("{}: {}", named(run), one_line(&said)))
            })?;
        }
        Ok(())
    }
}

impl Drop for Programs {
    /// Each session still open closed, on every way out of a run.
    fn drop(&mut self) {
        for said in Maker::close(self) {
            eprintln!("{said}");
        }
    }
}

fn tool(program: &Path) -> Tool {
    Tool::new(program, Source::new(Seam::Host, "timber init"))
}

fn folder() -> Result<TempDir, Not> {
    let made = tempfile::Builder::new().prefix("timber-making-").tempdir();
    made.map_err(|e| Not::no_program(format!("no empty folder for its runs: {e}")))
}

/// `run` as words name it: its program and the command that it is given, less
/// each option and what timber fills.
fn named(run: &Run) -> String {
    let of_command = |arg: &&String| !arg.starts_with('-') && !arg.contains("{{");
    let command: Vec<&str> = run
        .iter()
        .take_while(of_command)
        .map(String::as_str)
        .collect();
    command.join(" ")
}

/// What a run that failed said, on one line, or its exit where it said
/// nothing; its exit alone where its words repeat a value of `hidden`.
fn words(ran: &Ran, hidden: &Sent) -> String {
    let said = String::from_utf8_lossy(&ran.stderr);
    if hidden.repeated(&said) {
        return format!(
            "{}, and its words hold the value, so they are not shown",
            ran.status
        );
    }
    match one_line(&said) {
        said if said.is_empty() => ran.status.clone(),
        said => said,
    }
}

/// The value at the JSON pointer `at` of `printed`, the whole of it less its
/// last newline where the pointer is empty.
fn value(printed: &[u8], at: &str) -> Result<Hidden, String> {
    let found = if at.is_empty() {
        let whole = printed.strip_suffix(b"\n").unwrap_or(printed);
        Some(whole.strip_suffix(b"\r").unwrap_or(whole).to_vec())
    } else {
        let mut answer: Value =
            serde_json::from_slice(printed).map_err(|_| "its answer is no JSON".to_string())?;
        match answer.pointer_mut(at).map(Value::take) {
            Some(Value::String(text)) => Some(text.into_bytes()),
            _ => None,
        }
    };
    found
        .filter(|value| !value.is_empty())
        .map(Hidden::new)
        .ok_or_else(|| match at {
            "" => "it printed nothing".to_string(),
            at => format!("its answer holds no text at {at}"),
        })
}

/// `value` as text, empty where it is none.
fn text(value: &Hidden) -> &str {
    std::str::from_utf8(value.secret()).unwrap_or_default()
}

/// The version that a program says, the first word that begins as one.
fn version_in(printed: &[u8]) -> Option<String> {
    let printed = String::from_utf8_lossy(printed);
    let mut words = printed
        .split_whitespace()
        .map(|word| word.strip_prefix('v').unwrap_or(word));
    let version = words.find(|word| word.starts_with(|c: char| c.is_ascii_digit()));
    version.map(str::to_string)
}
