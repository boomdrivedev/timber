//! The build seam bound to moon: each output is handed with the moon task
//! that makes it, which the core takes from the policy's declarations at
//! the revision, and this profile reads no policy
//! (`the-policy-seam-answers-the-repositorys-declarations`). Ensure, the
//! one operation that makes or replays an output, is one moon run of those
//! tasks in a checkout of exactly that revision, sharing the outputs
//! directory of the repository the build is bound over, as every checkout
//! on a host shares it, so an archive any of them holds is replayed.
//! Report reads moon's own record of the run, the task's hash its build
//! identity, and the task's files from moon's archive of that hash, or,
//! where moon kept none, from its store of outputs by digest. Left
//! reads a checkout's own run report and what moon keeps of each task there,
//! an archive or a manifest
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
//!
//! moon runs in ensure alone (a-publish-runs-no-build-tool,
//! the-moon-build-reads-an-outputs-files-from-its-archive-in-the-checkout):
//! report and left read where a task's files land from its archive in the
//! checkout, through `archive`, and restore writes an output's files from
//! the archive of the build identity it is given into the revision's
//! checkout. Report and left take a hash with no archive from moon's manifest,
//! through `manifest`, in the checkout's cache or the store that worktrees
//! share, whatever the workspace's settings say. Restore never does: its
//! files are the bytes of the entry it is given, which a signed pass names,
//! and a manifest is this host's own word. None of the three runs moon, so a
//! host with no moon reads a checkout and restores an output from an entry
//! rendered there.
//!
//! Every operation begins by reading the repository's common git
//! directory, and ensure then reads moon's version, so a repository that
//! cannot be reached answers every operation unreadable, and a moon that
//! cannot run answers ensure unreadable, with the tool's or the operating
//! system's words, before any answer of absent or refused
//! (absent-refused-and-unreadable-are-three-answers).

mod archive;
mod checkout;
mod manifest;
mod report;

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use timber_seams::{
    Build, BuildId, BuildTask, CacheEntry, Left, Outcome, OutputName, OutputTask, Report, Revision,
    Seam, SeamError, SeamResult, Source, Why,
};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};
use report::{Declared, RunReport, RUN_REPORT, STATES};

/// The variable that says where moon fetches its own plugins from.
const PLUGINS_FROM: &str = "MOON_BUILTIN_REGISTRY_NAMESPACE";

/// The build seam bound to moon over the repository at a path.
#[derive(Clone, Debug)]
pub struct Moon {
    repository: PathBuf,
    git: Tool,
    moon: Tool,
    /// `MOON_HOME`, where it is set.
    home: Option<OsString>,
}

fn source() -> Source {
    Source::new(Seam::Build, "moon")
}

/// The value of the variable `name`, where it is set and not empty.
fn named_by(name: &str) -> Option<OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

/// moon's home, as moon finds it: `set`, the value of `MOON_HOME`, else
/// `moon` in `XDG_DATA_HOME`, else `~/.moon`; none where no variable names
/// one.
fn home(set: Option<OsString>) -> Option<PathBuf> {
    (set.map(PathBuf::from))
        .or_else(|| named_by("XDG_DATA_HOME").map(|data| Path::new(&data).join("moon")))
        .or_else(|| named_by("HOME").map(|home| Path::new(&home).join(".moon")))
}

/// moon's home on this computer.
pub(in crate::profiles) fn moons_home() -> Option<PathBuf> {
    home(named_by("MOON_HOME"))
}

/// The archive of `build` that moon did not write, packed from the files it
/// keeps by digest, each held to its digest: in the cache of `checkout`, or in
/// the store that the worktrees of `common`, git's common directory, share,
/// with moon's home at `home`; `None` where moon keeps none of it.
pub(in crate::profiles) fn packed(
    checkout: &Path,
    common: &Path,
    home: Option<&Path>,
    build: &BuildId,
) -> SeamResult<Option<Vec<u8>>> {
    manifest::packed(&manifest::stores(checkout, common, home), build)
}

impl Moon {
    /// moon over the repository at `repository`, running `moon` and
    /// `git` as found on `PATH`, with moon's home where `MOON_HOME` says.
    pub fn new(repository: impl Into<PathBuf>) -> Moon {
        Moon {
            repository: repository.into(),
            git: Tool::new("git", source()),
            moon: Tool::new("moon", source()),
            home: named_by("MOON_HOME"),
        }
    }

    /// moon run as `program`.
    pub fn moon_program(mut self, program: impl Into<PathBuf>) -> Moon {
        self.moon = Tool::new(program, source());
        self
    }

    /// moon's home at `home`, as `MOON_HOME` names it.
    pub fn moon_home(mut self, home: impl Into<OsString>) -> Moon {
        self.home = Some(home.into());
        self
    }

    /// git run as `program`.
    pub fn git_program(mut self, program: impl Into<PathBuf>) -> Moon {
        self.git = Tool::new(program, source());
        self
    }

    /// The build seam and this profile, as every answer names them.
    pub fn source(&self) -> &Source {
        self.git.source()
    }
}

impl Moon {
    /// git run in the repository with `args`, answering when it exits
    /// with one of `allowed`.
    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.repository.as_os_str()];
        all.extend(args.iter().map(AsRef::as_ref));
        self.git
            .output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// The opening read of every operation: the repository's common git
    /// directory, where the checkouts are kept.
    fn common(&self) -> SeamResult<PathBuf> {
        let ran = self.git(
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            &[0],
        )?;
        Ok(PathBuf::from(
            String::from_utf8_lossy(&ran.stdout).trim_end_matches('\n'),
        ))
    }

    /// moon's version in the repository, read by ensure before anything
    /// is made, so neither absent nor refused is answered by an ensure
    /// that cannot run moon.
    fn version(&self) -> SeamResult<()> {
        let args = ["--version"];
        let ran = self.moon(&self.repository, &args)?;
        if ran.code != Some(0) {
            return Err(self.moon.failed(&args, &ran));
        }
        Ok(())
    }

    /// The commit `revision` names, resolved before anything is read at
    /// it (every-act-resolves-a-name-to-a-digest-first); absent when
    /// the repository holds none.
    fn commit(&self, revision: &Revision) -> SeamResult<String> {
        let ran = self.git(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{revision}^{{commit}}"),
            ],
            &[0, 1],
        )?;
        if ran.code != Some(0) {
            return Err(SeamError::absent(
                self.source(),
                format!("revision {revision}"),
            ));
        }
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_string())
    }

    /// moon run in `checkout` with `args`, with no variable of
    /// timber's own environment that names moon's settings or points
    /// git elsewhere, whatever it exits with. Of the `MOON_*` variables
    /// it keeps two alone: `MOON_BUILTIN_REGISTRY_NAMESPACE`, which says where
    /// moon's own plugins come from and sets nothing of the repository's: a
    /// computer that holds no plugin yet cannot fetch one without it; and
    /// `MOON_HOME`, by which the profile reads moon's shared store.
    fn moon<S: AsRef<OsStr>>(&self, checkout: &Path, args: &[S]) -> SeamResult<Ran> {
        let mut env_drop = vec!["MOON_*"];
        env_drop.extend(GIT_REPOSITORY_ENV);
        let plugins_from = std::env::var_os(PLUGINS_FROM);
        let kept: Vec<(&str, &OsStr)> = [
            (PLUGINS_FROM, plugins_from.as_deref()),
            ("MOON_HOME", self.home.as_deref()),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some((name, value?)))
        .collect();
        self.moon.ran(Some(checkout), args, &env_drop, &kept)
    }

    /// Where moon may keep the outputs of a task it ran in `checkout` by
    /// their digests.
    fn stores(&self, checkout: &Path, common: &Path) -> Vec<PathBuf> {
        manifest::stores(checkout, common, home(self.home.clone()).as_deref())
    }

    /// Where `target` says its outputs are, from `moon task <target>
    /// --json` in `checkout`, for ensure's check that a task left its
    /// declared files; no read but ensure's runs it.
    fn declared(&self, checkout: &Path, target: &str) -> SeamResult<Declared> {
        let args = ["task", target, "--json"];
        let ran = self.moon(checkout, &args)?;
        if ran.code != Some(0) {
            return Err(self.moon.failed(&args, &ran));
        }
        Declared::read(&ran.stdout).map_err(|why| self.moon.unreadable(&args, why))
    }

    /// The run report moon left in `checkout`, `None` when it left none.
    fn run_report(&self, checkout: &Path) -> SeamResult<Option<RunReport>> {
        let at = checkout.join(RUN_REPORT);
        let bytes = match fs::read(&at) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(self.unreadable_file(&at, e.to_string())),
        };
        RunReport::read(&bytes)
            .map(Some)
            .map_err(|why| self.unreadable_file(&at, why))
    }

    /// Whether the run before this one in `checkout` left what a report of each
    /// of `targets` reads: an archive or a manifest of its hash, for each that
    /// passed. moon answers a task from its own record of that run, and then
    /// writes no archive, though the outputs directory is now another
    /// worktree's or was emptied. So ensure takes the record away where this
    /// answers no, and moon replays the task or runs it. What can't be read
    /// is not left: the run makes it again, and the report answers for it.
    fn keeps(&self, checkout: &Path, common: &Path, targets: &BTreeSet<&str>) -> bool {
        let Ok(Some(report)) = self.run_report(checkout) else {
            return false;
        };
        let stores = self.stores(checkout, common);
        targets.iter().all(|target| {
            let Some(action) = report.task(target) else {
                return false;
            };
            let (Some(hash), Some(Outcome::Pass)) = (&action.hash, action.outcome()) else {
                return true;
            };
            let build = BuildId::new(hash.clone());
            matches!(archive::held(checkout, &build), Ok(true))
                || matches!(manifest::named(&stores, &build), Ok(Some(_)))
        })
    }

    fn unreadable_file(&self, path: &Path, said: String) -> SeamError {
        SeamError::unreadable(self.source(), path.display().to_string(), Some(said))
    }
}

impl Build for Moon {
    /// The tasks the outputs are handed with, run in one `moon exec` in
    /// the revision's checkout, continuing past a task that fails; moon's
    /// exit is no answer, since a task that failed is an outcome. An
    /// output is unmade when it is handed no task, when its task has no
    /// action in the run report, or when the files its task declares are
    /// not there. moon's record of an earlier run in the checkout is kept
    /// only where that run's archives or manifests are too ([`Moon::keeps`]).
    fn ensure(&self, revision: &Revision, outputs: &[OutputTask]) -> SeamResult<()> {
        let common = self.common()?;
        self.version()?;
        let commit = self.commit(revision)?;
        let checkout = self.checkout(&common, &commit)?;
        let targets: BTreeSet<&str> = outputs
            .iter()
            .filter_map(|output| output.task.as_ref().map(BuildTask::as_str))
            .collect();
        if !self.keeps(&checkout, &common, &targets) {
            let states = checkout.join(STATES);
            gone(fs::remove_dir_all(&states))
                .map_err(|e| self.unreadable_file(&states, e.to_string()))?;
        }
        let left = checkout.join(RUN_REPORT);
        gone(fs::remove_file(&left)).map_err(|e| self.unreadable_file(&left, e.to_string()))?;
        let mut made = BTreeSet::new();
        if !targets.is_empty() {
            let mut args = vec!["exec"];
            args.extend(&targets);
            args.extend(["--on-failure", "continue"]);
            let ran = self.moon(&checkout, &args)?;
            let Some(report) = self.run_report(&checkout)? else {
                return Err(self.moon.failed(&args, &ran));
            };
            for target in targets {
                if report.task(target).is_some()
                    && !self
                        .declared(&checkout, target)?
                        .files_in(&checkout)
                        .is_empty()
                {
                    made.insert(target);
                }
            }
        }
        let unmade: Vec<OutputName> = outputs
            .iter()
            .filter(|output| {
                !output
                    .task
                    .as_ref()
                    .is_some_and(|task| made.contains(task.as_str()))
            })
            .map(|output| output.output.clone())
            .collect();
        if unmade.is_empty() {
            Ok(())
        } else {
            Err(SeamError::refused(
                self.source(),
                Why::Unmade { outputs: unmade },
                None,
            ))
        }
    }

    /// The hash of the task `output` is handed with as the build
    /// identity, its status as the outcome, and, for a pass, the files
    /// moon's archive of that hash holds that are in the checkout, or its
    /// manifest names where there is no archive, from what moon recorded
    /// of the last ensure at the revision; a fail names no files, since
    /// moon archives no task that fails. Absent naming the output where it
    /// is handed no task, moon recorded nothing of its task, or its
    /// passing task left neither. No moon runs.
    fn report(&self, revision: &Revision, output: &OutputTask) -> SeamResult<Report> {
        let common = self.common()?;
        let commit = self.commit(revision)?;
        let name = &output.output;
        let absent = || SeamError::absent(self.source(), format!("output {name} at {commit}"));
        let Some(target) = output.task.as_ref().map(BuildTask::as_str) else {
            return Err(absent());
        };
        let Some(checkout) = self.made(&common, &commit) else {
            return Err(absent());
        };
        let Some(report) = self.run_report(&checkout)? else {
            return Err(absent());
        };
        let Some(action) = report.task(target) else {
            return Err(absent());
        };
        let (Some(hash), Some(outcome)) = (&action.hash, action.outcome()) else {
            return Err(absent());
        };
        let build = BuildId::new(hash.clone());
        let files = match outcome {
            Outcome::Fail => Vec::new(),
            Outcome::Pass => {
                let files = match archive::files(&checkout, &build)? {
                    Some(files) => Some(files),
                    None => manifest::files(&self.stores(&checkout, &common), &build)?,
                };
                there(&checkout, &files.ok_or_else(absent)?)
            }
        };
        Ok(Report {
            build,
            outcome,
            files,
        })
    }

    /// Each task the run report in the checkout at `at` records with a
    /// hash and an outcome, whose archive moon's outputs directory there
    /// holds, or, for a pass with none, whose manifest moon keeps, grouped by
    /// hash in the report's order: the hash as the build identity, the tasks
    /// with it, its outcome, and the files moon keeps of it that are there
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks). moon
    /// archives a task that passes, with declared outputs or none, and
    /// never one that fails, so a failed task is never named. The push that
    /// packs a manifest's files checks their bytes, so one build whose bytes
    /// are gone stops no other. A checkout
    /// with no run report ran nothing and answers an empty list. No moon
    /// runs.
    fn left(&self, at: &str) -> SeamResult<Vec<Left>> {
        let common = self.common()?;
        let checkout = Path::new(at);
        let Some(report) = self.run_report(checkout)? else {
            return Ok(Vec::new());
        };
        let mut left: Vec<Left> = Vec::new();
        for (target, action) in report.tasks() {
            let (Some(hash), Some(outcome)) = (&action.hash, action.outcome()) else {
                continue;
            };
            if let Some(same) = left.iter_mut().find(|l| l.build.as_str() == hash) {
                same.tasks.push(target.to_string());
                continue;
            }
            let build = BuildId::new(hash.clone());
            let files = match archive::files(checkout, &build)? {
                None if outcome == Outcome::Pass => {
                    manifest::named(&self.stores(checkout, &common), &build)?
                }
                files => files,
            };
            let Some(files) = files else {
                continue;
            };
            left.push(Left {
                build,
                tasks: vec![target.to_string()],
                outcome,
                files: there(checkout, &files),
            });
        }
        Ok(left)
    }

    /// The build of `entry`, a pass, and the files moon's archive of it holds
    /// outside `.moon/`, each written from the archive into the revision's
    /// checkout over what is there, as its path in the checkout; the
    /// checkout made and its outputs shared where it is missing, as ensure
    /// makes it, so the archive a projection rendered in the bound
    /// repository's outputs directory is the one read. Absent naming the
    /// output where the directory holds no archive of the build or the
    /// archive holds no file; refused, before the checkout is made, where
    /// the build is not a task hash, and before a file is written, where the
    /// archive's bytes are not the entry's. What moon's own store holds of the
    /// build is never taken, since nothing shows it to be the entry's bytes
    /// (a-pass-names-the-digest-of-each-file-its-check-made). No moon runs
    /// (a-publish-with-verdicts-asks-the-build-seam-for-nothing,
    /// the-moon-build-reads-an-outputs-files-from-its-archive-in-the-checkout).
    fn restore(
        &self,
        revision: &Revision,
        output: &OutputTask,
        entry: &CacheEntry,
    ) -> SeamResult<Report> {
        let build = &entry.build;
        let common = self.common()?;
        archive::checked(build)?;
        let commit = self.commit(revision)?;
        let checkout = self.checkout(&common, &commit)?;
        let name = &output.output;
        let absent = || SeamError::absent(self.source(), format!("output {name} at {commit}"));
        let files = match archive::restore(&checkout, entry)? {
            Some(files) if !files.is_empty() => files,
            _ => return Err(absent()),
        };
        Ok(Report {
            build: build.clone(),
            outcome: Outcome::Pass,
            files: files
                .iter()
                .map(|file| checkout.join(file).display().to_string())
                .collect(),
        })
    }
}

/// `removed`, where what was already not there counts as removed.
fn gone(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Each of `files`, paths from `checkout`'s root, that is a file there, as
/// its path in the checkout.
fn there(checkout: &Path, files: &[PathBuf]) -> Vec<String> {
    files
        .iter()
        .map(|file| checkout.join(file))
        .filter(|path| path.is_file())
        .map(|path| path.display().to_string())
        .collect()
}

#[cfg(test)]
pub(in crate::profiles) mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;

    use git2::build::CheckoutBuilder;
    use git2::{IndexAddOption, Repository, RepositoryInitOptions, Signature, Time};
    use tempfile::TempDir;
    use timber_seams::Outcome;

    use super::archive::tests::{archived, entry};
    pub(in crate::profiles) use super::manifest::tests::stored;
    use super::report::tests::{APP_TEST, RAN, WEB_BUILD};
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::under_env;

    /// A git repository in a temporary directory, made and committed to
    /// in the test's own process under a fixed author and date.
    pub(in crate::profiles::build::moon) struct Repo {
        dir: TempDir,
    }

    impl Repo {
        pub fn new() -> Repo {
            let dir = TempDir::new().unwrap();
            Repository::init_opts(
                dir.path(),
                RepositoryInitOptions::new().initial_head("main"),
            )
            .unwrap();
            Repo { dir }
        }

        pub fn path(&self) -> &Path {
            self.dir.path()
        }

        pub fn write(&self, path: &str, text: &str) {
            let at = self.path().join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, text).unwrap();
        }

        /// Everything written, committed by the fixed author at
        /// 2026-01-01T00:00:00Z; answers the commit.
        pub fn commit(&self, message: &str) -> String {
            let repo = Repository::open(self.path()).unwrap();
            let mut index = repo.index().unwrap();
            index.add_all(["*"], IndexAddOption::DEFAULT, None).unwrap();
            index.update_all(["*"], None).unwrap();
            index.write().unwrap();
            let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
            let parent = repo.head().ok().map(|h| h.peel_to_commit().unwrap());
            let parents: Vec<&git2::Commit> = parent.iter().collect();
            let author = Signature::new(
                "an author",
                "author@example.org",
                &Time::new(1_767_225_600, 0),
            )
            .unwrap();
            repo.commit(Some("HEAD"), &author, &author, message, &tree, &parents)
                .unwrap()
                .to_string()
        }

        /// moon's home in a test, so none reads the host's.
        pub fn home(&self) -> PathBuf {
            self.path().join(".git/moon-home")
        }

        pub fn moon(&self) -> Moon {
            Moon::new(self.path()).moon_home(self.home())
        }
    }

    /// A stand-in for git answering the moon build's own runs of it,
    /// each in the repository `-C` names, read and written in the test's
    /// own process with libgit2: the common git directory, a revision
    /// resolved to its commit or exit 1 where the repository holds none,
    /// and a detached checkout of a commit, its files and its `.git` file
    /// written where `worktree add` writes them; where the directory `-C`
    /// names is not there, git's exit and words for it
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    pub(in crate::profiles::build::moon) fn git() -> StandIn {
        StandIn::new("git", |call| {
            let Some(args) = crate::profiles::tree::stand_in::asked(call) else {
                return Ok(Ran::exited(1, "", ""));
            };
            let asked: Vec<&str> = args.iter().map(String::as_str).collect();
            let ["-C", at, ref rest @ ..] = asked[..] else {
                panic!("git {} names no repository", args.join(" "));
            };
            if !Path::new(at).exists() {
                return Ok(Ran::exited(
                    128,
                    "",
                    format!("fatal: cannot change to '{at}': No such file or directory\n"),
                ));
            }
            let repo = Repository::open(at).unwrap();
            let common = repo.commondir().to_path_buf();
            let common = common.to_str().unwrap().trim_end_matches('/');
            match rest {
                ["rev-parse", "--path-format=absolute", "--git-common-dir"] => {
                    Ok(Ran::exited(0, format!("{common}\n"), ""))
                }
                ["rev-parse", "--verify", "--quiet", spec] => {
                    Ok(match repo.revparse_single(spec) {
                        Ok(commit) => Ran::exited(0, format!("{}\n", commit.id()), ""),
                        Err(_) => Ran::exited(1, "", ""),
                    })
                }
                ["worktree", "add", "--quiet", "--detach", "--force", checkout, commit] => {
                    let tree = repo
                        .revparse_single(commit)
                        .unwrap()
                        .peel_to_tree()
                        .unwrap();
                    fs::create_dir_all(checkout).unwrap();
                    repo.checkout_tree(
                        tree.as_object(),
                        Some(
                            CheckoutBuilder::new()
                                .target_dir(Path::new(checkout))
                                .force()
                                .recreate_missing(true)
                                .update_index(false),
                        ),
                    )
                    .unwrap();
                    let name = Path::new(checkout).file_name().unwrap().to_str().unwrap();
                    fs::write(
                        Path::new(checkout).join(".git"),
                        format!("gitdir: {common}/worktrees/{name}\n"),
                    )
                    .unwrap();
                    Ok(Ran::exited(0, "", ""))
                }
                _ => panic!("git {} is no run of the moon build's", args.join(" ")),
            }
        })
    }

    fn output(name: &str) -> OutputName {
        OutputName::new(name)
    }

    /// What a stub moon's `moon exec` of one task does in the checkout it
    /// runs in: the hash and status its run report records, the files it
    /// writes, and whether moon archives them, with a log under `.moon/`,
    /// as moon archives a task that passes.
    struct Runs {
        target: &'static str,
        hash: &'static str,
        status: &'static str,
        writes: &'static [(&'static str, &'static str)],
        archived: bool,
    }

    /// A moon that runs nothing, answering in the test's own process: it
    /// prints its version; for `moon task <target> --json` the outputs
    /// `declared` gives the target, none for any other; and for `moon
    /// exec` of targets, what `runs` scripts of each, in the checkout it
    /// runs in. Every asking is kept, so a test sees what was asked.
    struct StubMoon {
        moon: StandIn,
    }

    impl StubMoon {
        fn new(declared: &[(&str, &str)]) -> StubMoon {
            StubMoon::running(declared, Vec::new())
        }

        fn running(declared: &[(&str, &str)], runs: Vec<Runs>) -> StubMoon {
            let declared: BTreeMap<String, String> = declared
                .iter()
                .map(|(target, json)| ((*target).to_string(), (*json).to_string()))
                .collect();
            let moon = StandIn::new("moon", move |call| {
                let args = call.args_text();
                let asked: Vec<&str> = args.iter().map(String::as_str).collect();
                Ok(match &asked[..] {
                    ["--version"] => Ran::exited(0, "moon 2.6.1\n", ""),
                    ["task", target, ..] => {
                        let json = declared
                            .get(*target)
                            .map_or(r#"{"outputFiles":null,"outputGlobs":null}"#, String::as_str);
                        Ran::exited(0, format!("{json}\n"), "")
                    }
                    ["exec", targets @ ..] => {
                        let dir = call.dir.as_deref().expect("moon exec runs in a checkout");
                        let ran: Vec<&Runs> = runs
                            .iter()
                            .filter(|run| targets.contains(&run.target))
                            .collect();
                        for run in &ran {
                            for (path, text) in run.writes {
                                let at = dir.join(path);
                                fs::create_dir_all(at.parent().unwrap()).unwrap();
                                fs::write(at, text).unwrap();
                            }
                            if run.archived {
                                let mut entries: Vec<(&str, &[u8])> = run
                                    .writes
                                    .iter()
                                    .map(|(path, text)| (*path, text.as_bytes()))
                                    .collect();
                                entries.push((".moon/cache/states/stdout.log", b"a log"));
                                archived(dir, run.hash, &entries);
                            }
                        }
                        let report: Vec<(&str, &str, &str)> = ran
                            .iter()
                            .map(|run| (run.target, run.hash, run.status))
                            .collect();
                        fs::create_dir_all(dir.join(RUN_REPORT).parent().unwrap()).unwrap();
                        fs::write(dir.join(RUN_REPORT), self::ran(&report)).unwrap();
                        Ran::exited(0, "", "")
                    }
                    _ => Ran::exited(1, "", ""),
                })
            });
            StubMoon { moon }
        }

        fn program(&self) -> PathBuf {
            self.moon.program().to_path_buf()
        }

        /// Every asking, its arguments joined by spaces.
        fn asked(&self) -> Vec<String> {
            self.moon
                .calls()
                .iter()
                .map(|call| call.args_text().join(" "))
                .collect()
        }
    }

    /// moon's run report of `tasks`, each a target, its hash and its
    /// status, in moon's form.
    fn ran(tasks: &[(&str, &str, &str)]) -> String {
        let actions: Vec<serde_json::Value> = tasks
            .iter()
            .map(|(target, hash, status)| {
                serde_json::json!({
                    "label": format!("RunTask({target})"),
                    "node": {"action": "run-task", "params": {"target": target}},
                    "operations": [{"meta": {"type": "hash-generation", "hash": hash}}],
                    "status": status,
                })
            })
            .collect();
        serde_json::json!({ "actions": actions }).to_string()
    }

    /// `report` left as the run report of the checkout at `at`, and for
    /// each of `archived` a hash and the files its archive holds beside
    /// moon's log, written in moon's outputs directory there.
    fn left_by_a_run(at: &Path, report: &str, archived: &[(&str, &[&str])]) {
        fs::create_dir_all(at.join(RUN_REPORT).parent().unwrap()).unwrap();
        fs::write(at.join(RUN_REPORT), report).unwrap();
        for (hash, files) in archived {
            let mut entries: Vec<(&str, &[u8])> =
                files.iter().map(|file| (*file, file.as_bytes())).collect();
            entries.push((".moon/cache/states/stdout.log", b"a log"));
            self::archived(at, hash, &entries);
        }
    }

    fn at(repo: &Repo) -> &str {
        repo.path().to_str().unwrap()
    }

    #[test]
    fn a_run_that_passed_one_task_and_failed_another() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[]);
        repo.write("web/dist/site.txt", "site");
        repo.write("app/out/app.txt", "app");
        left_by_a_run(repo.path(), RAN, &[(WEB_BUILD, &["web/dist/site.txt"])]);
        let moon = repo.moon().moon_program(stub.program());
        assert_eq!(
            moon.left(at(&repo)),
            Ok(vec![Left {
                build: BuildId::new(WEB_BUILD),
                tasks: vec!["web:build".into()],
                outcome: Outcome::Pass,
                files: vec![repo.path().join("web/dist/site.txt").display().to_string()],
            }])
        );
        assert!(
            !moon
                .left(at(&repo))
                .unwrap()
                .iter()
                .any(|l| l.build.as_str() == APP_TEST),
            "the failed task is named"
        );
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    #[test]
    fn tasks_of_one_hash_are_one_build_in_the_reports_order() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[]);
        repo.write("web/dist/site.txt", "site");
        repo.write("web/dist/copy.txt", "copy");
        left_by_a_run(
            repo.path(),
            &ran(&[
                ("web:build", "b2", "passed"),
                ("app:lint", "a1", "cached"),
                ("web:copy", "b2", "cached"),
            ]),
            &[
                ("a1", &[]),
                ("b2", &["web/dist/site.txt", "web/dist/copy.txt"]),
            ],
        );
        let left = repo
            .moon()
            .moon_program(stub.program())
            .left(at(&repo))
            .unwrap();
        let named: Vec<(&str, Vec<String>, usize)> = left
            .iter()
            .map(|l| (l.build.as_str(), l.tasks.clone(), l.files.len()))
            .collect();
        assert_eq!(
            named,
            [
                ("b2", vec!["web:build".into(), "web:copy".into()], 2),
                ("a1", vec!["app:lint".into()], 0),
            ]
        );
    }

    #[test]
    fn an_archive_removed_after_the_run() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[]);
        left_by_a_run(repo.path(), RAN, &[(WEB_BUILD, &["web/dist/site.txt"])]);
        fs::remove_file(
            repo.path()
                .join(report::OUTPUTS)
                .join(format!("{WEB_BUILD}.tar.gz")),
        )
        .unwrap();
        assert_eq!(
            repo.moon().moon_program(stub.program()).left(at(&repo)),
            Ok(vec![])
        );
    }

    #[test]
    fn left_with_no_moon_answers_from_the_checkout() {
        let repo = Repo::new();
        let _git = git();
        repo.write("web/dist/site.txt", "site");
        left_by_a_run(repo.path(), RAN, &[(WEB_BUILD, &["web/dist/site.txt"])]);
        let gone = StandIn::missing(repo.path().join("no-moon"));
        let moon = repo.moon().moon_program(gone.program());
        assert_eq!(
            moon.left(at(&repo)),
            Ok(vec![Left {
                build: BuildId::new(WEB_BUILD),
                tasks: vec!["web:build".into()],
                outcome: Outcome::Pass,
                files: vec![repo.path().join("web/dist/site.txt").display().to_string()],
            }])
        );
        assert!(gone.calls().is_empty(), "{:?}", gone.calls());
    }

    /// The site's output, `web/dist/site.txt`, declared by `web:build`.
    const SITE: &str =
        r#"{"outputFiles":{"web/dist/site.txt":{"optional":false}},"outputGlobs":null}"#;

    /// `web:build` passing, writing the site and a file it does not
    /// declare, and archived with `status` and `archived` as given.
    fn site_build(status: &'static str, archived: bool) -> Vec<Runs> {
        vec![Runs {
            target: "web:build",
            hash: WEB_BUILD,
            status,
            writes: &[("web/dist/site.txt", "the site")],
            archived,
        }]
    }

    #[test]
    fn the_reads_run_no_moon() {
        let repo = Repo::new();
        let _git = git();
        let landed = Revision::new(repo.commit("landed"));
        let stub = StubMoon::running(&[("web:build", SITE)], site_build("passed", true));
        let moon = repo.moon().moon_program(stub.program());
        let site = handed("site", Some("web:build"));
        assert_eq!(moon.ensure(&landed, std::slice::from_ref(&site)), Ok(()));
        let ensured = stub.asked();
        assert_eq!(ensured[0], "--version");
        assert!(
            ensured.iter().any(|a| a.starts_with("exec web:build ")),
            "{ensured:?}"
        );

        let report = moon.report(&landed, &site).unwrap();
        assert_eq!(report.build, BuildId::new(WEB_BUILD));
        let common = moon.common().unwrap();
        let checkout = moon.made(&common, landed.as_str()).unwrap();
        assert_eq!(
            moon.left(checkout.to_str().unwrap()).unwrap()[0].build,
            report.build
        );
        assert_eq!(
            moon.restore(&landed, &site, &entry(repo.path(), WEB_BUILD))
                .map(|r| r.files),
            Ok(report.files)
        );
        assert_eq!(stub.asked(), ensured, "a read ran moon");
    }

    #[test]
    fn ensure_reads_the_version_first() {
        let repo = Repo::new();
        let _git = git();
        let landed = repo.commit("landed");
        let broken = StandIn::new("moon", |call| {
            Ok(if call.args_text() == ["--version"] {
                Ran::exited(1, "", "moon: the toolchain is broken\n")
            } else {
                Ran::exited(0, "", "")
            })
        });
        let moon = repo.moon().moon_program(broken.program());
        match moon.ensure(
            &Revision::new(landed.clone()),
            &[handed("site", Some("web:build"))],
        ) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.said.as_deref(), Some("moon: the toolchain is broken"));
            }
            other => panic!("answered {other:?}"),
        }
        let asked: Vec<Vec<String>> = broken.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(asked, [vec!["--version".to_string()]]);
        let common = moon.common().unwrap();
        assert_eq!(moon.made(&common, &landed), None, "the checkout was made");
    }

    #[test]
    fn a_failed_tasks_report_names_no_files() {
        let repo = Repo::new();
        let _git = git();
        let landed = Revision::new(repo.commit("landed"));
        let stub = StubMoon::running(&[("web:build", SITE)], site_build("failed", false));
        let moon = repo.moon().moon_program(stub.program());
        let site = handed("site", Some("web:build"));
        moon.ensure(&landed, std::slice::from_ref(&site)).unwrap();
        assert_eq!(
            moon.report(&landed, &site),
            Ok(Report {
                build: BuildId::new(WEB_BUILD),
                outcome: Outcome::Fail,
                files: vec![],
            })
        );
    }

    #[test]
    fn a_passing_tasks_report_names_its_archived_files_alone() {
        let repo = Repo::new();
        let _git = git();
        let landed = Revision::new(repo.commit("landed"));
        let stub = StubMoon::running(&[("web:build", SITE)], site_build("passed", true));
        let moon = repo.moon().moon_program(stub.program());
        let site = handed("site", Some("web:build"));
        moon.ensure(&landed, std::slice::from_ref(&site)).unwrap();
        let common = moon.common().unwrap();
        let checkout = moon.made(&common, landed.as_str()).unwrap();
        fs::write(checkout.join("web/dist/notes.txt"), "not declared").unwrap();
        assert_eq!(
            moon.report(&landed, &site),
            Ok(Report {
                build: BuildId::new(WEB_BUILD),
                outcome: Outcome::Pass,
                files: vec![checkout.join("web/dist/site.txt").display().to_string()],
            })
        );
    }

    #[test]
    fn a_passing_task_with_no_archive_is_absent() {
        let repo = Repo::new();
        let _git = git();
        let landed = repo.commit("landed");
        let stub = StubMoon::running(&[("web:build", SITE)], site_build("passed", false));
        let moon = repo.moon().moon_program(stub.program());
        let site = handed("site", Some("web:build"));
        moon.ensure(&Revision::new(landed.clone()), std::slice::from_ref(&site))
            .unwrap();
        assert_eq!(
            moon.report(&Revision::new(landed.clone()), &site),
            Err(SeamError::absent(
                &source(),
                format!("output site at {landed}")
            ))
        );
    }

    #[test]
    fn a_missing_repository_is_unreadable_for_ensure_report_and_left() {
        let root = TempDir::new().unwrap();
        let gone = root.path().join("gone");
        let _git = git();
        let stub = StubMoon::new(&[]);
        let moon = Moon::new(&gone).moon_program(stub.program());
        let revision = Revision::new("0000000000000000000000000000000000000001");
        let site = handed("site", Some("web:build"));
        let words = format!(
            "fatal: cannot change to '{}': No such file or directory",
            gone.display()
        );
        for answer in [
            moon.ensure(&revision, std::slice::from_ref(&site)),
            moon.report(&revision, &site).map(|_| ()),
            moon.left(gone.to_str().unwrap()).map(|_| ()),
            moon.restore(&revision, &site, &entry(&gone, WEB_BUILD))
                .map(|_| ()),
        ] {
            match answer {
                Err(SeamError::Unreadable(u)) => {
                    assert_eq!(u.said.as_deref(), Some(words.as_str()));
                }
                other => panic!("answered {other:?}"),
            }
        }
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    // Requirement: Restore takes an output from its rendered archive

    /// A repository whose landed commit holds `web/dist/site.txt` as
    /// `older`, and the commit.
    fn landed_with_an_older_site(older: &str) -> (Repo, Revision) {
        let repo = Repo::new();
        repo.write("web/dist/site.txt", older);
        let landed = Revision::new(repo.commit("landed"));
        (repo, landed)
    }

    #[test]
    fn restore_writes_the_archives_files_into_the_revisions_checkout_and_runs_no_moon() {
        let _git = git();
        let (repo, landed) = landed_with_an_older_site("an older site");
        archived(
            repo.path(),
            WEB_BUILD,
            &[
                ("web/dist/site.txt", b"the site"),
                (".moon/cache/states/web/build/stdout.log", b"a log"),
            ],
        );
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        let checkout = moon
            .common()
            .unwrap()
            .join("timber/builds")
            .join(landed.as_str());
        assert_eq!(
            moon.restore(
                &landed,
                &handed("site", Some("web:build")),
                &entry(repo.path(), WEB_BUILD)
            ),
            Ok(Report {
                build: BuildId::new(WEB_BUILD),
                outcome: Outcome::Pass,
                files: vec![checkout.join("web/dist/site.txt").display().to_string()],
            })
        );
        assert_eq!(
            fs::read_to_string(checkout.join("web/dist/site.txt")).unwrap(),
            "the site"
        );
        assert!(!checkout.join(".moon/cache/states").exists());
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    #[test]
    fn restore_of_a_hash_with_no_archive_is_absent_and_writes_nothing() {
        let _git = git();
        let repo = Repo::new();
        repo.write("web/index.html", "landed");
        let landed = Revision::new(repo.commit("landed"));
        archived(repo.path(), "b7e1", &[("web/dist/site.txt", b"the site")]);
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        assert_eq!(
            moon.restore(
                &landed,
                &handed("site", Some("web:build")),
                &entry(repo.path(), WEB_BUILD)
            ),
            Err(SeamError::absent(
                &source(),
                format!("output site at {landed}")
            ))
        );
        let checkout = moon.made(&moon.common().unwrap(), landed.as_str()).unwrap();
        assert!(!checkout.join("web/dist").exists());
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    #[test]
    fn restore_of_an_archive_of_logs_alone_is_absent() {
        let _git = git();
        let repo = Repo::new();
        repo.write("web/index.html", "landed");
        let landed = Revision::new(repo.commit("landed"));
        archived(
            repo.path(),
            WEB_BUILD,
            &[(".moon/cache/states/web/lint/stdout.log", b"a log")],
        );
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        assert_eq!(
            moon.restore(
                &landed,
                &handed("site", Some("web:lint")),
                &entry(repo.path(), WEB_BUILD)
            ),
            Err(SeamError::absent(
                &source(),
                format!("output site at {landed}")
            ))
        );
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    // Requirement: A hash with no archive is read from moon's store by digest

    /// `web:build` passed at the landed commit with no archive, and the
    /// checkout the ensure ran in.
    fn built_with_no_archive(repo: &Repo, moon: &Moon, landed: &Revision) -> PathBuf {
        moon.ensure(landed, &[handed("site", Some("web:build"))])
            .unwrap();
        let checkout = moon.made(&moon.common().unwrap(), landed.as_str()).unwrap();
        assert!(!repo
            .path()
            .join(report::OUTPUTS)
            .join(format!("{WEB_BUILD}.tar.gz"))
            .exists());
        checkout
    }

    #[test]
    fn a_passing_task_with_no_archive_is_reported_from_each_store() {
        for place in ["the checkout", "the repository", "moon's home"] {
            let repo = Repo::new();
            let _git = git();
            let landed = Revision::new(repo.commit("landed"));
            let stub = StubMoon::running(&[("web:build", SITE)], site_build("passed", false));
            let moon = repo.moon().moon_program(stub.program());
            let checkout = built_with_no_archive(&repo, &moon, &landed);
            let store = match place {
                "the checkout" => checkout.join(".moon/cache"),
                "the repository" => repo.path().join(".moon/cache"),
                _ => repo.home().join("cache/shared"),
            };
            stored(
                &store,
                WEB_BUILD,
                &[
                    ("web/dist/site.txt", "the site"),
                    ("web/dist/gone.txt", "not in the checkout"),
                ],
            );
            let asked = stub.asked();
            let site = handed("site", Some("web:build"));
            let at = |name: &str| checkout.join(name).display().to_string();
            let report = moon.report(&landed, &site).unwrap();
            assert_eq!(
                (report.build.as_str(), report.outcome, report.files),
                (WEB_BUILD, Outcome::Pass, vec![at("web/dist/site.txt")]),
                "{place}"
            );
            assert_eq!(stub.asked(), asked, "a read ran moon");
        }
    }

    // Requirement: A task is made again where its archive is gone

    /// moon's record of the run before stays where the outputs directory or the
    /// store by digest holds what that run made, and goes where neither does or
    /// no whole run report says what was made.
    #[test]
    fn moons_record_of_a_run_goes_with_what_the_run_made() {
        for (left, stays) in [
            ("an archive", true),
            ("a manifest", true),
            ("neither", false),
            ("no run report", false),
            ("half a run report", false),
        ] {
            let repo = Repo::new();
            let _git = git();
            let landed = Revision::new(repo.commit("landed"));
            let archived = !["a manifest", "neither"].contains(&left);
            let stub = StubMoon::running(&[("web:build", SITE)], site_build("passed", archived));
            let moon = repo.moon().moon_program(stub.program());
            let site = handed("site", Some("web:build"));
            moon.ensure(&landed, std::slice::from_ref(&site)).unwrap();
            let checkout = moon.made(&moon.common().unwrap(), landed.as_str()).unwrap();
            let state = checkout.join(STATES).join("web/build/lastRun.json");
            fs::create_dir_all(state.parent().unwrap()).unwrap();
            fs::write(&state, "{}").unwrap();
            match left {
                "a manifest" => {
                    let files = [("web/dist/site.txt", "the site")];
                    stored(&checkout.join(".moon/cache"), WEB_BUILD, &files);
                }
                "no run report" => fs::remove_file(checkout.join(RUN_REPORT)).unwrap(),
                "half a run report" => fs::write(checkout.join(RUN_REPORT), "{").unwrap(),
                _ => {}
            }

            moon.ensure(&landed, std::slice::from_ref(&site)).unwrap();
            assert_eq!(state.exists(), stays, "{left}");
        }
    }

    #[test]
    fn an_archive_is_taken_before_a_manifest() {
        let repo = Repo::new();
        let _git = git();
        let landed = Revision::new(repo.commit("landed"));
        let stub = StubMoon::running(&[("web:build", SITE)], site_build("passed", true));
        let moon = repo.moon().moon_program(stub.program());
        let site = handed("site", Some("web:build"));
        moon.ensure(&landed, std::slice::from_ref(&site)).unwrap();
        let checkout = moon.made(&moon.common().unwrap(), landed.as_str()).unwrap();
        fs::write(checkout.join("web/dist/other.txt"), "other").unwrap();
        stored(
            &checkout.join(".moon/cache"),
            WEB_BUILD,
            &[("web/dist/other.txt", "other")],
        );
        assert_eq!(
            moon.report(&landed, &site).unwrap().files,
            [checkout.join("web/dist/site.txt").display().to_string()]
        );
    }

    #[test]
    fn restore_takes_nothing_of_moons_own_store() {
        let _git = git();
        let (repo, landed) = landed_with_an_older_site("an older site");
        let site = handed("site", Some("web:build"));
        stored(
            &repo.path().join(".moon/cache"),
            WEB_BUILD,
            &[("web/dist/site.txt", "the store's")],
        );
        let moon = repo.moon();
        assert_eq!(
            moon.restore(&landed, &site, &entry(repo.path(), WEB_BUILD)),
            Err(SeamError::absent(
                &source(),
                format!("output site at {landed}")
            ))
        );
        let checkout = moon.made(&moon.common().unwrap(), landed.as_str()).unwrap();
        assert_eq!(
            fs::read_to_string(checkout.join("web/dist/site.txt")).unwrap(),
            "an older site"
        );
    }

    // Requirement: Left names a task that moon keeps by digest alone

    #[test]
    fn left_names_a_passed_build_that_moon_keeps_by_digest_alone() {
        for shared in [false, true] {
            let repo = Repo::new();
            let _git = git();
            repo.write("web/dist/site.txt", "the site");
            left_by_a_run(repo.path(), RAN, &[]);
            let store = if shared {
                repo.home().join("cache/shared")
            } else {
                repo.path().join(".moon/cache")
            };
            for hash in [WEB_BUILD, APP_TEST] {
                stored(&store, hash, &[("web/dist/site.txt", "the site")]);
            }
            // The push that packs the build answers for its bytes.
            fs::remove_dir_all(store.join("blobs")).unwrap();
            assert_eq!(
                repo.moon().left(at(&repo)),
                Ok(vec![Left {
                    build: BuildId::new(WEB_BUILD),
                    tasks: vec!["web:build".into()],
                    outcome: Outcome::Pass,
                    files: vec![repo.path().join("web/dist/site.txt").display().to_string()],
                }]),
                "shared: {shared}"
            );
        }
    }

    // Requirement: Restore writes nothing outside the checkout

    #[test]
    fn restore_of_a_build_identity_with_a_path_is_refused() {
        let _git = git();
        let (repo, landed) = landed_with_an_older_site("an older site");
        let at = archived(
            repo.path(),
            WEB_BUILD,
            &[("web/dist/site.txt", b"the site")],
        );
        fs::copy(&at, repo.path().join(".moon/cache/escape.tar.gz")).unwrap();
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        match moon.restore(
            &landed,
            &handed("site", Some("web:build")),
            &entry(repo.path(), "../escape"),
        ) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.said.as_deref(),
                Some("the build identity ../escape is not a task hash")
            ),
            other => panic!("answered {other:?}"),
        }
        assert_eq!(moon.made(&moon.common().unwrap(), landed.as_str()), None);
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    #[test]
    fn restore_of_an_entry_leaving_the_checkout_is_refused() {
        let _git = git();
        let (repo, landed) = landed_with_an_older_site("an older site");
        archived(
            repo.path(),
            WEB_BUILD,
            &[
                ("web/dist/site.txt", b"the site"),
                ("../outside.txt", b"outside"),
            ],
        );
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        match moon.restore(
            &landed,
            &handed("site", Some("web:build")),
            &entry(repo.path(), WEB_BUILD),
        ) {
            Err(SeamError::Refused(r)) => assert!(
                r.said
                    .as_deref()
                    .is_some_and(|s| s.contains("the entry ../outside.txt,")),
                "{r:?}"
            ),
            other => panic!("answered {other:?}"),
        }
        let checkout = moon.made(&moon.common().unwrap(), landed.as_str()).unwrap();
        assert!(!checkout.parent().unwrap().join("outside.txt").exists());
        assert_eq!(
            fs::read_to_string(checkout.join("web/dist/site.txt")).unwrap(),
            "an older site"
        );
        assert_eq!(stub.asked(), Vec::<String>::new());
    }

    // Requirement: The repository names the task that makes each output

    /// The policy file's path, the policy profile's, where a test writes
    /// one this profile must not read.
    use crate::profiles::policy::file::POLICY_FILE as THE_POLICY_FILE;

    /// `output` handed with `task`.
    fn handed(output: &str, task: Option<&str>) -> OutputTask {
        OutputTask {
            output: OutputName::new(output),
            task: task.map(BuildTask::new),
        }
    }

    #[test]
    fn ensure_runs_the_task_it_is_handed_not_the_files() {
        let repo = Repo::new();
        let _git = git();
        repo.write(
            THE_POLICY_FILE,
            "outputs = [\"site\"]\n\n[build.outputs.site]\ntask = \"web:lint\"\n",
        );
        let landed = repo.commit("the site's task named web:lint");
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        let _ = moon.ensure(&Revision::new(landed), &[handed("site", Some("web:build"))]);
        let asked = stub.asked();
        assert!(
            asked.iter().any(|a| a.starts_with("exec web:build ")),
            "moon ran no web:build: {asked:?}"
        );
        assert!(
            !asked.iter().any(|a| a.contains("web:lint")),
            "moon ran the file's task: {asked:?}"
        );
    }

    #[test]
    fn moon_is_told_its_home_and_where_its_plugins_come_from_and_no_other_setting() {
        let repo = Repo::new();
        let _git = git();
        let landed = repo.commit("one commit");
        let stub = StubMoon::new(&[]);
        let home = repo.home();
        let kept = [
            ("MOON_BUILTIN_REGISTRY_NAMESPACE", "a-maker"),
            ("MOON_HOME", home.to_str().unwrap()),
        ];
        let hosts = [
            kept[0],
            kept[1],
            ("MOON_CACHE", "off"),
            ("MOON_EXPERIMENTS_CAS_OUTPUTS_CACHE", "false"),
        ];
        under_env(&hosts, || {
            let moon = Moon::new(repo.path()).moon_program(stub.program());
            assert_eq!(super::home(moon.home.clone()), Some(home.clone()));
            let _ = moon.ensure(&Revision::new(landed), &[handed("site", Some("web:build"))]);
        });
        let asked = stub.asked();
        assert!(
            asked.iter().any(|a| a.starts_with("exec web:build ")),
            "moon ran no web:build: {asked:?}"
        );
        for call in stub.moon.calls() {
            let mut named: Vec<_> = call
                .env
                .iter()
                .filter(|(name, _)| name.to_string_lossy().starts_with("MOON_"))
                .map(|(name, value)| (name.to_str().unwrap(), value.to_str().unwrap()))
                .collect();
            named.sort_unstable();
            assert_eq!(named, kept, "{:?}", call.args_text());
        }
    }

    #[test]
    fn an_output_handed_no_task_is_unmade_and_runs_nothing() {
        let repo = Repo::new();
        let _git = git();
        let landed = repo.commit("one commit");
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        assert_eq!(
            moon.ensure(&Revision::new(landed.clone()), &[handed("site", None)]),
            Err(SeamError::refused(
                &source(),
                Why::Unmade {
                    outputs: vec![output("site")]
                },
                None
            ))
        );
        assert!(
            !stub.asked().iter().any(|a| a.starts_with("exec")),
            "{:?}",
            stub.asked()
        );
        assert_eq!(
            moon.report(&Revision::new(landed.clone()), &handed("site", None)),
            Err(SeamError::absent(
                &source(),
                format!("output site at {landed}")
            ))
        );
    }

    #[test]
    fn a_revision_the_repository_does_not_hold_is_absent() {
        let repo = Repo::new();
        let _git = git();
        repo.commit("one commit");
        let missing = Revision::new("0000000000000000000000000000000000000001");
        assert_eq!(
            repo.moon().commit(&missing),
            Err(SeamError::absent(&source(), format!("revision {missing}")))
        );
    }
}
