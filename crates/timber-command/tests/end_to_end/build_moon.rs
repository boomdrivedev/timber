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
//! its archives, with moon out of reach. An output that moon keeps by its
//! digest alone is read from moon's own store, in each place where moon
//! keeps it, and moon replays the archive that a push packs of it, whether
//! or not it keeps outputs by digest. Needs moon, so it is in the tools
//! layer.

use crate::scratch;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use scratch::{moon_exec_with, moon_hash, moon_workspace, Repo, Scratch, Task};
use timber_command::profiles::build::moon::Moon;
use timber_command::profiles::projection::moon_cache::MoonCache;
use timber_command::profiles::store::layout::Layout;
use timber_conformance::seams::build::{self, BuildRig, Made};
use timber_conformance::{run, Rig};
use timber_seams::{
    Build, BuildId, BuildTask, CacheEntry, Contents, Digest, Output, OutputName, OutputTask,
    Projection, Revision, SeamError, Store,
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

/// A revision ensured in one worktree of a repository is reported from another
/// worktree, whose outputs directory is its own and empty, also once the first
/// is removed; and again in one whose outputs directory was emptied.
#[test]
fn a_revision_ensured_in_one_worktree_is_reported_from_the_next() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
    let revision = Revision::new(repo.commit("feat: the site"));
    let site = OutputTask {
        output: OutputName::new("site"),
        task: Some(BuildTask::new("web:build")),
    };
    let home = scratch.path().join("moon-home");
    let made_in = |place: &Path| {
        let build = Moon::new(place).moon_home(&home);
        assert_eq!(build.ensure(&revision, std::slice::from_ref(&site)), Ok(()));
        let report = build.report(&revision, &site).unwrap();
        let archive = format!(".moon/cache/outputs/{}.tar.gz", report.build);
        assert!(place.join(archive).is_file(), "{}", place.display());
        report
    };
    let place = |name: &str| {
        let at = scratch.path().join(name);
        let to = at.to_str().unwrap();
        repo.git(&["worktree", "add", "-q", "--detach", to, "main"]);
        at
    };

    let first = place("first");
    let report = made_in(&first);
    assert_eq!(report.files.len(), 1, "{report:?}");
    let second = place("second");
    assert_eq!(made_in(&second), report);
    for at in [&first, &second] {
        repo.git(&["worktree", "remove", "--force", at.to_str().unwrap()]);
    }
    let third = place("third");
    assert_eq!(made_in(&third), report);
    fs::remove_dir_all(third.join(".moon/cache/outputs")).unwrap();
    assert_eq!(made_in(&third), report);
}

/// An output of a workspace that sets `experiments.casOutputsCache`, for
/// which moon writes no archive, is reported from the store that moon filled,
/// and never restored from it: in the revision's checkout, in the repository's own
/// checkout where worktrees share it, and in moon's home where they share it
/// and the repository is bare.
#[test]
fn an_output_that_moon_keeps_by_digest_is_reported() {
    const BY_DIGEST: &str = "experiments:\n  casOutputsCache: true\n";
    const SHARED: &str = "cache:\n  unstable_sharedWorktreeCache: true\n";
    for (place, shared, bare) in [
        ("the checkout", false, false),
        ("the repository", true, false),
        ("moon's home", true, true),
    ] {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        let workspace = fs::read_to_string(repo.path.join(".moon/workspace.yml")).unwrap();
        let sharing = if shared { SHARED } else { "" };
        repo.write(
            ".moon/workspace.yml",
            &format!("{workspace}{BY_DIGEST}{sharing}"),
        );
        let revision = Revision::new(repo.commit("feat: outputs kept by digest"));

        let (bound, common) = if bare {
            let project = scratch.path().join("project.git");
            let tree = scratch.path().join("tree");
            let (from, project_at) = (repo.path.to_str().unwrap(), project.to_str().unwrap());
            repo.git(&["clone", "-q", "--bare", from, project_at]);
            let tree_at = tree.to_str().unwrap();
            scratch::git(&project, &["worktree", "add", "-q", "--detach", tree_at]);
            (tree, project)
        } else {
            (repo.path.clone(), repo.path.join(".git"))
        };
        let home = scratch.path().join("moon-home");
        let build = Moon::new(&bound).moon_home(&home);
        let site = OutputTask {
            output: OutputName::new("site"),
            task: Some(BuildTask::new("web:build")),
        };
        assert_eq!(
            build.ensure(&revision, std::slice::from_ref(&site)),
            Ok(()),
            "{place}"
        );

        let checkout = common.join("timber/builds").join(revision.as_str());
        let file = checkout.join("web/dist/site.txt");
        let report = build.report(&revision, &site).unwrap();
        assert_eq!(report.files, [file.display().to_string()], "{place}");
        let hash = report.build.as_str();
        assert!(
            !bound
                .join(format!(".moon/cache/outputs/{hash}.tar.gz"))
                .exists(),
            "moon wrote an archive"
        );
        let store = match (shared, bare) {
            (false, _) => checkout.join(".moon/cache"),
            (true, false) => repo.path.join(".moon/cache"),
            (true, true) => home.join("cache/shared"),
        };
        assert!(
            store
                .join("manifests")
                .join(&hash[..2])
                .join(&hash[2..])
                .is_file(),
            "moon keeps no manifest in {place}"
        );

        let gone = build.clone().moon_program(scratch.path().join("no-moon"));
        assert_eq!(gone.report(&revision, &site), Ok(report.clone()), "{place}");
        fs::remove_file(&file).unwrap();
        let entry = CacheEntry {
            build: report.build,
            digest: Digest::of(b"a pass's file"),
        };
        assert!(
            matches!(
                gone.restore(&revision, &site, &entry),
                Err(SeamError::Absent(_))
            ),
            "{place}"
        );
        assert!(!file.exists(), "{place}");
    }
}

/// An archive packed from what moon keeps by digest replays in a fresh clone,
/// with no run of the task, where moon keeps outputs by digest and where it
/// keeps archives. The setting comes by moon's variable, since the workspace
/// file is part of the task's hash.
#[test]
fn moon_replays_the_archive_packed_of_an_output_it_keeps_by_digest() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
    let workspace = fs::read_to_string(repo.path.join(".moon/workspace.yml")).unwrap();
    repo.write(
        ".moon/workspace.yml",
        &format!("{workspace}experiments:\n  casOutputsCache: true\n"),
    );
    repo.commit("feat: outputs kept by digest");
    repo.push();
    let build = BuildId::new(moon_hash(&repo.path, "web:build"));
    let layout = Layout::create(scratch.path().join("layout")).unwrap();
    let home = scratch.path().join("moon-home");
    let cache = |repo: &Repo| MoonCache::new(&repo.path, Box::new(layout.clone())).moon_home(&home);
    let output = Output {
        name: OutputName::new("web:build"),
        files: vec![],
    };
    let packed = cache(repo).pack(&output, &build, None).unwrap();
    assert!(packed.same_again, "moon wrote an archive");
    let digest = layout.put_bytes(&packed.bytes).unwrap().digest;
    let entry = CacheEntry { build, digest };

    for by_digest in ["true", "false"] {
        let clone = scratch.clone_as(&format!("by-digest-{by_digest}"));
        let entries = [entry.clone()];
        cache(&clone)
            .render(
                Contents::CacheEntries(&entries),
                clone.path.to_str().unwrap(),
            )
            .unwrap();
        moon_exec_with(
            &clone.path,
            &["web:build"],
            &[("MOON_EXPERIMENTS_CAS_OUTPUTS_CACHE", by_digest)],
        );
        let report = fs::read(clone.path.join(".moon/cache/runReport.json")).unwrap();
        let report: serde_json::Value = serde_json::from_slice(&report).unwrap();
        let actions = report["actions"].as_array().unwrap();
        let task = actions
            .iter()
            .find(|action| action["label"] == "RunTask(web:build)")
            .unwrap();
        assert_eq!(task["status"], "cached", "by digest: {by_digest}");
        assert_eq!(
            fs::read_to_string(clone.path.join("web/dist/site.txt")).unwrap(),
            "web:build"
        );
    }
}
