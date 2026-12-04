//! Spec moon-build: the build seam bound to moon, each test on a scratch
//! repository of its own, and the suite's build group over it. Each
//! output is handed with the task that makes it, as the core hands it
//! from the policy's declarations, and no policy file names it
//! (`the-policy-seam-answers-the-repositorys-declarations`). Needs moon,
//! so it is in the tools layer.

use crate::scratch;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use scratch::{moon_hash, moon_workspace, policy_file, Repo, Scratch, Task};
use timber::profiles::build::moon::Moon;
use timber_conformance::seams::build::{self, BuildRig, Made};
use timber_conformance::{run, Rig};
use timber_seams::{
    Build, BuildTask, Left, Outcome, OutputName, OutputTask, Revision, Seam, SeamError, Why,
};

/// A scratch repository, a second clone of it, and moon over each, run
/// through a link the rig can take away, and the task each output is
/// handed with.
struct MoonRig {
    scratch: Scratch,
    second: Repo,
    link: PathBuf,
    build: Moon,
    second_host: Moon,
    tasks: RefCell<BTreeMap<OutputName, BuildTask>>,
}

impl MoonRig {
    fn new() -> MoonRig {
        let scratch = Scratch::new();
        let second = scratch.clone_as("second");
        let link = scratch.link("moon", "moon");
        let build = Moon::new(&scratch.repo.path).moon_program(&link);
        let second_host = Moon::new(&second.path).moon_program(&link);
        MoonRig {
            scratch,
            second,
            link,
            build,
            second_host,
            tasks: RefCell::new(BTreeMap::new()),
        }
    }

    /// `tasks` committed, pushed, and pulled into the second clone, each
    /// of `outputs` handed from now with the task it names; answers the
    /// revision.
    fn commit(&self, tasks: &[Task], outputs: &[(&str, &str)]) -> Revision {
        let repo = &self.scratch.repo;
        moon_workspace(repo, tasks);
        *self.tasks.borrow_mut() = outputs
            .iter()
            .map(|(output, task)| (OutputName::new(*output), BuildTask::new(*task)))
            .collect();
        let revision = repo.commit("feat: the outputs and their tasks");
        repo.push();
        self.second
            .git(&["pull", "-q", "--ff-only", "origin", "main"]);
        Revision::new(revision)
    }

    /// `name` with the task the rig hands it with, none where it names
    /// none.
    fn handed(&self, name: &str) -> OutputTask {
        let output = OutputName::new(name);
        OutputTask {
            task: self.tasks.borrow().get(&output).cloned(),
            output,
        }
    }

    /// Where the checkout of `revision` is.
    fn checkout(&self, revision: &Revision) -> PathBuf {
        self.scratch
            .repo
            .path
            .join(".git/timber/builds")
            .join(revision.as_str())
    }

    /// The run report moon left in the checkout of `revision`.
    fn run_report(&self, revision: &Revision) -> serde_json::Value {
        serde_json::from_slice(
            &fs::read(self.checkout(revision).join(".moon/cache/runReport.json")).unwrap(),
        )
        .unwrap()
    }
}

impl Rig for MoonRig {
    fn profile(&self) -> String {
        "moon".into()
    }
}

impl BuildRig for MoonRig {
    fn build(&self) -> &dyn Build {
        &self.build
    }

    fn second_host(&self) -> &dyn Build {
        &self.second_host
    }

    /// One project per output, its task `make` leaving the output as
    /// `made` says, ensured here and in the second clone, so the build
    /// has left them.
    fn revision(&self, outputs: &[(OutputName, Made)]) -> Revision {
        let tasks: Vec<Task> = outputs
            .iter()
            .map(|(output, made)| {
                let (writes, exit) = match made {
                    Made::Pass => (true, 0),
                    Made::Fail => (true, 1),
                    Made::Unmade => (false, 0),
                };
                let name = output.as_str();
                Task::new(name, "make", &format!("{name}.txt"), writes, exit)
            })
            .collect();
        let targets: Vec<(String, String)> = tasks
            .iter()
            .map(|t| (t.project.clone(), t.target()))
            .collect();
        let named: Vec<(&str, &str)> = targets
            .iter()
            .map(|(o, t)| (o.as_str(), t.as_str()))
            .collect();
        let revision = self.commit(&tasks, &named);
        let asked: Vec<OutputTask> = outputs
            .iter()
            .map(|(o, _)| self.handed(o.as_str()))
            .collect();
        let _ = self.build.ensure(&revision, &asked);
        let _ = self.second_host.ensure(&revision, &asked);
        revision
    }

    /// The link to moon removed, and the operating system's words for
    /// running it.
    fn unreachable(&self) -> String {
        fs::remove_file(&self.link).unwrap();
        std::process::Command::new(&self.link)
            .spawn()
            .unwrap_err()
            .to_string()
    }

    fn task(&self, output: &OutputName) -> Option<BuildTask> {
        self.tasks.borrow().get(output).cloned()
    }

    fn ran_in(&self, revision: &Revision) -> String {
        self.checkout(revision).display().to_string()
    }

    /// An empty directory in the scratch directory.
    fn fresh_checkout(&self) -> String {
        let at = self.scratch.path().join("fresh");
        fs::create_dir_all(&at).unwrap();
        at.display().to_string()
    }
}

#[test]
fn the_build_group_over_moon() {
    let report = run(build::GROUP, &build::scenarios(), &|| {
        Box::new(MoonRig::new())
    });
    assert_eq!(report.profile, "moon");
    assert!(report.not_applicable.is_empty(), "{report:?}");
    report.assert();
}

#[test]
fn an_output_and_its_task() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::new("web", "other", "other.txt", true, 0),
        ],
        &[("site", "web:build")],
    );
    assert_eq!(rig.build.ensure(&revision, &[rig.handed("site")]), Ok(()));
    let ran: Vec<String> = rig.run_report(&revision)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["label"].as_str())
        .filter(|l| l.starts_with("RunTask("))
        .map(str::to_string)
        .collect();
    assert_eq!(ran, ["RunTask(web:build)"]);
    let report = rig.build.report(&revision, &rig.handed("site")).unwrap();
    assert_eq!(
        report.build.as_str(),
        moon_hash(&rig.second.path, "web:build")
    );
    assert_eq!(report.outcome, Outcome::Pass);
    assert_eq!(
        report.files,
        [rig.checkout(&revision)
            .join("web/dist/site.txt")
            .display()
            .to_string()]
    );
}

#[test]
fn an_output_with_no_task() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[Task::new("web", "build", "site.txt", true, 0)],
        &[("site", "web:build")],
    );
    assert_eq!(
        rig.build
            .ensure(&revision, &[rig.handed("site"), rig.handed("server")]),
        Err(SeamError::refused(
            rig.build.source(),
            Why::Unmade {
                outputs: vec![OutputName::new("server")]
            },
            None
        ))
    );
}

#[test]
fn a_checkouts_edit_is_not_read() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::new("web", "other", "other.txt", true, 0),
        ],
        &[("site", "web:build")],
    );
    policy_file(&rig.scratch.repo, &[("site", "web:other")], "");
    assert_eq!(rig.build.ensure(&revision, &[rig.handed("site")]), Ok(()));
    let report = rig.build.report(&revision, &rig.handed("site")).unwrap();
    assert_eq!(
        report.build.as_str(),
        moon_hash(&rig.second.path, "web:build")
    );
    assert!(!rig.checkout(&revision).join("web/dist/other.txt").exists());
}

/// The checkout an ensure runs in holds its revision's tree and nothing
/// of the bound checkout's own: no edit, no untracked file, and another
/// revision's checkout apart.
#[test]
fn a_checkout_holds_the_revisions_tree_alone() {
    let rig = MoonRig::new();
    let repo = &rig.scratch.repo;
    let tasks = [Task::new("web", "build", "site.txt", true, 0)];
    repo.write("web/index.html", "first");
    let first = rig.commit(&tasks, &[("site", "web:build")]);
    repo.write("web/index.html", "edited, not committed");
    repo.write("web/untracked.html", "never committed");
    assert_eq!(rig.build.ensure(&first, &[rig.handed("site")]), Ok(()));
    let at = rig.checkout(&first);
    assert_eq!(
        fs::read_to_string(at.join("web/index.html")).unwrap(),
        "first"
    );
    assert!(!at.join("web/untracked.html").exists());
    assert_eq!(scratch::git(&at, &["rev-parse", "HEAD"]), first.as_str());

    repo.write("web/index.html", "second");
    repo.write("web/added.html", "added");
    let second = rig.commit(&tasks, &[("site", "web:build")]);
    assert_eq!(rig.build.ensure(&second, &[rig.handed("site")]), Ok(()));
    let other = rig.checkout(&second);
    assert_ne!(other, at);
    assert_eq!(
        fs::read_to_string(other.join("web/index.html")).unwrap(),
        "second"
    );
    assert!(!at.join("web/added.html").exists());
}

#[test]
fn three_outputs_in_one_asking() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::new("api", "build", "server.txt", true, 0),
            Task::new("app", "test", "checks.txt", true, 1),
        ],
        &[
            ("site", "web:build"),
            ("server", "api:build"),
            ("checks", "app:test"),
        ],
    );
    let asked = [
        rig.handed("site"),
        rig.handed("server"),
        rig.handed("checks"),
    ];
    assert_eq!(rig.build.ensure(&revision, &asked), Ok(()));
    // One run report, which ensure removes before its run, holds all
    // three: moon ran once over them.
    let mut ran: Vec<String> = rig.run_report(&revision)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|a| a["label"].as_str())
        .filter(|l| l.starts_with("RunTask("))
        .map(str::to_string)
        .collect();
    ran.sort();
    assert_eq!(
        ran,
        [
            "RunTask(api:build)",
            "RunTask(app:test)",
            "RunTask(web:build)"
        ]
    );
    let outcomes: Vec<Outcome> = asked
        .iter()
        .map(|o| rig.build.report(&revision, o).unwrap().outcome)
        .collect();
    assert_eq!(outcomes, [Outcome::Pass, Outcome::Pass, Outcome::Fail]);
}

#[test]
fn the_same_revision_ensured_again() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::new("api", "build", "server.txt", true, 0),
        ],
        &[("site", "web:build"), ("server", "api:build")],
    );
    let asked = [rig.handed("site"), rig.handed("server")];
    assert_eq!(rig.build.ensure(&revision, &asked), Ok(()));
    let first: Vec<_> = asked
        .iter()
        .map(|o| rig.build.report(&revision, o).unwrap().build)
        .collect();
    assert_eq!(rig.build.ensure(&revision, &asked), Ok(()));
    let statuses: Vec<String> = rig.run_report(&revision)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["label"].as_str().unwrap().starts_with("RunTask("))
        .map(|a| a["status"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(statuses, ["cached", "cached"]);
    let again: Vec<_> = asked
        .iter()
        .map(|o| rig.build.report(&revision, o).unwrap().build)
        .collect();
    assert_eq!(again, first);
}

#[test]
fn an_archive_placed_in_the_bound_checkout_is_replayed() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[Task::new("web", "build", "site.txt", true, 0)],
        &[("site", "web:build")],
    );
    // Another host's build of the task, its archive and the bytes it
    // wrote; the bound repository has never run it.
    let hash = moon_hash(&rig.second.path, "web:build");
    let archive = format!("{hash}.tar.gz");
    let written = fs::read(rig.second.path.join("web/dist/site.txt")).unwrap();
    let outputs = rig.scratch.repo.path.join(".moon/cache/outputs");
    fs::create_dir_all(&outputs).unwrap();
    fs::copy(
        rig.second.path.join(".moon/cache/outputs").join(&archive),
        outputs.join(&archive),
    )
    .unwrap();

    assert_eq!(rig.build.ensure(&revision, &[rig.handed("site")]), Ok(()));
    let statuses: Vec<String> = rig.run_report(&revision)["actions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["label"] == "RunTask(web:build)")
        .map(|a| a["status"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(statuses, ["cached"], "moon ran the task's command");
    let site = rig.build.report(&revision, &rig.handed("site")).unwrap();
    assert_eq!(site.build.as_str(), hash);
    assert_eq!(
        fs::read(rig.checkout(&revision).join("web/dist/site.txt")).unwrap(),
        written
    );
}

#[test]
fn a_failed_tasks_report() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[Task::new("app", "test", "checks.txt", true, 1)],
        &[("checks", "app:test")],
    );
    assert_eq!(rig.build.ensure(&revision, &[rig.handed("checks")]), Ok(()));
    let report = rig.build.report(&revision, &rig.handed("checks")).unwrap();
    assert_eq!(
        report.build.as_str(),
        moon_hash(&rig.second.path, "app:test")
    );
    assert_eq!(report.outcome, Outcome::Fail);
    assert_eq!(
        report.files,
        [rig.checkout(&revision)
            .join("app/dist/checks.txt")
            .display()
            .to_string()]
    );
}

#[test]
fn nothing_ensured() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[Task::new("web", "build", "site.txt", true, 0)],
        &[("site", "web:build")],
    );
    match rig.build.report(&revision, &rig.handed("site")) {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, Seam::Build);
            assert!(a.what.contains("site"), "{a:?}");
        }
        other => panic!("report of an output never ensured answered {other:?}"),
    }
}

#[test]
fn two_checkouts() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::new("app", "test", "checks.txt", true, 1),
        ],
        &[("site", "web:build"), ("checks", "app:test")],
    );
    let asked = [rig.handed("site"), rig.handed("checks")];
    assert_eq!(rig.build.ensure(&revision, &asked), Ok(()));
    assert_eq!(rig.second_host.ensure(&revision, &asked), Ok(()));
    for o in &asked {
        let here = rig.build.report(&revision, o).unwrap();
        let there = rig.second_host.report(&revision, o).unwrap();
        assert_eq!(here.build, there.build, "{} came from two builds", o.output);
        assert_ne!(
            here.files, there.files,
            "{} was built in one checkout",
            o.output
        );
    }
}

#[test]
fn moon_not_there() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[Task::new("web", "build", "site.txt", true, 0)],
        &[("site", "web:build")],
    );
    assert_eq!(rig.build.ensure(&revision, &[rig.handed("site")]), Ok(()));
    let never_ensured = rig.commit(
        &[Task::new("web", "build", "site.txt", true, 0)],
        &[("site", "web:build")],
    );
    let words = rig.unreachable();
    assert_eq!(words, "No such file or directory (os error 2)");
    for answer in [
        rig.build
            .ensure(&revision, &[rig.handed("site")])
            .map(|_| ()),
        rig.build.report(&revision, &rig.handed("site")).map(|_| ()),
        rig.build
            .report(&never_ensured, &rig.handed("site"))
            .map(|_| ()),
        rig.build
            .ensure(&revision, &[rig.handed("no-task")])
            .map(|_| ()),
        rig.build
            .report(&revision, &rig.handed("no-task"))
            .map(|_| ()),
    ] {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, *rig.build.source());
                assert_eq!(u.said.as_deref(), Some(words.as_str()));
            }
            other => panic!("answered {other:?} with moon gone"),
        }
    }
}

#[test]
fn what_a_run_that_passed_one_task_and_failed_another_left() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::new("app", "test", "checks.txt", true, 1),
        ],
        &[("site", "web:build"), ("checks", "app:test")],
    );
    let asked = [rig.handed("site"), rig.handed("checks")];
    assert_eq!(rig.build.ensure(&revision, &asked), Ok(()));
    let site = rig.build.report(&revision, &rig.handed("site")).unwrap();
    let checks = rig.build.report(&revision, &rig.handed("checks")).unwrap();
    assert_eq!(
        rig.build.left(&rig.ran_in(&revision)),
        Ok(vec![Left {
            build: site.build,
            tasks: vec!["web:build".into()],
            outcome: Outcome::Pass,
            files: site.files,
        }]),
        "moon archived {} of the failed task",
        checks.build
    );
}

#[test]
fn what_a_task_with_no_declared_outputs_left() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[
            Task::new("web", "build", "site.txt", true, 0),
            Task::without_output("app", "lint", 0),
        ],
        &[("site", "web:build"), ("lint", "app:lint")],
    );
    // The lint names no files, so ensure answers it unmade; its task ran.
    let _ = rig
        .build
        .ensure(&revision, &[rig.handed("site"), rig.handed("lint")]);
    let left = rig.build.left(&rig.ran_in(&revision)).unwrap();
    let lint = moon_hash(&rig.second.path, "app:lint");
    let found = left
        .iter()
        .find(|l| l.build.as_str() == lint)
        .unwrap_or_else(|| panic!("left names no build of app:lint, {lint}: {left:?}"));
    assert_eq!(found.tasks, ["app:lint"]);
    assert_eq!(found.outcome, Outcome::Pass);
    assert!(found.files.is_empty(), "{found:?}");
}

#[test]
fn left_runs_no_task() {
    let rig = MoonRig::new();
    let revision = rig.commit(
        &[Task::new("web", "build", "site.txt", true, 0)],
        &[("site", "web:build")],
    );
    assert_eq!(rig.build.ensure(&revision, &[rig.handed("site")]), Ok(()));
    let report = rig.checkout(&revision).join(".moon/cache/runReport.json");
    let before = fs::read(&report).unwrap();
    let site = rig.checkout(&revision).join("web/dist/site.txt");
    fs::remove_file(&site).unwrap();
    let left = rig.build.left(&rig.ran_in(&revision)).unwrap();
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(left[0].files.is_empty(), "{left:?}");
    assert!(!site.exists(), "left ran the task");
    assert_eq!(fs::read(&report).unwrap(), before, "left ran moon");
}
