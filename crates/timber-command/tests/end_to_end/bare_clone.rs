//! A publish and an apply as a runner of the drive starts them: in a worktree
//! of a bare clone, which git gives no `branch.main.remote`, and beside a
//! second such clone. The remote is the one that the bindings file's
//! `[landing]` names, so a version that one clone made is there for the other.
//! The computer is `own_computer`'s. Needs moon and ssh-keygen, so it is in
//! the tools layer.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use crate::own_computer::{answered, command, Host, ADDRESS, STUDIO};
use crate::scratch::{git, reached_by_ssh, Repo};
use crate::terminal::Terminal;

/// The computer with a first landing that no version holds.
fn computer() -> Host {
    let host = Host::new();
    host.signs_as(STUDIO);
    host.land("feat: the site");
    host
}

/// A runner's bare clone of the remote, and the worktree of a branch of its
/// own that the runner works in.
struct Runner<'h> {
    host: &'h Host,
    clone: Repo,
    place: PathBuf,
}

impl<'h> Runner<'h> {
    fn of(host: &'h Host, name: &str) -> Runner<'h> {
        let root = host.scratch.path();
        let clone = Repo {
            path: root.join(format!("{name}.git")),
        };
        let (remote, at) = (&host.scratch.remote, &clone.path);
        let (from, to) = (remote.to_str().unwrap(), at.to_str().unwrap());
        git(&root, &["clone", "-q", "--bare", from, to]);
        reached_by_ssh(at, remote, ADDRESS, "studio");
        let set = clone.git(&["config", "--list", "--local"]);
        assert!(!set.contains("branch.main"), "no bare clone: {set}");
        let place = root.join(name);
        let branch = format!("place/{name}");
        let to = place.to_str().unwrap();
        clone.git(&["worktree", "add", "-q", "-b", &branch, to, "main"]);
        Runner { host, clone, place }
    }

    /// The built binary to run in the place with `args`, on a clock that git
    /// reads too: a fixed date would say that timber's copy of the remote was
    /// fetched long ago.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = command(&self.host.scratch.path(), &self.place, args);
        command.env_remove("GIT_COMMITTER_DATE");
        command
    }

    /// The built binary run in the place with `args` and `--json`.
    fn timber(&self, args: &[&str]) -> (Option<i32>, Value) {
        answered(self.command(&[args, &["--json"]].concat()))
    }

    /// `timber publish`, which must end well: the version and its index.
    fn publishes(&self) -> (String, String) {
        let (code, json) = self.timber(&["publish"]);
        assert_eq!(code, Some(0), "{json}");
        let version = &json["publish"]["value"]["components"][0]["value"];
        assert_eq!(version["published"], "version", "{json}");
        let text = |name: &str| version[name].as_str().unwrap().to_string();
        (text("version"), text("index"))
    }
}

/// The bindings file's `[landing]` names no remote.
fn names_no_remote(host: &Host) {
    let file = host.scratch.path().join("config/timber/config.toml");
    let text = fs::read_to_string(&file).unwrap();
    let unnamed = text.replace("branch = { remote = \"origin\" }", "branch = {}");
    assert_ne!(unnamed, text);
    fs::write(&file, unnamed).unwrap();
}

/// The version tags that the remote holds, each with the commit it names.
fn tags(host: &Host) -> Vec<(String, String)> {
    let form = "--format=%(refname:short) %(objectname)";
    let listed = git(&host.scratch.remote, &["for-each-ref", form, "refs/tags"]);
    let pairs = listed.lines().filter_map(|line| line.split_once(' '));
    pairs.map(|(n, o)| (n.into(), o.into())).collect()
}

// Requirement: A version's tag is claimed at the landing's remote

#[test]
fn bare_clone_publishes_a_tag_that_a_second_clone_builds_on() {
    let host = computer();
    let first_landing = host.scratch.repo.head();
    let first = Runner::of(&host, "first");
    let (version, index) = first.publishes();
    assert_eq!(version, "0.1.0");
    let one = ("v0.1.0".to_string(), first_landing);
    assert_eq!(tags(&host), std::slice::from_ref(&one));

    // The same landing, from a clone that never saw the first's own tag.
    let second = Runner::of(&host, "second");
    second.clone.git(&["tag", "-d", "v0.1.0"]);
    assert_eq!(second.publishes(), (version, index.clone()));
    assert_eq!(tags(&host), std::slice::from_ref(&one));

    // The next landing is the next version, though neither clone's own `main`
    // has moved.
    host.scratch.repo.write("web/more.txt", "more");
    let next_landing = host.land("feat: the site grows");
    let (version, next) = second.publishes();
    assert_eq!(version, "0.2.0");
    assert_ne!(next, index);
    let two = ("v0.2.0".to_string(), next_landing);
    assert_eq!(tags(&host), [one, two]);
    assert_eq!(first.publishes(), (version, next));
}

/// The remote refuses the tag: the publish does not end well, and no version
/// stands in the clone as if it were everywhere.
#[test]
fn bare_clone_whose_remote_refuses_the_tag_publishes_nothing() {
    let host = computer();
    let hook = host.scratch.remote.join("hooks/pre-receive");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    let script = "#!/bin/sh\n\
                  while read -r old new name; do\n\
                  case \"$name\" in refs/tags/*) exit 1 ;; esac\n\
                  done\n";
    fs::write(&hook, script).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let runner = Runner::of(&host, "runner");
    let (code, json) = runner.timber(&["publish"]);
    assert_ne!(code, Some(0), "{json}");
    let answer = &json["publish"]["value"]["components"][0];
    assert_eq!(answer["error"]["kind"], "refused", "{json}");
    assert!(answer.to_string().contains("rejected"), "{json}");
    assert!(tags(&host).is_empty());
    assert_eq!(runner.clone.git(&["tag", "--list"]).trim(), "");
}

// Requirement: A publish needs a remote for its tag

#[test]
fn bare_clone_with_no_remote_named_anywhere_publishes_nothing_and_says_what_to_write() {
    let host = computer();
    names_no_remote(&host);

    let runner = Runner::of(&host, "runner");
    let (code, json) = runner.timber(&["publish"]);
    assert_eq!(code, Some(1), "{json}");
    let error = &json["publish"]["error"];
    assert_eq!(error["kind"], "refused", "{json}");
    let said = error.to_string();
    for words in [
        "[landing]",
        "branch.main.remote",
        "would stay in this clone",
    ] {
        assert!(said.contains(words), "no {words} in {said}");
    }
    assert!(tags(&host).is_empty());
    assert_eq!(runner.clone.git(&["tag", "--list"]).trim(), "");
}

// Requirement: Apply finds the installation at the landed head

/// Another clone's landing declares `preview` and its publish moves `beta`:
/// the first clone, whose own `main` holds neither, applies it.
#[test]
fn bare_clone_applies_what_another_clone_landed_since() {
    let host = computer();
    let first = Runner::of(&host, "first");
    first.publishes();

    let policy = host.scratch.repo.path.join(".config/timber.toml");
    let before = fs::read_to_string(&policy).unwrap();
    let folder = host.scratch.path().join("preview");
    let preview = format!(
        "{before}\n[installations.preview]\nchannel = \"beta\"\n\n\
         [installations.preview.target.folder]\npath = \"{}\"\n",
        folder.display()
    );
    fs::write(&policy, preview).unwrap();
    host.scratch.repo.write("web/more.txt", "more");
    let landed = host.land("feat: the site grows");
    let (version, index) = Runner::of(&host, "second").publishes();
    assert_eq!(version, "0.2.0");

    assert_ne!(first.clone.git(&["rev-parse", "main"]), landed);
    let (code, json) = first.timber(&["apply", "preview"]);
    assert_eq!(code, Some(0), "{json}");
    assert_eq!(json["value"]["version"], version.as_str(), "{json}");
    assert_eq!(json["value"]["applied"], true, "{json}");
    let state = fs::read_to_string(folder.with_extension("state")).unwrap();
    assert_eq!(state.lines().next(), Some(index.as_str()));
}

/// Whether another clone landed since is not known, so nothing is applied.
#[test]
fn bare_clone_whose_remote_does_not_answer_applies_nothing() {
    let host = computer();
    let runner = Runner::of(&host, "runner");
    runner.publishes();
    let remote = &host.scratch.remote;
    fs::rename(remote, remote.with_extension("away")).unwrap();

    let (code, json) = runner.timber(&["apply", "production"]);
    assert_eq!(code, Some(3), "{json}");
    assert_eq!(json["error"]["kind"], "unreadable", "{json}");
    assert!(json["error"].to_string().contains("landing"), "{json}");
    assert!(!host.folder.exists(), "the site was put in place");
}

/// The remote does not answer. A person at the terminal is told so, and their
/// yes puts live what the channel names; the same command with `--yes` ends
/// with 3 and asks nothing.
#[test]
fn bare_clone_whose_remote_does_not_answer_applies_by_a_typed_yes_alone() {
    let host = computer();
    let runner = Runner::of(&host, "runner");
    let (_, index) = runner.publishes();
    let landed = host.scratch.repo.head();
    let remote = &host.scratch.remote;
    fs::rename(remote, remote.with_extension("away")).unwrap();
    let apply = |more: &[&str]| {
        let mut command = runner.command(&[&["apply", "production"], more].concat());
        // A person's terminal, though a job runs this test.
        command.env_remove("GITHUB_ACTIONS");
        Terminal::run(command)
    };

    let (code, shown) = apply(&["--yes"]).ended();
    assert_eq!(code, Some(3), "{shown}");
    assert!(!host.folder.exists(), "{shown}");

    let mut terminal = apply(&[]);
    terminal.waits_for("live? [y/N]");
    let policy = format!("The policy and its roots are from {landed}, read ");
    let asked = terminal.shown();
    assert!(asked.contains(&policy), "{asked}");
    assert!(asked.contains("does not appear to be a git"), "{asked}");
    terminal.types("y");
    let (code, shown) = terminal.ended();
    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(shown.matches(&policy).count(), 2, "{shown}");
    assert_eq!(host.runs(), index);
}

/// A clone that a person works in, at the remote's `main`, a landing made
/// since timber last read it, and a commit of their own that never landed.
fn pulled(host: &Host) -> (Repo, String) {
    let clone = host.scratch.clone_as("person");
    reached_by_ssh(&clone.path, &host.scratch.remote, ADDRESS, "studio");
    let (code, json) = answered(command(
        &host.scratch.path(),
        &clone.path,
        &["publish", "--json"],
    ));
    assert_eq!(code, Some(0), "{json}");
    host.scratch.repo.write("notes.txt", "a note");
    let landed = host.land("chore: a note");
    clone.git(&["pull", "-q", "origin", "main"]);
    clone.write("own.txt", "own");
    clone.commit("feat: never landed");
    (clone, landed)
}

/// `args` typed at a terminal in `clone`.
fn at_a_terminal(host: &Host, clone: &Repo, args: &[&str]) -> Terminal {
    let mut command = command(&host.scratch.path(), &clone.path, args);
    command.env_remove("GITHUB_ACTIONS");
    Terminal::run(command)
}

#[test]
fn clone_whose_remote_goes_away_after_a_pull_applies_by_the_pulled_landing() {
    let host = computer();
    let (clone, landed) = pulled(&host);
    let remote = &host.scratch.remote;
    fs::rename(remote, remote.with_extension("away")).unwrap();

    let (code, shown) = at_a_terminal(&host, &clone, &["apply", "production", "--yes"]).ended();
    assert_eq!(code, Some(3), "{shown}");
    let mut terminal = at_a_terminal(&host, &clone, &["apply", "production"]);
    terminal.waits_for("live? [y/N]");
    let policy = format!("The policy and its roots are from {landed}, merged ");
    let asked = terminal.shown();
    assert!(asked.contains(&policy), "{asked}");
    terminal.types("y");
    let (code, shown) = terminal.ended();
    assert_eq!(code, Some(0), "{shown}");
    assert!(!host.runs().is_empty(), "{shown}");
}

/// The version's tag is not in the clone, and the remote that holds it is away:
/// the act ends before anybody is asked.
#[test]
fn clone_that_lacks_the_versions_tag_applies_nothing_with_the_remote_away() {
    let host = computer();
    let (clone, _) = pulled(&host);
    clone.git(&["tag", "-d", "v0.1.0"]);
    let remote = &host.scratch.remote;
    fs::rename(remote, remote.with_extension("away")).unwrap();

    let (code, shown) = at_a_terminal(&host, &clone, &["apply", "production"]).ended();
    assert_eq!(code, Some(3), "{shown}");
    assert!(!shown.contains("[y/N]"), "{shown}");
    assert!(
        shown.contains("The policy and its roots are from "),
        "{shown}"
    );
    assert!(!host.folder.exists(), "{shown}");
}

/// The clone has the version's tag, whose commit no copy of the remote's `main`
/// holds: whether it landed is not known, so nobody is asked.
#[test]
fn bare_clone_whose_copy_lacks_the_versions_commit_is_refused_with_the_remote_away() {
    let host = computer();
    let first = Runner::of(&host, "first");
    first.publishes();
    host.scratch.repo.write("web/more.txt", "more");
    let landed = host.land("feat: the site grows");
    assert_eq!(Runner::of(&host, "second").publishes().0, "0.2.0");
    first.clone.git(&["fetch", "-q", "origin", "tag", "v0.2.0"]);
    let remote = &host.scratch.remote;
    fs::rename(remote, remote.with_extension("away")).unwrap();

    let mut command = first.command(&["apply", "production"]);
    command.env_remove("GITHUB_ACTIONS");
    let (code, shown) = Terminal::run(command).ended();
    assert_eq!(code, Some(1), "{shown}");
    let words = format!("main had not landed {landed} as last fetched");
    assert!(shown.contains(&words), "{shown}");
    assert!(!shown.contains("[y/N]"), "{shown}");
    assert!(!host.folder.exists(), "{shown}");
}

// Requirement: A move is judged by the newest landing that is known

/// Another clone's landing makes `beta` manual and adds `preview`, which lists
/// no one: the first clone, whose own `main` holds neither, answers both by it.
#[test]
fn bare_clone_follows_and_promotes_by_the_policy_that_another_clone_landed() {
    let host = computer();
    let first = Runner::of(&host, "first");
    let (version, _) = first.publishes();
    let policy = host.scratch.repo.path.join(".config/timber.toml");
    let before = fs::read_to_string(&policy).unwrap();
    let channels = "\n[channels.beta]\npolicy = \"manual\"\n\n[channels.preview]\n";
    fs::write(&policy, before + channels).unwrap();
    let landed = host.land("chore: beta waits for a person");
    assert_ne!(first.clone.git(&["rev-parse", "main"]), landed);

    let (code, json) = first.timber(&["follow", &version]);
    assert_eq!(code, Some(1), "{json}");
    assert_eq!(json["value"]["policy_at"], landed.as_str(), "{json}");
    let channels = json["value"]["channels"].as_array().unwrap();
    let names: Vec<&Value> = channels.iter().map(|c| &c["channel"]["name"]).collect();
    assert_eq!(names, ["preview"], "{json}");

    // The same while the remote does not answer, and as of when.
    let remote = &host.scratch.remote;
    let away = remote.with_extension("away");
    fs::rename(remote, &away).unwrap();
    let (code, json) = first.timber(&["follow", &version]);
    assert_eq!(code, Some(1), "{json}");
    assert_eq!(json["value"]["policy_at"], landed.as_str(), "{json}");
    let policy = format!("The policy and its roots are from {landed}, read ");
    let said = json["warnings"][1].as_str().unwrap();
    assert!(said.starts_with(&policy), "{json}");
    fs::rename(&away, remote).unwrap();

    // No member is listed, so the ask is refused for that, and not as one of
    // a channel that the policy does not have.
    let (code, json) = first.timber(&["promote", &version, "--to", "preview"]);
    assert_eq!(code, Some(1), "{json}");
    assert_eq!(json["error"]["kind"], "refused", "{json}");
}

// Requirement: A publish needs a repository with a remote

/// The bindings file's `[landing]` table and its line, which `to` replaces.
fn landing_becomes(host: &Host, to: &str) {
    let file = host.scratch.path().join("config/timber/config.toml");
    let text = fs::read_to_string(&file).unwrap();
    let from = "[landing]\nbranch = { remote = \"origin\" }\n";
    assert!(text.contains(from), "{text}");
    fs::write(&file, text.replace(from, to)).unwrap();
}

/// `timber publish` in `repo`, which has no remote, is refused before anything
/// is made. A person then does what its lines say, with a new bare repository
/// as the remote, and publishes: what the first and the last printed.
fn follows_the_lines(host: &Host, repo: &Repo) -> (String, String) {
    let publish = || {
        let mut command = command(&host.scratch.path(), &repo.path, &["publish"]);
        command.env_remove("GIT_COMMITTER_DATE");
        let out = command.output().unwrap();
        let text = |bytes| String::from_utf8_lossy(bytes).into_owned();
        (out.status.code(), text(&out.stdout) + &text(&out.stderr))
    };
    let (code, refused) = publish();
    assert_eq!(code, Some(1), "{refused}");
    assert_eq!(repo.git(&["tag", "--list"]).trim(), "");

    let root = host.scratch.path();
    git(&root, &["init", "-q", "--bare", "-b", "main", "new.git"]);
    for line in refused.lines().filter_map(|line| line.strip_prefix("  ")) {
        let line = line.replace("<host>:<owner>/<name>.git", ADDRESS);
        if let Some(line) = line.strip_prefix("git ") {
            // The one quoted argument, a message, is the last.
            let (words, message) = line.split_once('"').unwrap_or((line, ""));
            let message = message.trim_end_matches('"');
            let mut args: Vec<&str> = words.split_whitespace().collect();
            args.extend(Some(message).filter(|message| !message.is_empty()));
            repo.git(&args);
        } else {
            let file = root.join("config/timber/config.toml");
            let text = fs::read_to_string(&file).unwrap();
            let held = text.lines().find(|line| line.starts_with("branch = "));
            fs::write(&file, text.replace(held.expect(&text), &line)).unwrap();
        }
        if line.starts_with("git remote add") {
            reached_by_ssh(&repo.path, &root.join("new.git"), ADDRESS, "studio");
        }
    }
    let (code, published) = publish();
    assert_eq!(code, Some(0), "{refused}\n{published}");
    (refused, published)
}

#[test]
fn repository_with_no_remote_publishes_once_the_lines_of_its_refusal_are_run() {
    for landing in [
        "",
        "[landing]\nbranch = {}\n",
        "[landing]\nbranch = { remote = \"origin\" }\n",
        "[landing]\nbranch = { remote = \"studio:sites/shop.git\" }\n",
    ] {
        let host = computer();
        landing_becomes(&host, landing);
        let repo = &host.scratch.repo;
        repo.git(&["remote", "remove", "origin"]);
        let (refused, _) = follows_the_lines(&host, repo);
        let asks = refused.contains("in the bindings file");
        let named = landing.is_empty() || landing.contains("\"origin\"");
        assert_eq!(asks, !named, "{refused}");
        let new = host.scratch.path().join("new.git");
        assert_eq!(git(&new, &["tag", "--list"]).trim(), "v0.1.0");
    }
}

/// The commits are on `master`, and there is no `main`.
#[test]
fn repository_on_master_publishes_once_the_lines_of_its_refusal_are_run() {
    let host = computer();
    let repo = &host.scratch.repo;
    repo.git(&["remote", "remove", "origin"]);
    repo.git(&["branch", "-m", "main", "master"]);
    let (refused, _) = follows_the_lines(&host, repo);
    assert!(refused.contains("  git branch main\n"), "{refused}");
    let new = host.scratch.path().join("new.git");
    assert_eq!(git(&new, &["tag", "--list"]).trim(), "v0.1.0");
}

/// From `git init` on, with no commit yet: the publish passes, and its empty
/// first commit is no version.
#[test]
fn empty_repository_publishes_once_the_lines_of_its_refusal_are_run() {
    let host = computer();
    landing_becomes(&host, "[landing]\nbranch = {}\n");
    let root = host.scratch.path();
    git(&root, &["init", "-q", "-b", "main", "empty"]);
    let repo = Repo {
        path: root.join("empty"),
    };
    let (refused, published) = follows_the_lines(&host, &repo);
    assert!(refused.contains("git commit --allow-empty"), "{refused}");
    assert!(
        published.contains("no component was touched"),
        "{published}"
    );
}
