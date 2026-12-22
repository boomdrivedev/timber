//! A GitHub Actions job's publish whose store the cloud refuses, end to
//! end: the built binary in a stand-in job, `GITHUB_ACTIONS=true`, the
//! keyless stand-in's token endpoint as the job's, its repository's id
//! `7`, the drive `d1`, and `TIMBER_CLOUD` at a stand-in cloud on the
//! loopback that refuses each trade, at version 2, of the job's identity
//! token for the store's sync token, as it does for a repository no drive
//! of the owner's holds. The publish exits 3 naming `timber_d1` with the
//! cloud's words, before it tags the repository or names anything in its
//! store, and the cloud took one trade, of an identity token asked for its
//! origin (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
//! The binary runs with its home, its configuration and its state in the
//! scratch directory, and none of the `SLUICE_*` or `MOON_*` variables of
//! a gate that may be running these tests.

use crate::keyless::StandIn;
use crate::scratch;

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use scratch::{git_command, moon_workspace, policy_file, Scratch, Task};
use serde_json::{json, Value};

/// The cloud's words where it refuses a trade for a repository that no
/// drive of the owner's holds.
const NO_DRIVE: &str = "No drive of yours holds this repository.";

/// One request the stand-in cloud took: its method, its path, its
/// headers by their lowercase names and its body.
#[derive(Clone, Debug)]
struct Taken {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

/// A stand-in cloud on the loopback that refuses every request 404 as a
/// trade for a repository no drive holds, keeping each one.
struct Cloud {
    address: String,
    taken: Arc<Mutex<Vec<Taken>>>,
}

impl Cloud {
    fn start() -> Cloud {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let taken: Arc<Mutex<Vec<Taken>>> = Arc::default();
        let kept = Arc::clone(&taken);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let kept = Arc::clone(&kept);
                std::thread::spawn(move || {
                    let _ = refuse(stream, &kept);
                });
            }
        });
        Cloud { address, taken }
    }

    fn taken(&self) -> Vec<Taken> {
        self.taken.lock().unwrap().clone()
    }
}

/// One request off `stream`, kept in `taken`, refused 404.
fn refuse(stream: TcpStream, taken: &Mutex<Vec<Taken>>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split(' ');
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    let mut headers = BTreeMap::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            headers.insert(name.trim().to_lowercase(), value.trim().to_string());
        }
    }
    let length: usize = headers
        .get("content-length")
        .and_then(|length| length.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    taken.lock().unwrap().push(Taken {
        method,
        path,
        headers,
        body,
    });
    let text = json!({ "refused": "store", "words": NO_DRIVE }).to_string();
    let mut stream = stream;
    write!(
        stream,
        "HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    )?;
    stream.flush()
}

/// The claims of a JSON web token, its middle part read.
fn claims(token: &str) -> Value {
    let middle = token.split('.').nth(1).expect("a token of three parts");
    serde_json::from_slice(&URL_SAFE_NO_PAD.decode(middle).unwrap()).unwrap()
}

#[test]
fn a_jobs_publish_whose_trade_the_cloud_refuses_exits_3_before_it_tags_or_names_anything() {
    let stand_in = StandIn::start();
    let cloud = Cloud::start();
    let scratch = Scratch::new();
    scratch.named("acme/app");
    let repo = &scratch.repo;
    repo.git(&["config", "branch.main.remote", "origin"]);
    repo.git(&["config", "branch.main.merge", "refs/heads/main"]);
    moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
    policy_file(
        repo,
        &[("site", "web:build")],
        "\n[projections]\nsite = \"file\"\n",
    );
    let (home, config, state) = (
        scratch.path().join("home"),
        scratch.path().join("config"),
        scratch.path().join("state"),
    );
    let bindings = config.join("timber/config.toml");
    fs::create_dir_all(bindings.parent().unwrap()).unwrap();
    fs::write(
        &bindings,
        format!(
            "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
             [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
             [signing]\nsigner = \"main\"\nworkflow = \"github-actions\"\n\n\
             [sigstore]\nroot = \"{}\"\nsigning = \"{}\"\n",
            stand_in.root.display(),
            stand_in.signing.display()
        ),
    )
    .unwrap();
    let landed = repo.commit("feat: a start\n");
    repo.push();
    stand_in.run_on("refs/heads/main", &landed);
    let tags = repo.git(&["tag", "--list"]);

    let mut command = Command::new(env!("CARGO_BIN_EXE_timber"));
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy().to_string();
        if name.starts_with("SLUICE_") || name.starts_with("MOON_") || name.starts_with("TIMBER_") {
            command.env_remove(&name);
        }
    }
    for (name, value) in git_command().get_envs() {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    for (name, value) in stand_in.settings() {
        command.env(name, value);
    }
    let out = command
        .args(["publish", &landed])
        .current_dir(&repo.path)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &config)
        .env("XDG_STATE_HOME", &state)
        .env("GITHUB_ACTIONS", "true")
        .env("GITHUB_REPOSITORY_ID", "7")
        .env("TIMBER_DRIVE", "d1")
        .env("TIMBER_CLOUD", &cloud.address)
        .output()
        .expect("the binary runs");
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(3), "{printed}");
    assert!(printed.contains("timber_d1"), "{printed}");
    assert!(printed.contains(NO_DRIVE), "{printed}");

    assert_eq!(repo.git(&["tag", "--list"]), tags, "the publish tagged");
    let layout: PathBuf = home.join(".local/share/timber/layout");
    assert!(
        !layout.exists(),
        "the publish made its store, which may hold a name"
    );

    let taken = cloud.taken();
    assert_eq!(taken.len(), 1, "{taken:?}");
    let trade = &taken[0];
    assert_eq!(trade.method, "POST");
    assert_eq!(trade.path, "/ci/v2/sync-token");
    let body: Value = serde_json::from_slice(&trade.body).unwrap();
    assert_eq!(body, json!({ "store": "timber_d1" }));
    let bearer = trade.headers["authorization"]
        .strip_prefix("Bearer ")
        .expect("a bearer");
    assert_eq!(claims(bearer)["aud"], json!(cloud.address));
    assert_eq!(stand_in.tokens(), 1, "the job handed more than one token");
}
