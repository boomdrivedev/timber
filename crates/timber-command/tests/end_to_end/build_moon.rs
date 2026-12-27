//! The build seam bound to moon, each test on a scratch repository of its
//! own: the suite's build group over it, and the checkout an ensure runs
//! in, which only git proves holds the revision's tree alone. Each output
//! is handed with the task that makes it, as the core hands it from the
//! policy's declarations, and no policy file names it
//! (`the-policy-seam-answers-the-repositorys-declarations`). How the
//! profile reads moon's run report, what a run left among it, is its unit
//! tests'; a replay from the store, `push_after_landing.rs`'s and
//! `pool_run_publish.rs`'s. An output is restored from the archive the
//! second clone's moon made, copied where the bound repository's moon keeps
//! its archives, with moon out of reach. Needs moon, so it is in the tools
//! layer.

use crate::scratch;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use scratch::{moon_workspace, Repo, Scratch, Task};
use timber_command::profiles::build::moon::Moon;
use timber_conformance::seams::build::{self, BuildRig, Made};
use timber_conformance::{run, Rig};
use timber_seams::{Build, BuildTask, CacheEntry, Digest, OutputName, OutputTask, Revision};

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

    /// `output` ensured at `revision` by the second clone's build, and
    /// the archive of the hash it reported copied from the second clone's
    /// outputs directory into the bound repository's, where a projection
    /// renders an entry; the entry.
    fn rendered(&self, revision: &Revision, output: &OutputName) -> CacheEntry {
        let asked = self.handed(output.as_str());
        self.second_host
            .ensure(revision, std::slice::from_ref(&asked))
            .unwrap();
        let build = self.second_host.report(revision, &asked).unwrap().build;
        let archive = format!("{build}.tar.gz");
        let outputs = self.scratch.repo.path.join(".moon/cache/outputs");
        fs::create_dir_all(&outputs).unwrap();
        fs::copy(
            self.second.path.join(".moon/cache/outputs").join(&archive),
            outputs.join(&archive),
        )
        .unwrap();
        let digest = Digest::of(&fs::read(outputs.join(&archive)).unwrap());
        CacheEntry { build, digest }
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

/// The checkout an ensure runs in holds its revision's tree and nothing
/// of the bound checkout's own: no edit, no untracked file, and another
/// revision's checkout apart, so nothing is built from what did not land
/// (publish-refuses-a-revision-that-has-not-landed).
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
