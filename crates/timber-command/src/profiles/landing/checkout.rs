//! git as it answers what the given landing, and the landing and drive store
//! profiles a binding makes, ask of a checkout a unit test made: a
//! stand-in for `git` that reads the checkout each run's `-C` names with
//! libgit2 in the test's own process, so no git runs
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). It answers
//! which file a commit's tree holds at a path, and its bytes; which
//! object a name or a commit's path names, which is how the given
//! landing asks whether the `HEAD` commit holds sluice's file; whether
//! one commit holds another; the common git directory; the settings of the
//! checkout's own file; the remotes, in the order git lists them; and the refs of the landing's copy, each as
//! git prints it. A remote never answers, as one that is not there, in
//! git's words naming its address. A folder that is not there, or that
//! holds no repository, is answered in git's words for each. Any other
//! run of git panics naming it. Of its writes it answers one alone, the
//! worktree of a deploy, as a copy of the checkout's files; real git's
//! writes are the binary tier's (`tests/end_to_end`).

use std::path::Path;

use git2::Repository;

use crate::profiles::run::stand_in::StandIn;
use crate::profiles::run::Ran;

/// A stand-in for `git`, answering each run for the checkout its `-C`
/// names, on this thread until it is dropped.
pub(crate) fn git() -> StandIn {
    StandIn::new("git", |call| {
        Ok(match crate::profiles::tree::stand_in::asked(call) {
            Some(args) => answer(&args),
            None => Ran::exited(1, "", ""),
        })
    })
}

/// What git answers `args`, `-C <checkout>` first and any `-c`
/// settings after it.
fn answer(args: &[String]) -> Ran {
    let [flag, dir, rest @ ..] = args else {
        panic!("git was run with no -C: git {}", args.join(" "));
    };
    assert_eq!(flag, "-C", "git was run with no -C: git {}", args.join(" "));
    let mut command = rest;
    while let [setting, _, after @ ..] = command {
        if setting != "-c" {
            break;
        }
        command = after;
    }
    let repo = match Repository::open(dir) {
        Ok(repo) => repo,
        Err(_) if !Path::new(dir).exists() => {
            return Ran::exited(
                128,
                "",
                format!("fatal: cannot change to '{dir}': No such file or directory\n"),
            )
        }
        Err(_) => {
            return Ran::exited(
                128,
                "",
                "fatal: not a git repository (or any of the parent directories): .git\n",
            )
        }
    };
    let command: Vec<&str> = command.iter().map(String::as_str).collect();
    match command.as_slice() {
        ["rev-parse", "--verify", "--quiet", spec] => match repo.revparse_single(spec) {
            Ok(object) => Ran::exited(0, format!("{}\n", object.id()), ""),
            Err(_) => Ran::exited(1, "", ""),
        },
        ["ls-tree", "-z", commit, "--", path] => {
            let entry = repo
                .revparse_single(commit)
                .and_then(|object| object.peel_to_tree())
                .and_then(|tree| tree.get_path(Path::new(path)));
            let listed = entry.map_or_else(
                |_| String::new(),
                |entry| {
                    let kind = entry.kind().expect("an entry's kind");
                    format!("{:06o} {kind} {}\t{path}\0", entry.filemode(), entry.id())
                },
            );
            Ran::exited(0, listed, "")
        }
        ["cat-file", "-e", spec] => match repo.revparse_single(spec) {
            Ok(_) => Ran::exited(0, "", ""),
            Err(_) => Ran::exited(128, "", format!("fatal: Not a valid object name {spec}\n")),
        },
        // No checkout of a unit test holds a submodule.
        ["ls-tree", "-r", "-z", "--full-tree", _] => Ran::exited(0, "", ""),
        ["worktree", "add", .., made, _] => {
            copied(Path::new(dir), Path::new(made));
            Ran::exited(0, "", "")
        }
        ["worktree", "remove", ..] => Ran::exited(0, "", ""),
        ["cat-file", "blob", id] => {
            let blob = git2::Oid::from_str(id).and_then(|id| repo.find_blob(id));
            Ran::exited(0, blob.expect("a blob listed").content(), "")
        }
        ["rev-parse", "HEAD"] => {
            let head = repo.revparse_single("HEAD").expect("the checkout's head");
            Ran::exited(0, format!("{}\n", head.id()), "")
        }
        ["rev-parse", "--is-inside-work-tree", "HEAD"] => {
            let head = repo.revparse_single("HEAD").expect("the checkout's head");
            Ran::exited(0, format!("{}\n{}\n", !repo.is_bare(), head.id()), "")
        }
        ["status", "--porcelain", "--untracked-files=no"] => {
            let mut tracked = git2::StatusOptions::new();
            tracked.include_untracked(false).include_ignored(false);
            let changed: String = repo
                .statuses(Some(&mut tracked))
                .expect("the checkout's status")
                .iter()
                .filter_map(|entry| Some(format!(" M {}\n", entry.path().ok()?)))
                .collect();
            Ran::exited(0, changed, "")
        }
        ["rev-parse", "--git-common-dir"]
        | ["rev-parse", "--path-format=absolute", "--git-common-dir"] => {
            let common = repo.commondir().display().to_string();
            Ran::exited(0, format!("{}\n", common.trim_end_matches('/')), "")
        }
        // The checkout's own file alone, so no test answers by the settings of
        // the computer it runs on.
        ["config", "--list", "--null", "--show-origin"] => {
            let config = repo.config().expect("the checkout's settings");
            let own = config
                .open_level(git2::ConfigLevel::Local)
                .expect("the checkout's own settings");
            let mut listed = Vec::new();
            let mut entries = own.entries(None).expect("the settings");
            while let Some(entry) = entries.next() {
                let entry = entry.expect("a setting");
                listed.extend(b"file:.git/config\0");
                listed.extend(entry.name_bytes());
                if entry.has_value() {
                    listed.push(b'\n');
                    listed.extend(entry.value_bytes());
                }
                listed.push(0);
            }
            Ran::exited(0, listed, "")
        }
        ["remote"] => {
            let listed = repo.remotes().expect("the checkout's remotes");
            let mut remotes: Vec<&str> = listed.iter().flatten().flatten().collect();
            remotes.sort_unstable();
            Ran::exited(
                0,
                remotes.iter().map(|r| format!("{r}\n")).collect::<String>(),
                "",
            )
        }
        ["merge-base", "--is-ancestor", ancestor, of] => {
            let commit = |spec: &str| {
                repo.revparse_single(spec)
                    .and_then(|object| object.peel_to_commit())
                    .map(|commit| commit.id())
                    .unwrap_or_else(|e| panic!("merge-base of {spec}, no commit: {e}"))
            };
            let (ancestor, of) = (commit(ancestor), commit(of));
            let holds = ancestor == of
                || repo
                    .graph_descendant_of(of, ancestor)
                    .expect("the checkout's history");
            Ran::exited(if holds { 0 } else { 1 }, "", "")
        }
        ["symbolic-ref", "--quiet", name] => {
            let found = repo.find_reference(name).ok();
            let named = found.and_then(|r| Some(r.symbolic_target().ok()??.to_string()));
            match named {
                Some(named) => Ran::exited(0, format!("{named}\n"), ""),
                None => Ran::exited(1, "", ""),
            }
        }
        ["ls-remote", rest @ ..] | ["fetch", rest @ ..] => {
            let remote = rest
                .iter()
                .find(|arg| !arg.starts_with('-'))
                .unwrap_or_else(|| panic!("git {} names no remote", command.join(" ")));
            let address = repo
                .find_remote(remote)
                .ok()
                .and_then(|r| r.url().ok().map(str::to_string))
                .unwrap_or_else(|| remote.to_string());
            Ran::exited(
                128,
                "",
                format!(
                    "fatal: '{address}' does not appear to be a git repository\n\
                     fatal: Could not read from remote repository.\n\n\
                     Please make sure you have the correct access rights\n\
                     and the repository exists.\n"
                ),
            )
        }
        ["for-each-ref", "--format=%(objectname) %(refname)", pattern] => {
            let under = if pattern.ends_with('/') {
                pattern.to_string()
            } else {
                format!("{pattern}/")
            };
            let mut held: Vec<(String, String)> = repo
                .references()
                .expect("the checkout's refs")
                .flatten()
                .filter_map(|r| Some((r.name().ok()?.to_string(), r.target()?.to_string())))
                .filter(|(name, _)| name == pattern || name.starts_with(&under))
                .collect();
            held.sort();
            let listed: String = held
                .iter()
                .map(|(name, object)| format!("{object} {name}\n"))
                .collect();
            Ran::exited(0, listed, "")
        }
        _ => panic!(
            "git {} was run, which the stand-in for a checkout does not answer",
            args.join(" ")
        ),
    }
}

/// Each file of `from` copied to `to`, but git's own.
fn copied(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a worktree's folder");
    for entry in std::fs::read_dir(from).expect("the checkout's files") {
        let from = entry.expect("a file of the checkout").path();
        let name = from.file_name().expect("a file's name");
        if name == ".git" {
            continue;
        }
        let to = to.join(name);
        if from.is_dir() {
            copied(&from, &to);
        } else {
            std::fs::copy(&from, &to).expect("a file copied");
        }
    }
}
