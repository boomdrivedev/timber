//! The runs that make a thing, each program answered by a stand-in
//! (timbers-unit-tests-answer-each-program-with-a-stand-in), but for the one
//! test of a terminal apart from timber's, which only a real child can have.

use std::cell::{Cell, RefCell};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::fs::{symlink, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use tempfile::TempDir;

use super::apart::Apart;
use super::programs::{Programs, LIMIT};
use super::session::{Begun, Record, Records};
use super::{Cause, Hidden, Known, Maker as _, Not, Of};
use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::{fed_within, under_env, Call, Ran};
use crate::profiles::target::adapter::definition::{read_own, Definition};
use crate::profiles::target::shipped;

type Answers = Rc<dyn Fn(&Call) -> io::Result<Ran>>;

/// A computer with programs on its `PATH`, each answered by one stand-in, a
/// checkout and a state folder.
pub(crate) struct Bench {
    home: TempDir,
    calls: Rc<RefCell<Vec<Call>>>,
    answers: Answers,
    /// The stand-ins, those of the programs that npm fetches among them.
    standing: Rc<RefCell<Vec<StandIn>>>,
}

/// An executable file at `path`.
pub(crate) fn executable(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

impl Bench {
    /// Each of `programs` on `PATH`, all answered by `answers`, but an install
    /// of npm's, which puts the program that it names in the folder it names.
    pub(crate) fn new(programs: &[&str], answers: impl Fn(&Call) -> Ran + 'static) -> Bench {
        Bench::failing(programs, move |call| Ok(answers(call)))
    }

    fn failing(programs: &[&str], answers: impl Fn(&Call) -> io::Result<Ran> + 'static) -> Bench {
        let bench = Bench {
            home: TempDir::new().unwrap(),
            calls: Rc::default(),
            answers: Rc::new(answers),
            standing: Rc::default(),
        };
        fs::create_dir_all(bench.checkout().join(".git")).unwrap();
        for program in programs {
            bench.program(&bench.bin().join(program));
        }
        bench
    }

    /// A program at `path`, answered as the others are.
    fn program(&self, path: &Path) {
        executable(path);
        stand(path, &self.answers, &self.calls, &self.standing);
    }

    fn bin(&self) -> PathBuf {
        self.home.path().join("bin")
    }

    fn checkout(&self) -> PathBuf {
        self.home.path().join("checkout")
    }

    fn state(&self) -> PathBuf {
        self.home.path().join("state")
    }

    fn programs(&self) -> Programs {
        let mut shipped = shipped().unwrap();
        shipped.extend([coffer(), skyline()]);
        Programs::new(&self.checkout(), shipped, Some(&self.state())).waiting(|_| {})
    }

    /// What `f` answers over the programs, with `shell` set in the shell.
    pub(crate) fn under<T>(&self, shell: &[(&str, &str)], f: impl FnOnce(&Programs) -> T) -> T {
        let path = self.bin().to_str().unwrap().to_string();
        let shell: Vec<(&str, &str)> = [("PATH", path.as_str())]
            .into_iter()
            .chain(shell.iter().copied())
            .collect();
        under_env(&shell, || f(&self.programs()))
    }

    /// Every run so far, in order.
    pub(crate) fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }

    /// Every run so far as its program's name and its arguments.
    fn lines(&self) -> Vec<String> {
        let line = |call: &Call| {
            let name = call
                .program
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            [vec![name], call.args_text()].concat().join(" ")
        };
        self.calls().iter().map(line).collect()
    }
}

fn stand(
    path: &Path,
    answers: &Answers,
    calls: &Rc<RefCell<Vec<Call>>>,
    standing: &Rc<RefCell<Vec<StandIn>>>,
) {
    let (answers, calls, within) = (answers.clone(), calls.clone(), standing.clone());
    let is_npm = path.ends_with("npm");
    let made = StandIn::new(path, move |call| {
        calls.borrow_mut().push(call.clone());
        let args = call.args_text();
        if !is_npm {
            return answers(call);
        }
        let folder = args
            .iter()
            .skip_while(|arg| *arg != "--prefix")
            .nth(1)
            .unwrap();
        let (name, _) = args.last().unwrap().split_once('@').unwrap();
        let fetched = Path::new(folder).join("node_modules/.bin").join(name);
        executable(&fetched);
        stand(&fetched, &answers, &calls, &within);
        Ok(Ran::exited(0, "", ""))
    });
    standing.borrow_mut().push(made);
}

fn own(name: &str, text: &str) -> Definition {
    read_own(&toml::from_str(text).unwrap(), name, "a test's").unwrap()
}

/// A definition of a place whose provider's app asks once for each terminal.
pub(crate) fn coffer() -> Definition {
    own(
        "coffer",
        r#"
        pass_env = ["COFFER_FOLDER"]
        env = { ADAPTERS_OWN = "seen by its apply alone" }
        programs = { coffer = { version = "2.*" } }
        [place]
        provider = "Coffer"
        noun = "strongbox"
        stores = ["coffer+token://{{place}}", "coffer://{{account}}@{{place}}"]
        person_store = "coffer://{{account}}@{{place}}"
        consent = "fingerprint"
        env = { COFFER_ACCOUNT = "{{account}}", COFFER_APP = "true" }
        accounts = { run = [["coffer", "accounts"]], id = "/id", name = "/at/name" }
        list = { run = [["coffer", "list"]], id = "/id", name = "/name" }
        items = { run = [["coffer", "items", "{{place}}"]], id = "/id", name = "/title", env = { COFFER_ACCOUNT = "{{account}}" }, pass_env = ["COFFER_TOKEN", "AWS_PROFILE"] }
        mark = { run = [["coffer", "get", "{{place_id}}"]], text = "/words" }
        create = { run = [["coffer", "make", "{{place}}", "{{mark}}"]], id = "/id" }
        sign_in = { run = [["coffer", "token", "{{sign_in_name}}"]], values = { access_token = "" } }
        "#,
    )
}

/// A definition of an adapter whose key its provider's page lets timber make.
pub(crate) fn skyline() -> Definition {
    own(
        "skyline",
        r#"
        apply = [["skyline", "deploy"]]
        credentials = "value"
        pass_env = ["SKYLINE_FOLDER"]
        env = { ADAPTERS_OWN = "seen by its apply alone" }
        programs = { sky = { version = "1.4.0", installer = "npm" } }
        [keys.SKYLINE_TOKEN]
        provider = "Skyline"
        rights = "Sites Write, on one account"
        page = "https://keys.skyline.example/new?name={{key_name}}"
        consent = "browser"
        env = { SKYLINE_ACCOUNT = "{{account}}" }
        pass_env = ["SKYLINE_IN_KEYCHAIN"]
        session = { open = [["sky", "in", "{{session}}"]], close = [["sky", "out", "{{session}}"]], list = { run = [["sky", "ins"]], id = "/name", name = "/name" } }
        accounts = { run = [["sky", "accounts", "--as", "{{session}}"]], id = "/id", name = "/name" }
        create = { run = [["sky", "keys", "make", "--as", "{{session}}", "{{key_name}}"]], value = "/value" }
        try = { run = [["sky", "sites"]] }
        "#,
    )
}

fn place(definition: &Definition) -> Of<'_> {
    Of::Place(definition, definition.making.place.as_ref().unwrap())
}

fn key(definition: &Definition) -> Of<'_> {
    let (variable, key) = definition.making.keys.first_key_value().unwrap();
    Of::Key(definition, variable, key)
}

fn known(known: &[(&str, &str)]) -> Known {
    let known = known.iter();
    known
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn hidden(value: &str) -> Hidden {
    Hidden::new(value.as_bytes().to_vec())
}

fn versioned(version: &'static str, printed: &'static str) -> impl Fn(&Call) -> Ran {
    move |call| match call.args_text() == ["--version"] {
        true => Ran::exited(0, format!("coffer {version}\n"), ""),
        false => Ran::exited(0, printed, ""),
    }
}

// Requirement: What was made and not kept is named

#[test]
fn begun_thing_is_named_by_the_next_run_until_it_is_forgotten() {
    let bench = Bench::new(&[], |_| Ran::exited(0, "", ""));
    let begun = Begun {
        what: "key".into(),
        name: "timber acme/shop site/live KEY".into(),
        provider: "Skyline".into(),
        account: None,
    };
    bench.under(&[], |programs| {
        assert_eq!(programs.left(), Ok(Default::default()));
        assert!(!bench.state().exists());
        let kept = programs.begin(&begun).unwrap();
        programs.begin(&begun).unwrap();
        programs.forget(&kept);
    });
    let left = bench.under(&[], |programs| {
        let left = programs.left().unwrap();
        assert_eq!(left.values().collect::<Vec<_>>(), [&begun]);
        left.keys().for_each(|record| programs.forget(record));
        programs.left()
    });
    assert_eq!(left, Ok(Default::default()));
}

/// What cannot be recorded would be named by nobody, so it is not begun.
#[test]
fn begun_is_nothing_where_this_computer_keeps_no_record() {
    let programs = Programs::new(Path::new("/"), Vec::new(), None);
    let begun = Begun {
        what: "key".into(),
        name: "timber".into(),
        provider: "Skyline".into(),
        account: None,
    };
    assert_eq!(programs.begin(&begun).unwrap_err().cause, Cause::NoProgram);
}

// Requirement: A making program runs outside the checkout at its named version

/// What the list of the place `box` is answered with `path` as `PATH`.
fn listed(bench: &Bench, path: &str) -> Result<usize, Not> {
    let coffer = coffer();
    under_env(&[("PATH", path)], || {
        let known = known(&[("place", "box")]);
        bench
            .programs()
            .list(place(&coffer), &known)
            .map(|items| items.len())
    })
}

#[test]
fn program_of_the_checkout_is_passed_over_and_a_link_that_leads_there_too() {
    let bench = Bench::new(&["coffer"], versioned("2.3.0", "[]"));
    let inside = bench.checkout().join("node_modules/.bin");
    executable(&inside.join("coffer"));
    let links = bench.home.path().join("links");
    fs::create_dir(&links).unwrap();
    symlink(inside.join("coffer"), links.join("coffer")).unwrap();
    let path = format!(
        "{}:.:{}:{}",
        inside.display(),
        links.display(),
        bench.bin().display()
    );
    assert_eq!(listed(&bench, &path), Ok(0));
    for call in bench.calls() {
        assert_eq!(call.program, bench.bin().join("coffer"));
        let seen = call.var("PATH").unwrap().to_string_lossy().into_owned();
        assert_eq!(
            seen,
            format!("{}:{}", links.display(), bench.bin().display())
        );
        let folder = call.dir.unwrap();
        assert!(!folder.starts_with(bench.checkout()), "{folder:?}");
    }
    let not = listed(&bench, &format!("{}:{}", inside.display(), links.display())).unwrap_err();
    assert_eq!(not.cause, Cause::NoProgram);
    assert!(not.said.contains("coffer"), "{}", not.said);
}

#[test]
fn program_at_another_version_is_not_run_and_both_are_named() {
    let bench = Bench::new(&["coffer"], versioned("1.12.0", "[]"));
    let path = bench.bin().display().to_string();
    let not = listed(&bench, &path).unwrap_err();
    assert_eq!(not.cause, Cause::NoProgram);
    for words in ["coffer", "1.12.0", "2.*"] {
        assert!(not.said.contains(words), "{}", not.said);
    }
    assert_eq!(bench.lines(), ["coffer --version"]);
}

#[test]
fn program_that_npm_fetches_is_had_once_with_no_install_script() {
    let bench = Bench::new(&["npm"], |_| Ran::exited(0, "[]", ""));
    let skyline = skyline();
    bench.under(&[("SKYLINE_TOKEN", "old")], |programs| {
        for _ in 0..2 {
            programs
                .accounts(key(&skyline), &Known::new(), None)
                .unwrap();
        }
    });
    let calls = bench.calls();
    let args = calls[0].args_text();
    assert_eq!(args[..2], ["install", "--prefix"]);
    let rest = ["--ignore-scripts", "--no-audit", "--no-fund", "sky@1.4.0"];
    assert_eq!(args[3..], rest);
    assert_eq!(calls[0].var("SKYLINE_TOKEN"), None);
    assert_eq!(calls.len(), 3);
    assert!(calls[1].program.starts_with(&args[2]));
    let folder = calls[1].dir.as_ref().unwrap();
    assert!(!folder.starts_with(&args[2]), "it runs where npm wrote");
}

#[test]
fn program_that_npm_cannot_fetch_says_so() {
    let skyline = skyline();
    let bench = Bench::new(&[], |_| Ran::exited(0, "", ""));
    let not = bench.under(&[], |programs| {
        programs.accounts(key(&skyline), &Known::new(), None)
    });
    let not = not.unwrap_err();
    assert_eq!(not.cause, Cause::NoProgram);
    assert!(not.said.contains("npm"), "{}", not.said);
}

// Requirement: The provider itself asks the person in the same run

/// Only a real child has a terminal: this starts `sh`, as the runner's own
/// tests of a limit do.
#[test]
fn terminal_of_a_places_runs_is_one_of_their_own_and_the_same_for_each() {
    let shows = |apart: &Apart| {
        let call = Call {
            program: "sh".into(),
            args: ["-c", "ps -o tty= -p $$; test -t 1 && echo shown"]
                .map(Into::into)
                .to_vec(),
            dir: None,
            // Read while no other test has its own `PATH` set.
            env: under_env(&[], || std::env::vars_os().collect()),
            input: Some(Vec::new()),
            terminal: false,
            limit: Some(LIMIT),
            apart: Some(apart.path().to_path_buf()),
        };
        let ran = fed_within(&call, Duration::from_secs(20)).unwrap();
        // Its output is on a pipe, so nothing is shown there.
        String::from_utf8(ran.stdout).unwrap().trim().to_string()
    };
    let (one, other) = (Apart::new().unwrap(), Apart::new().unwrap());
    let shown = [shows(&one), shows(&one), shows(&one)];
    for shown in &shown {
        assert!(
            !shown.is_empty() && one.path().ends_with(shown.trim_start_matches("/dev/")),
            "{shown:?}"
        );
    }
    assert_ne!(shows(&other), shown[0]);
}

#[test]
fn terminal_is_one_for_each_place_and_each_run_has_five_minutes() {
    let bench = Bench::new(&["coffer"], versioned("2.0.0", "[]"));
    let coffer = coffer();
    bench.under(&[], |programs| {
        for name in ["one", "one", "two"] {
            programs
                .list(place(&coffer), &known(&[("place", name)]))
                .unwrap();
        }
    });
    let calls = bench.calls();
    let runs: Vec<&Call> = calls
        .iter()
        .filter(|call| call.args_text() == ["list"])
        .collect();
    assert_eq!(runs.len(), 3);
    assert!(runs[0].apart.is_some());
    assert_eq!(runs[0].apart, runs[1].apart);
    assert_ne!(runs[0].apart, runs[2].apart);
    for call in &calls {
        assert_eq!(call.limit, Some(Duration::from_secs(300)));
        assert!(!call.terminal);
        assert_eq!(call.input.as_deref(), Some(&b""[..]));
    }
}

#[test]
fn terminal_run_ended_at_its_limit_may_have_made_the_thing() {
    let bench = Bench::failing(&["coffer"], |call| {
        match call.args_text() == ["--version"] {
            true => Ok(Ran::exited(0, "2.0.0", "")),
            false => Err(io::Error::new(io::ErrorKind::TimedOut, "it had not ended")),
        }
    });
    let coffer = coffer();
    let known = known(&[("place", "one"), ("mark", "m")]);
    let not = bench.under(&[], |programs| programs.make_place(place(&coffer), &known));
    let not = not.unwrap_err();
    assert_eq!(not.cause, Cause::Left);
    assert_eq!(not.said, "coffer make: it had not ended");
}

// Requirement: Placeholders of a making run stand there alone

#[test]
fn sees_the_few_and_what_its_definition_names_and_then_its_own() {
    let bench = Bench::new(&["coffer"], versioned("2.0.0", "[]"));
    let coffer = coffer();
    let shell = [
        ("COFFER_TOKEN", "old"),
        ("COFFER_APP", "false"),
        ("COFFER_FOLDER", "/home/a/.coffer"),
        ("SHELLS_OWN", "theirs"),
    ];
    bench.under(&shell, |programs| {
        let before = known(&[("place", "one")]);
        programs.accounts(place(&coffer), &before, None).unwrap();
        let after = known(&[("place", "one"), ("account", "A2")]);
        programs.list(place(&coffer), &after).unwrap();
    });
    let calls = bench.calls();
    let [version, accounts, list] = calls.as_slice() else {
        panic!("{:?}", bench.lines())
    };
    for call in [version, accounts, list] {
        assert_eq!(call.var("COFFER_TOKEN"), None);
        assert_eq!(call.var("ADAPTERS_OWN"), None);
        assert_eq!(call.var("SHELLS_OWN"), None);
        assert!(call.var("COFFER_FOLDER").is_some() && call.var("PATH").is_some());
    }
    assert_eq!(accounts.var("COFFER_APP"), Some(OsStr::new("true")));
    assert_eq!(accounts.var("COFFER_ACCOUNT"), None);
    assert_eq!(list.var("COFFER_ACCOUNT"), Some(OsStr::new("A2")));
}

/// A variable that a key's `pass_env` names is the person's word of where a
/// session is kept, so its own runs see it, and npm does not.
#[test]
fn sees_what_the_key_names_as_the_shell_has_it() {
    let skyline = skyline();
    for shell in [&[("SKYLINE_IN_KEYCHAIN", "true")][..], &[]] {
        let bench = Bench::new(&["npm"], |_| Ran::exited(0, "[]", ""));
        bench.under(shell, |programs| {
            programs.open(key(&skyline)).unwrap();
            assert_eq!(programs.close(), Vec::<String>::new());
        });
        let calls = bench.calls();
        assert_eq!(calls[0].var("SKYLINE_IN_KEYCHAIN"), None);
        for call in &calls[1..] {
            let expected = shell.first().map(|(_, value)| OsStr::new(value));
            assert_eq!(call.var("SKYLINE_IN_KEYCHAIN"), expected);
        }
    }
}

/// Each program gets what is its own alone: npm and the programs of one
/// provider see no secret of another's.
#[test]
fn sees_no_secret_that_its_definition_does_not_name() {
    let bench = Bench::new(&["coffer", "npm"], versioned("2.0.0", "[]"));
    let (coffer, skyline) = (coffer(), skyline());
    let shell = [
        ("COFFER_TOKEN", "theirs"),
        ("SKYLINE_TOKEN", "theirs"),
        ("OP_SERVICE_ACCOUNT_TOKEN", "theirs"),
        ("CLOUDFLARE_API_TOKEN", "theirs"),
        ("GH_TOKEN", "theirs"),
    ];
    bench.under(&shell, |programs| {
        let of_place = known(&[("place", "one")]);
        programs.list(place(&coffer), &of_place).unwrap();
        programs.open(key(&skyline)).unwrap();
        programs
            .accounts(key(&skyline), &Known::new(), None)
            .unwrap();
    });
    let calls = bench.calls();
    assert!(calls.len() >= 5, "{:?}", bench.lines());
    for call in &calls {
        for (name, _) in shell {
            assert_eq!(call.var(name), None, "{name} in {:?}", call.args_text());
        }
    }
}

/// The items are read as SecretSpec reads them a moment later, by the person's
/// own sign-in, by the variables that `items` names and by no other.
#[test]
fn sees_the_persons_own_sign_in_where_the_items_are_read() {
    let coffer = coffer();
    let of = Of::Held(&coffer, coffer.making.place.as_ref().unwrap());
    let items = r#"[{"id":"i1","title":"secretspec/timber/default/KEY"}]"#;
    let bench = Bench::new(&["coffer"], versioned("2.0.0", items));
    let shell = [
        ("COFFER_TOKEN", "theirs"),
        ("COFFER_SESSION", "old"),
        ("CLOUDFLARE_API_TOKEN", "theirs"),
        ("AWS_PROFILE", "theirs"),
        ("SSH_AUTH_SOCK", "theirs"),
    ];
    bench.under(&shell, |programs| {
        for with in [
            &[("place", "one")][..],
            &[("place", "one"), ("account", "A1")],
        ] {
            let held = programs.held(of, &known(with)).unwrap();
            assert_eq!(held[0].name, "secretspec/timber/default/KEY");
        }
    });
    let calls = bench.calls();
    assert_eq!(bench.lines()[1..], ["coffer items one", "coffer items one"]);
    for (call, account) in calls[1..].iter().zip([None, Some(OsStr::new("A1"))]) {
        assert_eq!(call.var("COFFER_TOKEN"), Some(OsStr::new("theirs")));
        assert_eq!(call.var("COFFER_SESSION"), None);
        // What a bolt's deploy never sees, a person's store may be opened by.
        assert_eq!(call.var("AWS_PROFILE"), Some(OsStr::new("theirs")));
        for other in ["CLOUDFLARE_API_TOKEN", "SSH_AUTH_SOCK"] {
            assert_eq!(call.var(other), None, "{other}");
        }
        assert_eq!(call.var("COFFER_ACCOUNT"), account);
        assert!(call.apart.is_none());
    }
}

#[test]
fn sees_a_key_in_its_variable_only_where_it_is_tried() {
    let bench = Bench::new(&["npm"], |_| {
        Ran::exited(0, r#"[{"id":"1","name":"a"}]"#, "")
    });
    let skyline = skyline();
    let account = known(&[("account", "A1")]);
    bench.under(&[("SKYLINE_TOKEN", "old")], |programs| {
        programs
            .accounts(key(&skyline), &Known::new(), None)
            .unwrap();
        programs
            .accounts(key(&skyline), &Known::new(), Some(&hidden("new")))
            .unwrap();
        programs
            .try_key(key(&skyline), &account, &hidden("new"), false)
            .unwrap();
    });
    let calls = bench.calls();
    let seen: Vec<_> = calls.iter().map(|call| call.var("SKYLINE_TOKEN")).collect();
    let new = Some(OsStr::new("new"));
    assert_eq!(seen, [None, None, new, new]);
    assert_eq!(calls[3].var("SKYLINE_ACCOUNT"), Some(OsStr::new("A1")));
    for call in &calls {
        assert!(!call.args_text().iter().any(|arg| arg.contains("new")));
    }
}

// Requirement: A making run's answer is read by JSON pointers

/// What `coffer` answers a making with, over a run that printed `printed`,
/// said `said` and exited with `code`.
fn made<T>(
    (code, printed, said): (i32, &'static str, &'static str),
    make: impl FnOnce(&Programs, Of<'_>, &Known) -> T,
) -> T {
    let bench = Bench::new(&["coffer"], move |call| {
        match call.args_text() == ["--version"] {
            true => Ran::exited(0, "2.0.0", ""),
            false => Ran::exited(code, printed, said),
        }
    });
    let known = known(&[
        ("place", "one"),
        ("place_id", "v1"),
        ("mark", "m"),
        ("sign_in_name", "s"),
    ]);
    bench.under(&[], |programs| make(programs, place(&coffer()), &known))
}

#[test]
fn answer_of_an_empty_pointer_is_the_whole_output_less_its_last_newline() {
    for (printed, value) in [
        ("ops_abc\n", "ops_abc"),
        ("ops_abc", "ops_abc"),
        ("a\n\n", "a\n"),
    ] {
        let made = made((0, printed, ""), |programs, of, known| {
            programs.make_sign_in(of, known)
        });
        assert_eq!(made.unwrap()["access_token"], hidden(value));
    }
}

#[test]
fn answer_is_read_by_its_pointers_in_each_item_of_a_list() {
    let printed = r#"[{"id":"A1","at":{"name":"one"}},{"id":"A2","at":{"name":"two"}}]"#;
    let items = made((0, printed, ""), |programs, of, known| {
        programs.accounts(of, known, None)
    });
    let items = items.unwrap();
    let items: Vec<_> = items
        .iter()
        .map(|it| (it.id.as_str(), it.name.as_str()))
        .collect();
    assert_eq!(items, [("A1", "one"), ("A2", "two")]);
    let id = made((0, r#"{"id":"v7"}"#, ""), |programs, of, known| {
        programs.make_place(of, known)
    });
    assert_eq!(id, Ok("v7".into()));
    let mark = made((0, r#"{"words":null}"#, ""), |programs, of, known| {
        programs.mark(of, known)
    });
    assert_eq!(mark, Ok(String::new()));
}

#[test]
fn answer_with_nothing_at_its_pointer_leaves_what_was_made() {
    for printed in [
        "",
        "not JSON the_value",
        r#"{"other":"the_value"}"#,
        r#"{"id":7}"#,
    ] {
        let not = made((0, printed, ""), |programs, of, known| {
            programs.make_place(of, known)
        });
        let not = not.unwrap_err();
        assert_eq!(not.cause, Cause::Left, "{printed}");
        assert!(!not.said.contains("the_value"), "{}", not.said);
    }
    let list = made((0, "{}", ""), |programs, of, known| {
        programs.list(of, known)
    });
    assert_eq!(list.unwrap_err().cause, Cause::Refused);
}

#[test]
fn answer_that_failed_is_the_programs_words_on_one_line() {
    let not = made(
        (1, "", "[ERROR]\n  not\x1b allowed\n"),
        |programs, of, known| programs.make_place(of, known),
    );
    assert_eq!(not, Err(Not::refused("coffer make: [ERROR] not allowed")));
    let not = made((3, "", ""), |programs, of, known| {
        programs.make_place(of, known)
    });
    assert_eq!(not, Err(Not::refused("coffer make: exit status: 3")));
}

/// A program that repeats a value in its words, plain and in JSON's escapes,
/// has none of them said.
#[test]
fn answer_that_repeats_a_value_is_not_said() {
    let skyline = skyline();
    for said in ["no: k/y\"1", r#"{"error":"no: k\/y\"1"}"#] {
        let bench = Bench::new(&["npm"], move |_| Ran::exited(1, "", said));
        let not = bench.under(&[], |programs| {
            programs.try_key(
                key(&skyline),
                &known(&[("account", "a")]),
                &hidden("k/y\"1"),
                false,
            )
        });
        let said = not.unwrap_err().said;
        assert!(
            said.contains("not shown") && !said.contains("y\"1"),
            "{said}"
        );
    }
    let not = made(
        (1, "ops_abc\n", "made ops_abc and failed"),
        |programs, of, known| programs.make_sign_in(of, known),
    );
    let said = not.unwrap_err().said;
    assert!(
        said.contains("not shown") && !said.contains("ops_abc"),
        "{said}"
    );
    assert!(!format!("{:?}", hidden("ops_abc")).contains("ops_abc"));
}

// Requirement: A key is tried at its provider before it is kept

#[test]
fn answer_of_a_key_just_made_is_waited_for_and_of_a_pasted_one_not() {
    let skyline = skyline();
    let tried = |refusals: usize, just_made: bool| {
        let left = Cell::new(refusals);
        let bench = Bench::new(&["npm"], move |_| match left.get() {
            0 => Ran::exited(0, "", ""),
            more => {
                left.set(more - 1);
                Ran::exited(1, "", "unknown key")
            }
        });
        let answer = bench.under(&[], |programs| {
            let account = known(&[("account", "a")]);
            programs.try_key(key(&skyline), &account, &hidden("new"), just_made)
        });
        (answer.is_ok(), bench.calls().len() - 1)
    };
    assert_eq!(tried(3, true), (true, 4));
    // At once, and then every two seconds for thirty.
    assert_eq!(tried(100, true), (false, 16));
    assert_eq!(tried(1, false), (false, 1));
}

// Requirement: A session is timber's own and ends before the setup does

/// The records that `bench`'s state folder holds.
fn records(bench: &Bench) -> Vec<Record> {
    Records::of(&bench.state()).all().unwrap()
}

/// The session that an earlier run left.
const LEFT: &str = "timber-init-0123456789abcdef";

/// The profile that the person made, by the name that is nearest to timber's.
const THEIRS: &str = "timber-init";

fn record(session: &str, opened: bool) -> Record {
    Record {
        adapter: "skyline".into(),
        variable: Some("SKYLINE_TOKEN".into()),
        session: session.into(),
        opened,
    }
}

/// A computer whose `sky` keeps profiles as Cloudflare's `cf` does: opening
/// one that is there signs in over it, and closing one that is not fails.
struct Sky {
    bench: Bench,
    profiles: Rc<RefCell<Vec<String>>>,
    /// Each run, with the records that stood as it began.
    stood: Rc<RefCell<Vec<(String, Vec<Record>)>>>,
    /// The verbs that it refuses.
    refuses: Rc<RefCell<Vec<&'static str>>>,
}

impl Sky {
    fn new() -> Sky {
        let at: Rc<RefCell<PathBuf>> = Rc::default();
        let profiles = Rc::new(RefCell::new(vec![THEIRS.to_string()]));
        let stood: Rc<RefCell<Vec<(String, Vec<Record>)>>> = Rc::default();
        let refuses: Rc<RefCell<Vec<&'static str>>> = Rc::default();
        let (state, held) = (at.clone(), profiles.clone());
        let (keeps, refused) = (stood.clone(), refuses.clone());
        let bench = Bench::new(&["npm"], move |call| {
            let args = call.args_text();
            let records = Records::of(&state.borrow()).all().unwrap();
            keeps.borrow_mut().push((args.join(" "), records));
            if refused.borrow().contains(&args[0].as_str()) {
                return Ran::exited(1, "", "no answer");
            }
            let mut held = held.borrow_mut();
            let is_there = args.get(1).is_some_and(|name| held.contains(name));
            match (args[0].as_str(), is_there) {
                ("in", false) => held.push(args[1].clone()),
                ("out", true) => held.retain(|name| *name != args[1]),
                ("out", false) => return Ran::exited(1, "", "no such profile"),
                ("ins", _) => {
                    let listed = held.iter().map(|name| serde_json::json!({ "name": name }));
                    let listed: Vec<_> = listed.collect();
                    return Ran::exited(0, serde_json::json!(listed).to_string(), "");
                }
                _ => {}
            }
            Ran::exited(0, "[]", "")
        });
        at.replace(bench.state());
        Sky {
            bench,
            profiles,
            stood,
            refuses,
        }
    }

    /// The session `name` that an earlier run opened, and its record.
    fn left(&self, name: &str, opened: bool) {
        self.profiles.borrow_mut().push(name.into());
        let records = Records::of(&self.bench.state());
        records.write(&record(name, opened)).unwrap();
    }

    fn runs(&self) -> Vec<String> {
        self.stood
            .borrow()
            .iter()
            .map(|(run, _)| run.clone())
            .collect()
    }
}

#[test]
fn session_is_recorded_before_it_opens_and_dropped_once_it_closed() {
    let sky = Sky::new();
    let bench = &sky.bench;
    let skyline = skyline();
    let name = bench.under(&[("SKYLINE_TOKEN", "old")], |programs| {
        let name = programs.session().unwrap().to_string();
        programs.open(key(&skyline)).unwrap();
        programs.open(key(&skyline)).unwrap();
        assert_eq!(records(bench), [record(&name, true)]);
        assert_eq!(programs.close(), Vec::<String>::new());
        assert_eq!(records(bench), []);
        name
    });
    assert_eq!(
        *sky.stood.borrow(),
        [
            (format!("in {name}"), vec![record(&name, false)]),
            (format!("out {name}"), vec![record(&name, true)]),
        ]
    );
    let calls = bench.calls();
    // The provider's page is opened from timber's own terminal.
    assert!(calls[1].terminal && !calls[2].terminal);
    assert!(calls.iter().all(|call| call.var("SKYLINE_TOKEN").is_none()));
}

/// A person may have a profile of any name, so timber neither signs in over
/// one nor ends it, also where they refuse on the page.
#[test]
fn session_has_a_name_of_its_run_and_leaves_the_persons_as_they_were() {
    let skyline = skyline();
    let mut names = Vec::new();
    for refused in [&[][..], &["in"]] {
        let sky = Sky::new();
        sky.refuses.replace(refused.to_vec());
        sky.bench.under(&[], |programs| {
            names.push(programs.session().unwrap().to_string());
            assert_eq!(programs.open(key(&skyline)).is_ok(), refused.is_empty());
        });
        assert_eq!(*sky.profiles.borrow(), [THEIRS]);
        let runs = sky.runs();
        assert!(runs.iter().all(|run| !run.ends_with(THEIRS)), "{runs:?}");
    }
    assert_ne!(names[0], names[1]);
    assert!(names.iter().all(|name| name.starts_with("timber-init-")));
}

#[test]
fn session_that_is_refused_leaves_no_record() {
    let sky = Sky::new();
    sky.refuses.replace(vec!["in"]);
    let skyline = skyline();
    let not = sky
        .bench
        .under(&[], |programs| programs.open(key(&skyline)));
    assert_eq!(not, Err(Not::refused("sky in: no answer")));
    assert_eq!(records(&sky.bench), []);
}

#[test]
fn session_still_open_as_the_run_ends_is_closed() {
    let sky = Sky::new();
    let skyline = skyline();
    sky.bench
        .under(&[], |programs| programs.open(key(&skyline)).unwrap());
    assert_eq!(*sky.profiles.borrow(), [THEIRS]);
    assert_eq!(records(&sky.bench), []);
}

#[test]
fn session_that_an_earlier_run_left_is_closed_by_the_next() {
    for opened in [true, false] {
        let sky = Sky::new();
        sky.left(LEFT, opened);
        let left = sky.bench.under(&[], |programs| programs.close_left());
        assert_eq!(left, Vec::<String>::new());
        assert_eq!(sky.runs(), [format!("out {LEFT}")]);
        assert_eq!(*sky.profiles.borrow(), [THEIRS]);
        assert_eq!(records(&sky.bench), []);
    }
    let sky = Sky::new();
    let left = sky.bench.under(&[], |programs| programs.close_left());
    assert!(left.is_empty());
    assert!(sky.bench.calls().is_empty() && !sky.bench.state().exists());
}

/// A run cut off while the program closed its session leaves the record of one
/// that is gone, as a person does who deletes the profile.
#[test]
fn session_that_is_gone_already_is_dropped_and_another_can_be_opened() {
    let sky = Sky::new();
    sky.left(LEFT, true);
    sky.profiles.borrow_mut().retain(|name| name != LEFT);
    let skyline = skyline();
    sky.bench.under(&[], |programs| {
        assert_eq!(programs.close_left(), Vec::<String>::new());
        assert_eq!(records(&sky.bench), []);
        assert_eq!(programs.open(key(&skyline)), Ok(()));
        assert_eq!(programs.close(), Vec::<String>::new());
    });
}

/// An opening that never ended may have signed in, so its record stays until
/// the session is known to be gone.
#[test]
fn session_that_may_be_open_is_kept_until_it_is_known_to_be_gone() {
    let sky = Sky::new();
    sky.left(LEFT, false);
    sky.refuses.replace(vec!["out", "ins"]);
    let left = sky.bench.under(&[], |programs| programs.close_left());
    assert_eq!(left.len(), 1);
    assert!(
        left[0].contains(LEFT) && left[0].contains("may be"),
        "{}",
        left[0]
    );
    assert_eq!(records(&sky.bench), [record(LEFT, false)]);

    // Where no program can be had, nothing is known of it.
    let offline = Bench::new(&[], |_| Ran::exited(0, "", ""));
    let records_there = Records::of(&offline.state());
    records_there.write(&record(LEFT, false)).unwrap();
    let left = offline.under(&[], |programs| programs.close_left());
    assert_eq!(left.len(), 1);
    assert_eq!(records(&offline), [record(LEFT, false)]);

    sky.refuses.take();
    let left = sky.bench.under(&[], |programs| programs.close_left());
    assert_eq!((left.len(), records(&sky.bench).len()), (0, 0));
    assert_eq!(*sky.profiles.borrow(), [THEIRS]);
}

/// A refused opening whose session cannot be read is said by this run.
#[test]
fn session_whose_opening_is_refused_and_that_cannot_be_read_is_named() {
    let sky = Sky::new();
    sky.refuses.replace(vec!["in", "out", "ins"]);
    let skyline = skyline();
    let said = sky.bench.under(&[], |programs| {
        programs.open(key(&skyline)).unwrap_err();
        let name = programs.session().unwrap().to_string();
        let said = programs.close();
        assert_eq!(records(&sky.bench), [record(&name, false)]);
        said
    });
    assert!(said.len() == 1 && said[0].contains("may be"), "{said:?}");
}

/// One that does not close keeps its record, is named, and none is opened.
#[test]
fn session_whose_closing_fails_is_kept_and_no_other_is_opened() {
    let sky = Sky::new();
    sky.left(LEFT, true);
    sky.refuses.replace(vec!["out"]);
    let skyline = skyline();
    sky.bench.under(&[], |programs| {
        let left = programs.close_left();
        assert_eq!(left.len(), 1);
        for words in ["Skyline", LEFT, "no answer"] {
            assert!(left[0].contains(words), "{}", left[0]);
        }
        let not = programs.open(key(&skyline)).unwrap_err();
        assert_eq!(not.cause, Cause::Refused);
    });
    assert_eq!(records(&sky.bench), [record(LEFT, true)]);
    assert!(!sky.runs().iter().any(|run| run.starts_with("in ")));
}

#[test]
fn session_in_use_is_waited_for_and_never_closed_by_another() {
    let sky = Sky::new();
    let bench = &sky.bench;
    let skyline = skyline();
    bench.under(&[], |programs| {
        programs.open(key(&skyline)).unwrap();
        let (tells, told) = std::sync::mpsc::channel();
        let records = Records::of(&bench.state());
        let other = std::thread::spawn(move || {
            let held = records.lock(|| tells.send("waits").unwrap()).unwrap();
            let left = records.all().unwrap();
            drop(held);
            left
        });
        assert_eq!(told.recv().unwrap(), "waits");
        assert!(!other.is_finished());
        assert!(programs.close().is_empty());
        // The lock is let go as the run ends.
        std::thread::sleep(Duration::from_millis(50));
        assert!(!other.is_finished());
        OTHER.with(|kept| kept.replace(Some(other)));
    });
    let left = OTHER.with(|kept| kept.take()).unwrap().join().unwrap();
    assert_eq!(left, []);
    assert_eq!(sky.runs().len(), 2);
}

thread_local! {
    static OTHER: RefCell<Option<std::thread::JoinHandle<Vec<Record>>>> =
        const { RefCell::new(None) };
}

#[test]
fn account_of_a_place_is_kept_for_the_next_run_with_no_secret() {
    let bench = Bench::new(&[], |_| Ran::exited(0, "", ""));
    bench.under(&[], |programs| {
        assert_eq!(programs.account_of("coffer+token://one"), None);
        programs.keep_account("coffer+token://one", "A2");
    });
    bench.under(&[], |programs| {
        assert_eq!(programs.account_of("coffer+token://one"), Some("A2".into()));
        assert_eq!(programs.account_of("coffer+token://two"), None);
    });
}
