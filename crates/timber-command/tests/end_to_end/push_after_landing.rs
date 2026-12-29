//! The push after a landing, bound by a host's bindings file: a landing
//! on one host replays on another. sluice lands a revision whose checks
//! are two moon tasks, one declaring an output and one declaring none, in
//! places whose moon outputs directory its toolchain links under the
//! repository's common directory, as this repository's devenv shell does.
//! The push after the landing runs in the candidate's place, the checkout
//! that ran the checks, as the branch's `[tests] release` command, which
//! sluice runs there once it has landed: the built binary's `timber push
//! origin/main` on that host, bound by a file naming a layout not yet
//! made, sluice and no `[signing]`, writes both tasks' archives as cache
//! entries, since that place's run left them
//! (`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). The push in
//! the host's own checkout, whose run left nothing, writes nothing. A
//! clone on a second host, bound to the same layout and sluice, syncs the
//! revision, after which moon answers both tasks from the cache with the
//! first host's bytes. The hosts are two homes, two configuration
//! directories and two state directories in the scratch directory, and
//! the binary and moon run with none of the `SLUICE_*` or `MOON_*`
//! variables of a gate that may be running these tests. Needs moon and
//! sluice, so it is in the tools layer.

use crate::scratch;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use scratch::gate::{release_push, Gate, LINK_OUTPUTS};
use scratch::recorder::Recorder;
use scratch::{git, git_command, moon_hash, moon_workspace, Repo, Scratch, Task};
use serde_json::{json, Value};
use timber_command::profiles::store::layout::Layout;
use timber_seams::{Digest, Name, Store};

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

/// Each entry a push or a sync answered, by build identity, with the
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
fn a_landing_pushed_on_its_host_replays_on_another_host() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    let recorder = Recorder::new(repo, true, &scratch.path().join("keys"));
    moon_workspace(
        repo,
        &[
            Task::new("site", "make", "site.txt", true, 0),
            Task::without_output("site", "lint", 0),
        ],
    );
    repo.commit("feat: the site, made and linted");
    repo.push();
    // Host A's file names a layout the push makes; the branch's release
    // command pushes the landing from the place sluice ran its checks in,
    // under host A's home, configuration directory and state directory.
    let layout = scratch.path().join("layouts/shared");
    let a = Host::new(&scratch, "a");
    a.bind(&layout);
    let answer = scratch.path().join("pushed.json");
    let release = release_push(
        &[
            ("HOME", &a.home),
            ("XDG_CONFIG_HOME", &a.config),
            ("XDG_STATE_HOME", &a.state),
        ],
        &answer,
    );
    let gate = Gate::with_release(&scratch, &recorder, &[SITE, LINT], &LINK_OUTPUTS, &release);
    assert!(!layout.exists());
    let landed = gate.land("x", &[("notes/x.txt", "x")]);
    let common = PathBuf::from(git(
        &repo.path,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ));
    let outputs = common.join("moon-outputs");

    // The push the release ran, of the landing, from the candidate's
    // place.
    let pushed = gate.stepped_until(&answer, |json| {
        json["value"]["revision"] == landed.as_str() || json["answer"] != "ok"
    });
    assert_eq!(pushed["value"]["revision"], landed.as_str(), "{pushed}");
    let entries = answered(&pushed);
    assert_eq!(entries.len(), 2, "{pushed}");
    let store = Layout::open(&layout).expect("the push made the layout");
    let mut builds = BTreeSet::new();
    for (build, written) in &entries {
        assert_eq!(written["held_at"], Value::Null, "{pushed}");
        assert_eq!(written["projection"], "moon-cache", "{pushed}");
        let digest = Digest::parse(written["entry"]["digest"].as_str().unwrap()).unwrap();
        assert_eq!(
            store.resolve(&Name::new(format!("cache/{build}"))),
            Ok(digest.clone()),
            "the layout names no entry of {build}"
        );
        let archive = fs::read(outputs.join(format!("{build}.tar.gz"))).unwrap();
        assert_eq!(Digest::of(&archive), digest, "{build} pushed other bytes");
        builds.insert(build.clone());
    }

    // The push in host A's own checkout, whose run left nothing, answers
    // each build identity absent, naming the checkout, and writes nothing.
    let before = files(&layout);
    let (code, again) = a.timber(repo, &["push", "--json"]);
    assert_eq!(code, Some(0), "{again}");
    assert_eq!(again["value"]["revision"], landed.as_str(), "{again}");
    let entries = again["value"]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2, "{again}");
    for entry in entries {
        assert_eq!(entry["error"]["kind"], "absent", "{again}");
        assert_eq!(entry["error"]["source"]["seam"], "build", "{again}");
    }
    assert_eq!(
        files(&layout),
        before,
        "the push in host A's checkout wrote"
    );

    // Host B: a clone of its own, its own common directory, a file naming
    // the same layout and sluice.
    let clone = scratch.clone_as("second");
    assert!(!clone.path.join(".moon/cache").exists());
    let b = Host::new(&scratch, "b");
    b.bind(&layout);
    let (code, synced) = b.timber(&clone, &["sync", &landed, "--json"]);
    assert_eq!(code, Some(0), "{synced}");
    let filled = answered(&synced);
    let rendered: BTreeSet<String> = filled.iter().map(|(b, _)| b.clone()).collect();
    assert_eq!(rendered, builds, "{synced}");
    for (build, value) in &filled {
        assert_eq!(
            value["rendered"],
            json!(["moon-cache"]),
            "{build}: {synced}"
        );
    }

    // moon on host B answers both tasks from the cache, with host A's
    // bytes.
    for target in [SITE, LINT] {
        let hash = moon_hash(&clone.path, target);
        assert!(builds.contains(&hash), "{target} ran at {hash}, not pushed");
        assert_eq!(status(&clone.path, target), "cached", "{target}");
        assert_eq!(
            fs::read(
                clone
                    .path
                    .join(".moon/cache/outputs")
                    .join(format!("{hash}.tar.gz"))
            )
            .unwrap(),
            fs::read(outputs.join(format!("{hash}.tar.gz"))).unwrap(),
            "{target}'s archive on host B is not host A's"
        );
    }
    assert_eq!(fs::read(clone.path.join(OUTPUT)).unwrap(), SITE.as_bytes());
}
