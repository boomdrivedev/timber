//! The push that ends a run, bound by a host's bindings file: a landing
//! on one host replays on another. sluice lands a revision whose checks
//! are two moon tasks, one declaring an output and one declaring none. The
//! run ends with the push that `.config/sluice.toml` names, the built
//! binary's `timber push {folder}` on that host, bound by a file naming a
//! layout not yet made, sluice and no `[signing]`: it writes the archive of
//! the task that declares an output and then the run's signed result, which
//! the landing commit names
//! (`a-run-ends-with-the-push-of-its-cache-entries`). The push of the landed
//! revision in the host's own checkout, whose run left nothing, writes
//! nothing (`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). A
//! clone on a second host, bound to the same layout and sluice, syncs the
//! revision, after which moon answers the task with an output from the cache
//! with the pushed bytes, and runs the other. The hosts are two homes, two
//! configuration directories and two state directories in the scratch
//! directory, and the binary and moon run with none of the `SLUICE_*` or
//! `MOON_*` variables of a gate that may be running these tests. Needs moon
//! and sluice, so it is in the tools layer.

use crate::scratch;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use scratch::gate::{named_results, run_push, Gate, SIGNER};
use scratch::recorder::Recorder;
use scratch::{
    git_command, moon_hash, moon_workspace, named_origin, policy_file, Repo, Scratch, Task,
};
use serde_json::{json, Value};
use timber_command::profiles::store::layout::Layout;
use timber_seams::{result_name, Store};

/// The task that declares an output, and the file it leaves.
const SITE: &str = "site:make";
const OUTPUT: &str = "site/dist/site.txt";

/// The task that declares none.
const LINT: &str = "site:lint";

/// A host as the binary sees it: a home, a configuration directory and
/// a state directory of its own, in the scratch directory, so its drive's
/// store is its own and no other test's binary holds it.
struct Host {
    home: PathBuf,
    config: PathBuf,
    state: PathBuf,
}

impl Host {
    fn new(scratch: &Scratch, name: &str) -> Host {
        let host = Host {
            home: scratch.path().join(format!("{name}-home")),
            config: scratch.path().join(format!("{name}-config")),
            state: scratch.path().join(format!("{name}-state")),
        };
        fs::create_dir_all(&host.home).unwrap();
        host
    }

    /// A bindings file naming the layout at `layout` and sluice with the
    /// remote `origin`, and no `[signing]`.
    fn bind(&self, layout: &Path) {
        let file = self.config.join("timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            file,
            format!(
                "[store]\nlayout = {:?}\n\n[landing]\nsluice = {{ remote = \"origin\" }}\n",
                layout.display().to_string()
            ),
        )
        .unwrap();
    }

    /// The built binary run in `repo` with `args`: its exit and the one
    /// JSON document it printed.
    fn timber(&self, repo: &Repo, args: &[&str]) -> (Option<i32>, Value) {
        let mut command = Command::new(crate::program::timber());
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy().to_string();
            if name.starts_with("SLUICE_") || name.starts_with("MOON_") {
                command.env_remove(&name);
            }
        }
        // git as the scratch repositories are made: none of the host's
        // configuration, a fixed author.
        for (name, value) in git_command().get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let out = command
            .args(args)
            .current_dir(&repo.path)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("XDG_STATE_HOME", &self.state)
            .output()
            .expect("the binary runs");
        let json = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "timber {args:?} printed no JSON document ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code(), json)
    }
}

/// The status moon gave `target` in the run report it left in `dir`.
fn status(dir: &Path, target: &str) -> String {
    let report: Value =
        serde_json::from_slice(&fs::read(dir.join(".moon/cache/runReport.json")).unwrap()).unwrap();
    report["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["label"] == format!("RunTask({target})"))
        .and_then(|a| a["status"].as_str())
        .unwrap_or_else(|| panic!("moon's run report holds no run of {target}: {report}"))
        .to_string()
}

/// Every file under `dir` with its bytes, to tell a layout untouched.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                all.push((path, bytes));
            }
        }
    }
    all.sort();
    all
}

/// Each entry a sync answered, by build identity, with the
/// value it answered; panics naming the entry that is no answer.
fn answered(json: &Value) -> Vec<(String, Value)> {
    assert_eq!(json["answer"], "ok", "{json}");
    json["value"]["entries"]
        .as_array()
        .unwrap_or_else(|| panic!("no entries: {json}"))
        .iter()
        .map(|e| {
            assert_eq!(e["answer"], "ok", "{} answered {e}", e["build"]);
            (e["build"].as_str().unwrap().to_string(), e["value"].clone())
        })
        .collect()
}

#[test]
#[ignore = "needs a sluice that holds b1af29aaf, whose landing names its signed results"]
fn a_landing_pushed_on_its_host_replays_on_another_host() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    // Another host counts the result by the address that it names.
    scratch.named("acme/site");
    let recorder = Recorder::new(repo, true, &scratch.path().join("keys"));
    moon_workspace(
        repo,
        &[
            Task::new("site", "make", "site.txt", true, 0),
            Task::without_output("site", "lint", 0),
        ],
    );
    // A pass that names a file counts by a signer that the policy lists.
    policy_file(
        repo,
        &[("site", SITE)],
        &format!(
            "\n[projections]\nsite = \"file\"\n\n\
             [signers.{SIGNER}]\nssh = \"{}\"\nkinds = [\"verdict\"]\nchecks = [\"{SITE}\"]\n",
            recorder.public_key(SIGNER)
        ),
    );
    repo.commit("feat: the site, made and linted");
    repo.push();
    // Host A's file names a layout the push makes; sluice ends the run with
    // the push, under host A's home, configuration directory and state
    // directory.
    let layout = scratch.path().join("layouts/shared");
    let a = Host::new(&scratch, "a");
    a.bind(&layout);
    let push = run_push(&[
        ("HOME", &a.home),
        ("XDG_CONFIG_HOME", &a.config),
        ("XDG_STATE_HOME", &a.state),
    ]);
    let gate = Gate::new(&scratch, &recorder, &[SITE, LINT], &push);
    assert!(!layout.exists());
    let landed = gate.land("x", &[("notes/x.txt", "x")]);

    // The landing names the result of the task that makes a file alone, and
    // the push wrote that file and the result.
    let results = named_results(repo, &landed);
    let [(check, result)] = results.as_slice() else {
        panic!("the landing names other than one result: {results:?}")
    };
    assert_eq!(check, SITE);
    let store = Layout::open(&layout).expect("the run's push made the layout");
    assert_eq!(store.resolve(&result_name(result)).as_ref(), Ok(result));
    let entries = store.cache_entries().unwrap();
    let pushed: Vec<_> = entries
        .iter()
        .map(|(_, held)| held.as_ref().unwrap().digest.clone())
        .filter(|digest| digest != result)
        .collect();
    let [archive] = pushed.as_slice() else {
        panic!("the push wrote other than one file: {entries:?}")
    };

    // The push of the landing in host A's own checkout, whose run left
    // nothing, answers the build identity absent, naming the checkout, and
    // writes nothing.
    let before = files(&layout);
    let (code, again) = a.timber(repo, &["push", "--json"]);
    assert_eq!(code, Some(0), "{again}");
    assert_eq!(again["value"]["revision"], landed.as_str(), "{again}");
    let [entry] = again["value"]["entries"].as_array().unwrap().as_slice() else {
        panic!("the push answered other than one build: {again}")
    };
    assert_eq!(entry["error"]["kind"], "absent", "{again}");
    assert_eq!(entry["error"]["source"]["seam"], "build", "{again}");
    assert_eq!(
        files(&layout),
        before,
        "the push in host A's checkout wrote"
    );

    // Host B: a clone of its own, its own common directory, a file naming
    // the same layout and sluice.
    let clone = scratch.clone_as("second");
    named_origin(&clone, &scratch.remote, "acme/site");
    assert!(!clone.path.join(".moon/cache").exists());
    let b = Host::new(&scratch, "b");
    b.bind(&layout);
    let (code, synced) = b.timber(&clone, &["sync", &landed, "--json"]);
    assert_eq!(code, Some(0), "{synced}");
    let filled = answered(&synced);
    let [(build, value)] = filled.as_slice() else {
        panic!("the sync answered other than one build: {synced}")
    };
    assert_eq!(value["rendered"], json!(["moon-cache"]), "{synced}");

    // moon on host B answers the task with an output from the cache, with the
    // pushed bytes, and runs the other, of which the run pushed nothing.
    assert_eq!(&moon_hash(&clone.path, SITE), build);
    assert_eq!(status(&clone.path, SITE), "cached");
    let outputs = clone.path.join(".moon/cache/outputs");
    assert_eq!(
        fs::read(outputs.join(format!("{build}.tar.gz"))).unwrap(),
        store.bytes_of(archive).unwrap(),
        "the archive on host B is not the one that host A's run pushed"
    );
    moon_hash(&clone.path, LINT);
    assert_ne!(status(&clone.path, LINT), "cached");
    assert_eq!(fs::read(clone.path.join(OUTPUT)).unwrap(), SITE.as_bytes());
}
