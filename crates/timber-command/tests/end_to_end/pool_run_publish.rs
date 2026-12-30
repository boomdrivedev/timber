//! A check job's push replays on a fresh host after the landing
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks). A clone runs
//! a candidate's check tasks in one `moon exec`, as a pool's run job does
//! on a runner that keeps nothing, and the built binary's `timber push
//! --left` there, bound by a file naming a layout and nothing else,
//! writes what the run left; the clone is deleted; the candidate lands on
//! signed verdicts of the job's task hashes, each naming the archive that was
//! pushed, in a landing commit from before sluice's named signed results, as
//! the recorder writes one, since `laptop.rs` and `signed_results.rs` publish
//! the landings that name them; and a fresh clone bound to the same layout, sluice and a
//! key publishes the landed revision with no moon on its `PATH`, offering
//! the bytes the first clone's tasks wrote, restored from their cache
//! entries, and moving no channel (a-publish-runs-no-build-tool). It holds
//! for two outputs of the one component a repository is, and for timber's
//! own shape: one component `timber` and its three archives, the two
//! Linux ones and the macOS one, each an output whose name holds dots. It
//! holds too where moon keeps the job's outputs by digest and writes no
//! archive (`experiments.casOutputsCache`). A run whose archive is gone before the
//! push is the moon profile's unit tests', and the publish's refusal of an
//! output the store does not hold the core's. The tasks write random
//! bytes, so bytes a task made again would differ. The hosts are homes,
//! configuration directories and state directories in the scratch
//! directory, and the binary runs with none of the `SLUICE_*` or `MOON_*`
//! variables of a gate that may be running these tests. Needs moon and
//! ssh-keygen, so it is in the tools layer.

use crate::scratch;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use scratch::recorder::{Ran, Recorder};
use scratch::{
    build_outputs, git_command, moon_exec, moon_hash, named_origin, ssh_keygen, Repo, Scratch,
    POLICY_FILE,
};
use serde_json::Value;
use timber_command::profiles::store::layout::Layout;
use timber_seams::{Digest, Held, Manifest, Store};

/// The identity the publisher signs as.
const PUBLISHER: &str = "publisher";

/// The signer of the checks' verdicts, and the system that its run was on.
const SIGNER: &str = "box";
const SYSTEM: &str = "linux-x64";

/// The branch that holds the candidate until it lands.
const CANDIDATE: &str = "unit/x";

/// A repository's shape for the pool: moon's projects, each a name and
/// its directory; each output, the task that makes it and the file it
/// leaves, from the repository's root, which the task writes in its
/// project's `dist`; the policy file's declaration of the outputs, beside
/// the table naming their tasks; and the file a candidate adds.
struct Shape {
    projects: &'static [(&'static str, &'static str)],
    outputs: &'static [(&'static str, &'static str, &'static str)],
    declared: String,
    adds: &'static str,
    /// Whether moon keeps outputs by digest and writes no archive.
    by_digest: bool,
}

impl Shape {
    /// The one component the repository is, its two outputs `notes` and
    /// `site` each of a project of its own and packed as a file.
    fn notes_and_site() -> Shape {
        Shape {
            projects: &[("notes", "notes"), ("site", "site")],
            outputs: &[
                ("notes", "notes:build", "notes/dist/notes.txt"),
                ("site", "site:make", "site/dist/site.txt"),
            ],
            declared: "outputs = [\"notes\", \"site\"]\n\n\
                       [projections]\nnotes = \"file\"\nsite = \"file\"\n"
                .into(),
            adds: "notes/x.txt",
            by_digest: false,
        }
    }

    /// timber's own shape: the one component `timber`, prefix `v`, its
    /// three archives packed as files, made by `cli:dist-x86_64-linux`,
    /// `cli:dist-aarch64-linux` and `cli:dist-aarch64-darwin` of the
    /// project `cli` at `crates/timber`.
    fn timbers() -> Shape {
        Shape {
            projects: &[("cli", "crates/timber")],
            outputs: &[
                (
                    "timber-x86_64-linux.tar.gz",
                    "cli:dist-x86_64-linux",
                    "crates/timber/dist/timber-x86_64-linux.tar.gz",
                ),
                (
                    "timber-aarch64-linux.tar.gz",
                    "cli:dist-aarch64-linux",
                    "crates/timber/dist/timber-aarch64-linux.tar.gz",
                ),
                (
                    "timber-aarch64-darwin.tar.gz",
                    "cli:dist-aarch64-darwin",
                    "crates/timber/dist/timber-aarch64-darwin.tar.gz",
                ),
            ],
            declared: "[[component]]\nname = \"timber\"\n\
                       outputs = [\"timber-x86_64-linux.tar.gz\", \"timber-aarch64-linux.tar.gz\", \
                       \"timber-aarch64-darwin.tar.gz\"]\n\
                       paths = [\"crates/**\"]\nprefix = \"v\"\n\
                       projections = { \"timber-x86_64-linux.tar.gz\" = \"file\", \
                       \"timber-aarch64-linux.tar.gz\" = \"file\", \
                       \"timber-aarch64-darwin.tar.gz\" = \"file\" }\n"
                .into(),
            adds: "crates/timber/x.txt",
            by_digest: false,
        }
    }

    /// Each task that makes an output, a check of the landing.
    fn tasks(&self) -> Vec<&'static str> {
        self.outputs.iter().map(|(_, task, _)| *task).collect()
    }
}

/// A host as the binary sees it: a home, a configuration directory and
/// a state directory of its own, in the scratch directory, so its drive's
/// store is its own and no other test's binary holds it; and the `PATH`
/// the binary runs with, the test's own where it names none.
struct Host {
    home: PathBuf,
    config: PathBuf,
    state: PathBuf,
    path: Option<PathBuf>,
}

impl Host {
    fn new(scratch: &Scratch, name: &str) -> Host {
        let host = Host {
            home: scratch.path().join(format!("{name}-home")),
            config: scratch.path().join(format!("{name}-config")),
            state: scratch.path().join(format!("{name}-state")),
            path: None,
        };
        fs::create_dir_all(&host.home).unwrap();
        host
    }

    /// `text` as the host's bindings file.
    fn bind(&self, text: &str) {
        let file = self.config.join("timber/config.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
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
        if let Some(path) = &self.path {
            command.env("PATH", path);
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

/// An SSH key made by ssh-keygen at `path`, mode 0600.
fn keygen(path: &Path, comment: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let out = Command::new(ssh_keygen())
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
}

/// The scratch world: a repository of `shape`, the recorder of its landings,
/// a candidate that has not landed, and the layout every host binds.
struct Pool {
    scratch: Scratch,
    shape: Shape,
    recorder: Recorder,
    candidate: String,
    layout: PathBuf,
}

impl Pool {
    /// The repository's tasks, each writing random bytes to the file it
    /// declares, and the policy file declaring their outputs and listing the
    /// signer of their verdicts, committed and pushed; and a candidate off
    /// `main` adding a file of the component.
    fn new(shape: Shape) -> Pool {
        let scratch = Scratch::new();
        let repo = &scratch.repo;
        scratch.named("agentplot/pool");
        let recorder = Recorder::new(repo, true, &scratch.path().join("keys"));
        let projects: String = shape
            .projects
            .iter()
            .map(|(name, dir)| format!("  {name}: '{dir}'\n"))
            .collect();
        let by_digest = shape.by_digest;
        repo.write(
            ".moon/workspace.yml",
            &format!(
                "projects:\n{projects}\
                 vcs:\n  client: 'git'\n  defaultBranch: 'main'\ntelemetry: false\n\
                 experiments:\n  casOutputsCache: {by_digest}\n"
            ),
        );
        for (project, dir) in shape.projects {
            let mut config = String::from("tasks:\n");
            for (_, target, file) in shape.outputs {
                let (of, task) = target.split_once(':').unwrap();
                if of != *project {
                    continue;
                }
                let name = Path::new(file).file_name().unwrap().to_str().unwrap();
                config.push_str(&format!(
                    "  {task}:\n    command: 'sh -c \"mkdir -p dist && \
                     od -An -N16 -tx1 /dev/urandom > dist/{name}\"'\n    \
                     inputs: ['moon.yml']\n    outputs: ['dist/{name}']\n    options: {{shell: false}}\n"
                ));
            }
            repo.write(&format!("{dir}/moon.yml"), &config);
        }
        let tasks: Vec<(&str, &str)> = shape
            .outputs
            .iter()
            .map(|(output, task, _)| (*output, *task))
            .collect();
        let checks: Vec<String> = shape.tasks().iter().map(|t| format!("\"{t}\"")).collect();
        repo.write(
            POLICY_FILE,
            &format!(
                "{}{}\n[signers.{SIGNER}]\nssh = \"{}\"\nkinds = [\"verdict\"]\nchecks = [{}]\n",
                shape.declared,
                build_outputs(&tasks),
                recorder.public_key(SIGNER),
                checks.join(", ")
            ),
        );
        repo.commit("feat: the outputs and their tasks");
        repo.push();
        repo.write(shape.adds, "x");
        let candidate = recorder.entry("feat: x");
        repo.git(&["branch", CANDIDATE, &candidate]);
        let layout = scratch.path().join("layouts/shared");
        Pool {
            scratch,
            shape,
            recorder,
            candidate,
            layout,
        }
    }

    /// A clone at the candidate, every task run there in one `moon exec`,
    /// as a pool's run job runs the checks; the clone, and the bytes each
    /// output's task wrote, by output.
    fn job(&self) -> (Repo, Vec<(String, Vec<u8>)>) {
        let job = self.scratch.clone_as("job");
        let from = self.scratch.repo.path.to_str().unwrap();
        job.git(&["fetch", "-q", from, CANDIDATE]);
        job.git(&["checkout", "-q", "--detach", "FETCH_HEAD"]);
        moon_exec(&job.path, &self.shape.tasks());
        let wrote = self
            .shape
            .outputs
            .iter()
            .map(|(output, _, file)| (output.to_string(), fs::read(job.path.join(file)).unwrap()))
            .collect();
        (job, wrote)
    }

    /// The built binary's `push --left` in `job`, bound by a file naming
    /// the layout alone; its exit and its answer.
    fn push_left(&self, job: &Repo) -> (Option<i32>, Value) {
        let host = Host::new(&self.scratch, "job");
        host.bind(&format!(
            "[store]\nlayout = {:?}\n",
            self.layout.display().to_string()
        ));
        host.timber(job, &["push", "--left", "--json"])
    }

    /// The candidate landed on a pass of every task, each at the hash that
    /// moon gave it in the job and naming the file that the job pushed, signed
    /// by [`SIGNER`]; the landed revision.
    fn land(&self, passed: &[(&str, String, Digest)]) -> String {
        let from = self.scratch.repo.head();
        let landed = self
            .recorder
            .land_entries(&[&self.candidate], true, &[&from]);
        let results: Vec<Ran> = passed
            .iter()
            .map(|(task, hash, file)| Ran::made(task, hash, file))
            .collect();
        self.recorder
            .record(SIGNER, &landed.combination, SYSTEM, &results);
        landed.commits[0].clone()
    }

    /// A fresh clone, its `origin` named `agentplot/pool` so the drive store
    /// keeps its records by that name
    /// (timbers-records-are-events-of-its-store-for-each-drive), bound to
    /// the layout, sluice on `origin` and a key of its own, publishing
    /// `landed` with a `PATH` holding git and the shell that runs git's ssh, the
    /// programs a publish runs, and no moon (a-publish-runs-no-build-tool), which offers the
    /// version and moves no channel
    /// (publish-offers-only-what-the-verdicts-name-and-moves-nothing); the
    /// clone, and the publish's exit and answer.
    fn publish(&self, landed: &str) -> (Repo, Option<i32>, Value) {
        let clone = self.scratch.clone_as("publisher");
        named_origin(&clone, &self.scratch.remote, "agentplot/pool");
        let mut host = Host::new(&self.scratch, PUBLISHER);
        host.path = Some(self.scratch.path_of("publisher-path", &["git", "sh"]));
        keygen(&host.home.join(".config/timber/signing"), "host@publisher");
        host.bind(&format!(
            "[store]\nlayout = {:?}\n\n\
             [landing]\nsluice = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{PUBLISHER}\"\nkey = \"~/.config/timber/signing\"\n",
            self.layout.display().to_string()
        ));
        let (code, published) = host.timber(&clone, &["publish", landed, "--json"]);
        (clone, code, published)
    }
}

/// The one component's answer of a publish.
fn component(json: &Value) -> &Value {
    assert_eq!(json["answer"], "ok", "{json}");
    let components = json["value"]["components"].as_array().unwrap();
    assert_eq!(components.len(), 1, "{json}");
    &components[0]
}

/// The pool's check job run and pushed with `--left`, the job's clone
/// deleted, the candidate landed, and a fresh clone's publish with no
/// moon: each output offered with the bytes the job's task wrote, read
/// from the store, and no moon run in the revision's checkout.
fn published_from_the_store_with_no_moon(pool: &Pool) {
    let outputs = pool.shape.outputs.len();
    let (job, wrote) = pool.job();
    let (code, pushed) = pool.push_left(&job);
    assert_eq!(code, Some(0), "{pushed}");
    let entries = pushed["value"]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), outputs, "{pushed}");
    for entry in entries {
        assert_eq!(entry["answer"], "ok", "{pushed}");
        assert_eq!(entry["value"]["held_at"], Value::Null, "{pushed}");
    }
    // Read once the push is done, since moon writes its run report again.
    let hash = |task: &'static str| {
        let hash = moon_hash(&job.path, task);
        let entry = entries.iter().find(|entry| entry["build"] == hash.as_str());
        let entry = entry.unwrap_or_else(|| panic!("{task} ran at {hash}, not pushed: {pushed}"));
        let file = entry["value"]["entry"]["digest"].as_str().unwrap();
        (task, hash, Digest::parse(file).unwrap())
    };
    let passed: Vec<(&str, String, Digest)> = pool.shape.tasks().into_iter().map(hash).collect();
    for (_, hash, _) in &passed {
        let archive = format!(".moon/cache/outputs/{hash}.tar.gz");
        assert_ne!(job.path.join(archive).exists(), pool.shape.by_digest);
    }
    fs::remove_dir_all(&job.path).unwrap();

    let landed = pool.land(&passed);
    let (clone, code, published) = pool.publish(&landed);
    assert_eq!(code, Some(0), "{published}");
    let component = component(&published);
    assert_eq!(component["answer"], "ok", "{published}");
    assert!(component.get("gate").is_none(), "{published}");
    let artifacts = component["value"]["artifacts"].as_array().unwrap();
    assert_eq!(artifacts.len(), outputs, "{published}");

    // Each artifact's bytes are what the job's task wrote, read from the
    // store, and moon ran nothing in the revision's checkout.
    let layout = Layout::open(&pool.layout).unwrap();
    for artifact in artifacts {
        let output = artifact["output"].as_str().unwrap();
        let bytes = Digest::parse(artifact["bytes"].as_str().unwrap()).unwrap();
        let Ok(Held::Bytes(held)) = layout.read(&bytes) else {
            panic!("the layout holds no bytes at {bytes}")
        };
        let (_, written) = wrote.iter().find(|(o, _)| o == output).unwrap();
        assert_eq!(
            &held, written,
            "{output} offered bytes the job did not write"
        );
        let Ok(Held::Manifest(Manifest::Artifact { layers, .. })) =
            layout.read(&Digest::parse(artifact["digest"].as_str().unwrap()).unwrap())
        else {
            panic!("the layout holds no artifact for {output}")
        };
        assert_eq!(layers, [bytes]);
    }
    let report = clone
        .path
        .join(".git/timber/builds")
        .join(&landed)
        .join(".moon/cache/runReport.json");
    assert!(!report.exists(), "moon ran in the revision's checkout");
}

#[test]
fn a_check_jobs_push_is_published_from_the_store_by_a_fresh_clone() {
    published_from_the_store_with_no_moon(&Pool::new(Shape::notes_and_site()));
}

#[test]
fn timbers_archives_are_published_from_their_cache_entries_with_no_moon() {
    published_from_the_store_with_no_moon(&Pool::new(Shape::timbers()));
}

#[test]
fn outputs_that_moon_keeps_by_digest_alone_are_published_from_their_cache_entries() {
    published_from_the_store_with_no_moon(&Pool::new(Shape {
        by_digest: true,
        ..Shape::notes_and_site()
    }));
}
