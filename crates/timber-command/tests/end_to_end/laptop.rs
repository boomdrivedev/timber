//! The laptop end to end: the built binary, bound by a bindings file,
//! publishes a landed revision and then publishes it again, which writes
//! nothing and answers the same index, over a scratch repository that
//! sluice gates and whose builds moon runs, read as landed from the
//! landing commit sluice wrote
//! (timber-reads-each-landing-from-its-landing-commit-alone), the files of
//! the run and its signed result pushed by the policy's `[cache] push`,
//! which ends the run, and then published as a landing
//! host's driver publishes it, then a second clone with a copy of the
//! layout and no key verifying what the laptop published
//! (the-host-binds-its-seams-in-one-file,
//! a-host-pushes-only-the-cache-entries-of-its-own-tasks). The key a
//! host with nothing written makes at its first sign is the host key
//! signer's unit tests'. The binary runs with its home and its
//! configuration and state directories in the scratch directory, and none
//! of the `SLUICE_*` or `MOON_*` variables of a gate that may be running
//! these tests. Needs moon, sluice and ssh-keygen, so it is in the tools
//! layer.

use crate::fixtures;
use crate::scratch;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use scratch::gate::{named_results, run_push, Gate, SIGNER};
use scratch::recorder::Recorder;
use scratch::{git_command, moon_workspace, policy_file, ssh_keygen, Repo, Scratch, Task};
use serde_json::{json, Value};
use timber_command::profiles::store::layout::Layout;
use timber_core::Provenance;
use timber_seams::{result_name, Claim, Digest, DriveStore, Store};

/// The identity the laptop signs as.
const LAPTOP: &str = "laptop";

/// The two outputs, the task that makes each, and the projection that
/// packs it.
const OUTPUTS: [(&str, &str, &str); 2] = [
    ("notes", "notes:build", "file"),
    ("image", "image:build", "image"),
];

/// A host as the binary sees it: a home, a configuration directory and a
/// state directory of its own, in the scratch directory.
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

    /// The push that ends each run of sluice's on this host.
    fn push(&self) -> String {
        run_push(&[
            ("HOME", &self.home),
            ("XDG_CONFIG_HOME", &self.config),
            ("XDG_STATE_HOME", &self.state),
        ])
    }

    /// The drive store of the records of the repository at `repo` in the drive
    /// `local`'s store of the host's state directory, as the binary's
    /// binding keeps them; it holds the store until it is dropped.
    fn drive_store(
        &self,
        repo: &Path,
    ) -> timber_command::profiles::drive_store::drive::client::Client {
        use timber_command::profiles::drive_store::drive::{client::Client, open};
        Client::of(
            &self.state.join("timber"),
            &open::local(),
            timber_command::bindings::repository_named(repo, Some("origin")),
            &[],
            None,
            None,
            std::sync::Arc::new(|| panic!("a test's read started a serving process")),
        )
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

/// An SSH key made by ssh-keygen at `path`, mode 0600; answers its
/// public half as a policy lists it.
fn keygen(path: &Path, comment: &str) -> String {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let out = Command::new(ssh_keygen())
        .args(["-q", "-t", "ed25519", "-N", "", "-C", comment, "-f"])
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    fs::read_to_string(path.with_extension("pub"))
        .unwrap()
        .trim()
        .to_string()
}

/// Every file under `dir`, by its path there, with its size and its
/// bytes' digest.
fn listing(dir: &Path) -> BTreeMap<PathBuf, (u64, Digest)> {
    let mut files = BTreeMap::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                let rel = path.strip_prefix(dir).unwrap().to_path_buf();
                files.insert(rel, (bytes.len() as u64, Digest::of(&bytes)));
            }
        }
    }
    files
}

/// `from` copied to `to`, every file and directory under it.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let into = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &into);
        } else {
            fs::copy(&path, &into).unwrap();
        }
    }
}

/// The scratch world: a repository sluice gates, the laptop's host, its
/// key and the revision sluice landed.
struct Laptop {
    scratch: Scratch,
    host: Host,
    layout: PathBuf,
    landed: String,
}

/// The repository's moon tasks, the image's archive and a policy file
/// naming the outputs and their projections with `tables` after them,
/// committed and pushed, and sluice gating `main` on both tasks, its
/// landing's verdicts signed by `recorder`'s key for [`SIGNER`], and each
/// run ended by `push`
/// (a-run-ends-with-the-push-of-its-cache-entries).
fn gated(scratch: &Scratch, recorder: &Recorder, tables: &str, push: &str) -> Gate {
    let repo = &scratch.repo;
    // The shared history the version's name is claimed in
    // (the-version-is-derived-and-claimed-before-anything-is-packed).
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    moon_workspace(
        repo,
        &[
            Task::new("notes", "build", "notes.txt", true, 0),
            Task::new("image", "build", "image.tar", true, 0),
        ],
    );
    // The image task copies the archive the repository holds.
    repo.write(
        "image/moon.yml",
        "tasks:\n  build:\n    command: 'sh -c \"mkdir -p dist && cp image.tar dist/image.tar\"'\n    \
         inputs: ['moon.yml', 'image.tar']\n    outputs: ['dist/image.tar']\n    options: {shell: false}\n",
    );
    fs::write(
        repo.path.join("image/image.tar"),
        fixtures::image::archive(),
    )
    .unwrap();
    let projections: String = OUTPUTS
        .iter()
        .map(|(output, _, ecosystem)| format!("{output} = \"{ecosystem}\"\n"))
        .collect();
    policy_file(
        repo,
        &OUTPUTS.map(|(output, task, _)| (output, task)),
        &format!("\n[projections]\n{projections}\n{tables}"),
    );
    repo.commit("feat: the notes and the image");
    repo.push();
    Gate::new(scratch, recorder, &OUTPUTS.map(|(_, task, _)| task), push)
}

impl Laptop {
    /// The gated repository, its policy naming the laptop's key for
    /// provenance, the landing's verdicts, and main's CI job's key for
    /// promotion, so the laptop offers and moves no channel; sluice lands
    /// a submission; and the laptop's bindings file names a fresh layout,
    /// sluice with the remote and the laptop's key
    /// (the-core-starts-nothing-after-an-offer-or-a-landing,
    /// a-channel-move-is-signed-by-whoever-makes-it).
    fn new() -> Laptop {
        let scratch = Scratch::new();
        scratch.named("agentplot/laptop");
        let host = Host::new(&scratch, LAPTOP);
        let key = host.home.join(".config/timber/signing");
        let laptop_key = keygen(&key, "host@laptop");
        let ci_key = keygen(&scratch.path().join("ci-key/signing"), "ci@box");
        let recorder = Recorder::new(&scratch.repo, true, &scratch.path().join("keys"));
        let checks: Vec<String> = OUTPUTS.iter().map(|(_, t, _)| format!("\"{t}\"")).collect();
        // Each output's verdict is required of sluice's signer, by whose key a
        // second machine tells it.
        let required: String = OUTPUTS
            .iter()
            .map(|(_, task, _)| {
                format!(", {{ kind = \"verdict\", check = \"{task}\", signers = [\"{SIGNER}\"] }}")
            })
            .collect();
        let layout = host.home.join(".local/share/timber/layout");
        host.bind(&format!(
            "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
             [landing]\nsluice = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"{LAPTOP}\"\nkey = \"~/.config/timber/signing\"\n"
        ));
        let gate = gated(
            &scratch,
            &recorder,
            &format!(
                "[signers.{LAPTOP}]\nssh = \"{laptop_key}\"\nkinds = [\"provenance\"]\n\n\
                 [signers.{SIGNER}]\nssh = \"{}\"\nkinds = [\"verdict\"]\nchecks = [{}]\n\n\
                 [signers.ci]\nssh = \"{ci_key}\"\nkinds = [\"promotion\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{LAPTOP}\"] }}{required}]\n",
                recorder.public_key(SIGNER),
                checks.join(", ")
            ),
            &host.push(),
        );
        let landed = gate.land("x", &[("notes/x.txt", "x")]);
        Laptop {
            scratch,
            host,
            layout,
            landed,
        }
    }

    fn publish(&self) -> (Option<i32>, Value) {
        self.host
            .timber(&self.scratch.repo, &["publish", &self.landed, "--json"])
    }

    /// Every publish the laptop's drive store holds, none where it holds
    /// none.
    fn recorded(&self) -> Vec<timber_seams::Publish> {
        self.host
            .drive_store(&self.scratch.repo.path)
            .published(None)
            .unwrap_or_default()
    }
}

/// The one component's published version, from publish's answer.
fn published(json: &Value) -> &Value {
    assert_eq!(json["answer"], "ok", "{json}");
    let components = json["value"]["components"].as_array().unwrap();
    assert_eq!(components.len(), 1, "{json}");
    assert_eq!(components[0]["answer"], "ok", "{json}");
    let value = &components[0]["value"];
    assert_eq!(value["published"], "version", "{json}");
    value
}

#[test]
#[ignore = "needs a sluice that holds b1af29aaf, whose landing names its signed results"]
fn the_laptop_publishes_a_sluice_landing_and_a_second_machine_verifies_a_copy() {
    let laptop = Laptop::new();
    // The run's push wrote the file of each task and then the run's signed
    // result, which the landing commit names for each.
    let results = named_results(&laptop.scratch.repo, &laptop.landed);
    let checks: Vec<&str> = results.iter().map(|(check, _)| check.as_str()).collect();
    let mut tasks = OUTPUTS.map(|(_, task, _)| task);
    tasks.sort_unstable();
    assert_eq!(checks, tasks);
    let pushed = Layout::open(&laptop.layout).expect("the run's push made the layout");
    for (check, digest) in &results {
        assert_eq!(
            pushed.resolve(&result_name(digest)).as_ref(),
            Ok(digest),
            "{check}"
        );
    }

    // The landed revision offered, each artifact with its provenance
    // signed by the laptop and sluice's verdicts carried in it.
    let (code, first) = laptop.publish();
    assert_eq!(code, Some(0), "{first}");
    let version = published(&first);
    assert_eq!(version["version"], "0.1.0", "{first}");
    assert_eq!(version["tag"], "v0.1.0");
    assert_eq!(version["revision"], laptop.landed.as_str());
    let index = version["index"].as_str().unwrap().to_string();
    let artifacts = version["artifacts"].as_array().unwrap();
    let packed: BTreeSet<(&str, &str)> = artifacts
        .iter()
        .map(|a| {
            (
                a["ecosystem"].as_str().unwrap(),
                a["name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        packed,
        BTreeSet::from([("file", "notes"), ("image", "image")]),
        "{first}"
    );
    let layout = Layout::open(&laptop.layout).expect("the layout is there");
    for artifact in artifacts {
        let digest = Digest::parse(artifact["digest"].as_str().unwrap()).unwrap();
        let claims = artifact["claims"].as_array().unwrap();
        assert_eq!(claims.len(), 1, "{artifact}");
        assert_eq!(claims[0]["kind"], "provenance");
        assert_eq!(claims[0]["signer"], LAPTOP);
        let held = layout.claims_of(&digest).unwrap();
        let [envelope] = held.as_slice() else {
            panic!("{} claims are attached to {digest}", held.len())
        };
        assert_eq!(envelope.sole().map(|s| s.signer.as_str()), Some(LAPTOP));
        let provenance = Claim::from_envelope(envelope)
            .as_ref()
            .and_then(Provenance::of)
            .expect("a provenance of timber's form");
        let task = OUTPUTS
            .iter()
            .find(|(output, _, _)| *output == provenance.output.as_str())
            .map(|(_, task, _)| *task)
            .unwrap();
        assert!(!provenance.carried.is_empty(), "no verdict was carried");
        for carried in &provenance.carried {
            assert_eq!(carried.check.as_str(), task);
            assert_eq!(carried.signer.as_str(), SIGNER);
            assert_eq!(carried.build.as_str(), artifact["build"].as_str().unwrap());
        }
    }
    let mut named: Vec<String> =
        serde_json::from_slice::<Value>(&fs::read(laptop.layout.join("index.json")).unwrap())
            .unwrap()["manifests"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["annotations"]["org.opencontainers.image.ref.name"].as_str())
            .filter(|name| !name.starts_with("cache/"))
            .map(str::to_string)
            .collect();
    named.sort();
    // Each artifact's name and the version's, and no other ref, a
    // channel's among them
    // (an-artifacts-name-points-at-its-versions-index).
    let mut made: Vec<String> = artifacts
        .iter()
        .map(|a| a["store_name"].as_str().unwrap().to_string())
        .chain(std::iter::once("v0.1.0".to_string()))
        .collect();
    made.sort();
    assert_eq!(
        named, made,
        "the layout names another ref than the push's entries, a channel"
    );

    // The host's record names the store as the bindings file names it,
    // the layout's path with ~/ expanded
    // (the-host-binds-its-seams-in-one-file).
    let store = json!({
        "seam": "store",
        "profile": format!("layout {}", laptop.layout.display()),
    });
    assert_eq!(version["store"], store, "{first}");
    let (code, status) = laptop
        .host
        .timber(&laptop.scratch.repo, &["status", "--json"]);
    assert_eq!(code, Some(0), "{status}");
    let entry = &status["value"]["published"]["value"]["components"][0]["versions"][0];
    assert_eq!(entry["version"], "0.1.0", "{status}");
    assert_eq!(entry["store"], store, "{status}");

    // The same revision again answers the same index, and changes no
    // file of the layout and no publish the drive store holds.
    let before = (listing(&laptop.layout), laptop.recorded());
    assert!(!before.1.is_empty(), "the host recorded nothing");
    let (code, again) = laptop.publish();
    assert_eq!(code, Some(0), "{again}");
    assert_eq!(published(&again)["index"], index.as_str(), "{again}");
    assert_eq!(
        (listing(&laptop.layout), laptop.recorded()),
        before,
        "the repeat changed a file of the layout or a publish recorded"
    );

    // A second machine: a clone, a copy of the layout, and a bindings
    // file naming the copy and sluice and no key.
    let clone = laptop.scratch.clone_as("second");
    crate::scratch::named_origin(&clone, &laptop.scratch.remote, "agentplot/laptop");
    let copied = laptop.scratch.path().join("layouts/copied");
    copy(&laptop.layout, &copied);
    let second = Host::new(&laptop.scratch, "second");
    second.bind(&format!(
        "[store]\nlayout = {:?}\n\n[landing]\nsluice = {{ remote = \"origin\" }}\n",
        copied.display().to_string()
    ));
    let (code, verified) = second.timber(&clone, &["verify", "0.1.0", "--json"]);
    assert_eq!(code, Some(0), "{verified}");
    assert_eq!(verified["answer"], "ok", "{verified}");
    let value = &verified["value"];
    assert_eq!(value["index"], index.as_str());
    // Each output's artifact and the notes, one provenance each.
    let notes = version["notes"]["digest"].as_str().expect("the notes");
    let on: BTreeSet<&str> = artifacts
        .iter()
        .map(|a| a["digest"].as_str().unwrap())
        .chain([notes])
        .collect();
    let told = value["claims"].as_array().unwrap();
    let provenances: Vec<&Value> = told.iter().filter(|t| t["kind"] == "provenance").collect();
    assert_eq!(provenances.len(), on.len(), "{verified}");
    for provenance in &provenances {
        assert!(
            on.contains(provenance["on"].as_str().unwrap()),
            "{provenance}"
        );
        assert_eq!(provenance["made_by"], LAPTOP, "{provenance}");
        assert_eq!(provenance["counts"], true, "{provenance}");
    }
    let verdicts: Vec<&Value> = told.iter().filter(|t| t["kind"] == "verdict").collect();
    assert!(verdicts.len() >= artifacts.len(), "{verified}");
    for verdict in verdicts {
        let carrier = provenances
            .iter()
            .find(|p| p["envelope"] == verdict["carried_in"])
            .unwrap_or_else(|| panic!("{verdict} names no provenance it was carried in"));
        assert_eq!(carrier["on"], verdict["on"], "{verdict}");
        // sluice itself signed it with the key that the policy lists.
        assert_eq!(verdict["made_by"], SIGNER, "{verdict}");
        assert_eq!(verdict["counts"], true, "{verdict}");
    }
    assert_eq!(
        listing(&copied),
        before.0,
        "verify wrote to the copied layout"
    );
}

// Requirement: A publish with no revision takes the newest merged commit, and
// then makes the policy's moves

/// The one command of a scheduler, in a repository that names one for its
/// publish: two merges make one version of the newest, `beta` moves to it, and
/// the next start of the clock finds nothing to do. No sluice and no forge.
#[test]
fn branch_published_by_a_schedulers_one_command_twice_makes_one_version() {
    let scratch = Scratch::new();
    scratch.named("agentplot/laptop");
    let host = Host::new(&scratch, LAPTOP);
    let key = keygen(&host.home.join(".config/timber/signing"), "host@laptop");
    host.bind(&format!(
        "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
         [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
         [signing]\nsigner = \"{LAPTOP}\"\nkey = \"~/.config/timber/signing\"\n"
    ));
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
    policy_file(
        repo,
        &[("site", "web:build")],
        &format!(
            "\n[projections]\nsite = \"file\"\n\n\
             [publish]\nruns = {{ schedule = \"launchd\" }}\n\n\
             [signers.{LAPTOP}]\nssh = \"{key}\"\n\
             kinds = [\"provenance\", \"promotion\"]\n\n\
             [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{LAPTOP}\"] }}]\n"
        ),
    );
    repo.commit("feat: the site");
    repo.push();
    repo.write("web/more.txt", "more");
    let newest = repo.commit("feat: the site grows");
    repo.push();

    let (code, first) = host.timber(repo, &["publish", "--json"]);
    assert_eq!(code, Some(0), "{first}");
    let version = published(&first["publish"]);
    assert_eq!(version["revision"], newest.as_str(), "{first}");
    assert_eq!(version["version"], "0.1.0", "{first}");
    let notes = version["notes"]["text"].as_str().unwrap();
    for change in ["the site", "the site grows"] {
        assert!(
            notes.lines().any(|line| line.contains(change)),
            "{change}: {notes}"
        );
    }
    let beta = |json: &Value| {
        let channels = json["follow"][0]["value"]["channels"].as_array().unwrap();
        let mut beta = channels.iter().filter(|c| c["channel"]["name"] == "beta");
        beta.next().expect("beta is answered").clone()
    };
    assert_eq!(beta(&first)["value"]["promoted"], "moved", "{first}");

    let layout = host.home.join(".local/share/timber/layout");
    let recorded = || host.drive_store(&repo.path).published(None).unwrap();
    let before = (listing(&layout), recorded());
    assert_eq!(before.1.len(), 1);
    let (code, second) = host.timber(repo, &["publish", "--json"]);
    assert_eq!(code, Some(0), "{second}");
    assert_eq!(published(&second["publish"])["index"], version["index"]);
    assert_eq!(beta(&second)["value"]["promoted"], "there", "{second}");
    assert_eq!(
        (listing(&layout), recorded()),
        before,
        "the second start changed the layout or a publish recorded"
    );
}
