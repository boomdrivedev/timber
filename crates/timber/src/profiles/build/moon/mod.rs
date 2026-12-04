//! The build seam bound to moon: each output is handed with the moon task
//! that makes it, which the core takes from the policy's declarations at
//! the revision, and this profile reads no policy
//! (`the-policy-seam-answers-the-repositorys-declarations`); ensure is one
//! moon run of those tasks in a checkout of exactly that revision, sharing
//! the outputs directory of the repository the build is bound over, as
//! every checkout on a host shares it, so an archive any of them holds is
//! replayed; and report reads moon's own record of the run, the task's
//! hash its build identity. Left reads a checkout's own run report and the
//! archives moon's outputs directory holds, and runs no task
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
//!
//! Every operation begins by reading the repository's common git
//! directory and then moon's version, so a repository or a moon that
//! cannot be reached answers every operation unreadable with the tool's
//! or the operating system's words, before any answer of absent or refused
//! (absent-refused-and-unreadable-are-three-answers).

mod checkout;
mod report;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use timber_seams::{
    Build, BuildId, BuildTask, Left, OutputName, OutputTask, Report, Revision, Seam, SeamError,
    SeamResult, Source, Why,
};

use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};
use report::{Declared, RunReport, OUTPUTS, RUN_REPORT};

/// The build seam bound to moon over the repository at a path.
#[derive(Clone, Debug)]
pub struct Moon {
    repository: PathBuf,
    git: Tool,
    moon: Tool,
}

fn source() -> Source {
    Source::new(Seam::Build, "moon")
}

impl Moon {
    /// moon over the repository at `repository`, running `moon` and
    /// `git` as found on `PATH`.
    pub fn new(repository: impl Into<PathBuf>) -> Moon {
        Moon {
            repository: repository.into(),
            git: Tool::new("git", source()),
            moon: Tool::new("moon", source()),
        }
    }

    /// moon run as `program`.
    pub fn moon_program(mut self, program: impl Into<PathBuf>) -> Moon {
        self.moon = Tool::new(program, source());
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

    /// The opening read of every operation: the repository's common git
    /// directory, then moon's version in the repository, so neither
    /// absent nor refused is answered by a build that cannot run moon.
    fn open(&self) -> SeamResult<PathBuf> {
        let common = self.common()?;
        let args = ["--version"];
        let ran = self.moon(&self.repository, &args)?;
        if ran.code != Some(0) {
            return Err(self.moon.failed(&args, &ran));
        }
        Ok(common)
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
    /// git elsewhere, whatever it exits with.
    fn moon<S: AsRef<OsStr>>(&self, checkout: &Path, args: &[S]) -> SeamResult<Ran> {
        let mut env_drop = vec!["MOON_*"];
        env_drop.extend(GIT_REPOSITORY_ENV);
        self.moon.ran(Some(checkout), args, &env_drop, &[])
    }

    /// Where `target` says its outputs are, from `moon task <target>
    /// --json` in `checkout`.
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
    /// not there.
    fn ensure(&self, revision: &Revision, outputs: &[OutputTask]) -> SeamResult<()> {
        let common = self.open()?;
        let commit = self.commit(revision)?;
        let checkout = self.checkout(&common, &commit)?;
        let left = checkout.join(RUN_REPORT);
        match fs::remove_file(&left) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(self.unreadable_file(&left, e.to_string()))
            }
            _ => {}
        }
        let targets: BTreeSet<&str> = outputs
            .iter()
            .filter_map(|output| output.task.as_ref().map(BuildTask::as_str))
            .collect();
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
    /// identity, its status as the outcome, and the files its declared
    /// outputs name in the checkout, from what moon recorded of the last
    /// ensure at the revision; absent naming the output where it is
    /// handed no task or moon recorded nothing of its task.
    fn report(&self, revision: &Revision, output: &OutputTask) -> SeamResult<Report> {
        let common = self.open()?;
        let commit = self.commit(revision)?;
        let name = &output.output;
        let absent = || SeamError::absent(self.source(), format!("output {name} at {commit}"));
        let Some(target) = output.task.as_ref().map(BuildTask::as_str) else {
            return Err(absent());
        };
        let Some(checkout) = self.made(&common, &commit) else {
            return Err(absent());
        };
        let declared = self.declared(&checkout, target)?;
        let Some(report) = self.run_report(&checkout)? else {
            return Err(absent());
        };
        let Some(action) = report.task(target) else {
            return Err(absent());
        };
        let (Some(hash), Some(outcome)) = (&action.hash, action.outcome()) else {
            return Err(absent());
        };
        Ok(Report {
            build: BuildId::new(hash.clone()),
            outcome,
            files: declared
                .files_in(&checkout)
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
        })
    }

    /// Each task the run report in the checkout at `at` records with a
    /// hash and an outcome, whose archive moon's outputs directory there
    /// holds, grouped by hash in the report's order: the hash as the build
    /// identity, the tasks with it, its outcome, and the files they
    /// declare that are there
    /// (a-host-pushes-only-the-cache-entries-of-its-own-tasks). moon
    /// archives a task that passes, with declared outputs or none, and
    /// never one that fails, so a failed task is never named. A checkout
    /// with no run report ran nothing and answers an empty list. No task
    /// is run.
    fn left(&self, at: &str) -> SeamResult<Vec<Left>> {
        self.open()?;
        let checkout = Path::new(at);
        let Some(report) = self.run_report(checkout)? else {
            return Ok(Vec::new());
        };
        let outputs = checkout.join(OUTPUTS);
        let mut left: Vec<Left> = Vec::new();
        for (target, action) in report.tasks() {
            let (Some(hash), Some(outcome)) = (&action.hash, action.outcome()) else {
                continue;
            };
            let archive = outputs.join(format!("{hash}.tar.gz"));
            match fs::metadata(&archive) {
                Ok(meta) if meta.is_file() => {}
                Ok(_) => continue,
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(self.unreadable_file(&archive, e.to_string())),
            }
            let files: Vec<String> = self
                .declared(checkout, target)?
                .files_in(checkout)
                .iter()
                .map(|path| path.display().to_string())
                .collect();
            match left.iter_mut().find(|l| l.build.as_str() == hash) {
                Some(same) => {
                    same.tasks.push(target.to_string());
                    for file in files {
                        if !same.files.contains(&file) {
                            same.files.push(file);
                        }
                    }
                }
                None => left.push(Left {
                    build: BuildId::new(hash.clone()),
                    tasks: vec![target.to_string()],
                    outcome,
                    files,
                }),
            }
        }
        Ok(left)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::Path;

    use git2::build::CheckoutBuilder;
    use git2::{IndexAddOption, Repository, RepositoryInitOptions, Signature, Time};
    use tempfile::TempDir;
    use timber_seams::Outcome;

    use super::report::tests::{APP_TEST, RAN, WEB_BUILD};
    use super::*;
    use crate::profiles::run::stand_in::StandIn;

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

        pub fn moon(&self) -> Moon {
            Moon::new(self.path())
        }
    }

    /// A stand-in for git answering the moon build's own runs of it,
    /// each in the repository `-C` names, read and written in the test's
    /// own process with libgit2: the common git directory, a revision
    /// resolved to its commit or exit 1 where the repository holds none,
    /// and a detached checkout of a commit, its files and its `.git` file
    /// written where `worktree add` writes them
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    pub(in crate::profiles::build::moon) fn git() -> StandIn {
        StandIn::new("git", |call| {
            let args = call.args_text();
            let asked: Vec<&str> = args.iter().map(String::as_str).collect();
            let ["-C", at, ref rest @ ..] = asked[..] else {
                panic!("git {} names no repository", args.join(" "));
            };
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

    /// A moon that runs nothing, answering in the test's own process: it
    /// prints its version, and for `moon task <target> --json` the
    /// outputs `declared` gives the target, none for any other; every
    /// asking is kept, so a test sees no task run.
    struct StubMoon {
        moon: StandIn,
    }

    impl StubMoon {
        fn new(declared: &[(&str, &str)]) -> StubMoon {
            StubMoon::answering(declared, None)
        }

        /// The stub of [`StubMoon::new`] whose `moon exec` writes `report`
        /// as the run report of the checkout it runs in.
        fn running(declared: &[(&str, &str)], report: &str) -> StubMoon {
            StubMoon::answering(declared, Some(report))
        }

        fn answering(declared: &[(&str, &str)], report: Option<&str>) -> StubMoon {
            let declared: BTreeMap<String, String> = declared
                .iter()
                .map(|(target, json)| ((*target).to_string(), (*json).to_string()))
                .collect();
            let report = report.map(str::to_string);
            let moon = StandIn::new("moon", move |call| {
                let args = call.args_text();
                let asked: Vec<&str> = args.iter().map(String::as_str).collect();
                Ok(match (&asked[..], &report) {
                    (["--version"], _) => Ran::exited(0, "moon 2.6.1\n", ""),
                    (["task", target, ..], _) => {
                        let json = declared
                            .get(*target)
                            .map_or(r#"{"outputFiles":null,"outputGlobs":null}"#, String::as_str);
                        Ran::exited(0, format!("{json}\n"), "")
                    }
                    (["exec", ..], Some(report)) => {
                        let at = call
                            .dir
                            .as_ref()
                            .expect("moon runs in a checkout")
                            .join(RUN_REPORT);
                        fs::create_dir_all(at.parent().unwrap()).unwrap();
                        fs::write(at, report).unwrap();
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

    /// `report` left as the run report of the checkout at `at`, and an
    /// archive in its outputs directory for each of `archived`.
    fn left_by_a_run(at: &Path, report: &str, archived: &[&str]) {
        fs::create_dir_all(at.join(OUTPUTS)).unwrap();
        fs::write(at.join(RUN_REPORT), report).unwrap();
        for hash in archived {
            fs::write(at.join(OUTPUTS).join(format!("{hash}.tar.gz")), hash).unwrap();
        }
    }

    fn at(repo: &Repo) -> &str {
        repo.path().to_str().unwrap()
    }

    #[test]
    fn a_run_that_passed_one_task_and_failed_another() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[(
            "web:build",
            r#"{"outputFiles":{"web/dist/site.txt":{"optional":false}},"outputGlobs":null}"#,
        )]);
        repo.write("web/dist/site.txt", "site");
        repo.write("app/out/app.txt", "app");
        left_by_a_run(repo.path(), RAN, &[WEB_BUILD]);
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
        assert!(
            stub.asked()
                .iter()
                .all(|a| a == "--version" || a == "task web:build --json"),
            "{:?}",
            stub.asked()
        );
    }

    #[test]
    fn a_task_with_no_declared_outputs() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[]);
        left_by_a_run(repo.path(), &ran(&[("app:lint", "a1", "passed")]), &["a1"]);
        assert_eq!(
            repo.moon().moon_program(stub.program()).left(at(&repo)),
            Ok(vec![Left {
                build: BuildId::new("a1"),
                tasks: vec!["app:lint".into()],
                outcome: Outcome::Pass,
                files: vec![],
            }])
        );
    }

    #[test]
    fn tasks_of_one_hash_are_one_build_in_the_reports_order() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[
            (
                "web:build",
                r#"{"outputFiles":{"web/dist/site.txt":{}},"outputGlobs":null}"#,
            ),
            (
                "web:copy",
                r#"{"outputFiles":{"web/dist/site.txt":{},"web/dist/copy.txt":{}},"outputGlobs":null}"#,
            ),
        ]);
        repo.write("web/dist/site.txt", "site");
        repo.write("web/dist/copy.txt", "copy");
        left_by_a_run(
            repo.path(),
            &ran(&[
                ("web:build", "b2", "passed"),
                ("app:lint", "a1", "cached"),
                ("web:copy", "b2", "cached"),
            ]),
            &["a1", "b2"],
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
    fn a_checkout_that_ran_nothing() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[]);
        assert_eq!(
            repo.moon().moon_program(stub.program()).left(at(&repo)),
            Ok(vec![])
        );
        assert_eq!(stub.asked(), ["--version"]);
    }

    #[test]
    fn an_archive_removed_after_the_run() {
        let repo = Repo::new();
        let _git = git();
        let stub = StubMoon::new(&[]);
        left_by_a_run(repo.path(), RAN, &[WEB_BUILD]);
        fs::remove_file(
            repo.path()
                .join(OUTPUTS)
                .join(format!("{WEB_BUILD}.tar.gz")),
        )
        .unwrap();
        assert_eq!(
            repo.moon().moon_program(stub.program()).left(at(&repo)),
            Ok(vec![])
        );
    }

    #[test]
    fn a_moon_that_cannot_run_is_unreadable_before_the_report_is_read() {
        let repo = Repo::new();
        let _git = git();
        left_by_a_run(repo.path(), "not a run report", &[]);
        let gone = StandIn::missing(repo.path().join("no-moon"));
        let moon = repo.moon().moon_program(gone.program());
        match moon.left(at(&repo)) {
            Err(SeamError::Unreadable(u)) => assert!(!u.what.contains(RUN_REPORT), "{u:?}"),
            other => panic!("answered {other:?}"),
        }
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
    fn the_moon_build_names_no_policy_file() {
        fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    sources(&path, found);
                } else {
                    found.push(path);
                }
            }
        }
        let mut files = Vec::new();
        sources(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/profiles/build/moon"),
            &mut files,
        );
        assert!(!files.is_empty());
        let naming: Vec<String> = files
            .iter()
            .filter(|f| fs::read_to_string(f).unwrap().contains(THE_POLICY_FILE))
            .map(|f| f.display().to_string())
            .collect();
        assert_eq!(
            naming,
            Vec::<String>::new(),
            "a source of the moon build names the policy file"
        );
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
    fn a_checkouts_edit_is_not_read() {
        let repo = Repo::new();
        let _git = git();
        let landed = repo.commit("the landed revision");
        repo.write(
            THE_POLICY_FILE,
            "[build.outputs.site]\ntask = \"web:other\"\n",
        );
        let stub = StubMoon::new(&[]);
        let moon = repo.moon().moon_program(stub.program());
        let _ = moon.ensure(&Revision::new("HEAD"), &[handed("site", Some("web:build"))]);
        let asked = stub.asked();
        assert!(
            asked.iter().any(|a| a.starts_with("exec web:build ")),
            "moon ran no web:build: {asked:?}"
        );
        assert!(!asked.iter().any(|a| a.contains("web:other")), "{asked:?}");
        let resolved = repo.moon().commit(&Revision::new("HEAD")).unwrap();
        assert_eq!(resolved, landed);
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
    fn a_revision_with_no_policy_file_runs_the_task_it_is_handed() {
        let repo = Repo::new();
        let _git = git();
        repo.write("web/dist/site.txt", "the site");
        let landed = repo.commit("the site, and no policy file");
        let stub = StubMoon::running(
            &[(
                "web:build",
                r#"{"outputFiles":{"web/dist/site.txt":{"optional":false}},"outputGlobs":null}"#,
            )],
            &ran(&[("web:build", WEB_BUILD, "passed")]),
        );
        let moon = repo.moon().moon_program(stub.program());
        let site = handed("site", Some("web:build"));
        assert_eq!(
            moon.ensure(&Revision::new(landed.clone()), std::slice::from_ref(&site)),
            Ok(())
        );
        assert!(
            stub.asked()
                .iter()
                .any(|a| a.starts_with("exec web:build ")),
            "{:?}",
            stub.asked()
        );
        let report = moon.report(&Revision::new(landed), &site).unwrap();
        assert_eq!(report.build, BuildId::new(WEB_BUILD));
        assert_eq!(report.outcome, Outcome::Pass);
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
