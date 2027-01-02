//! The serving process's life as a resident, one test for each part of
//! it, each over a `Host` of temporary directories and `serve_on` or
//! `serve_with` on a port of the test's own, never the core's: its start,
//! the page named and the process started where none answers, over a
//! scratch remote bound to a plain branch landing, its records in the
//! drive's store the process leads; the lock that keeps it one, the
//! built binary's `timber serve` ending where it finds the lock held, and
//! two askers that find none at once served by one process; its
//! idle ending, which lets the lock go; its stay while a layout is
//! served, ending once the layout is removed; and another tool's question
//! about a drive's versions, answered on its socket as `timber status`
//! answers in the checkout, and once an event that the question waits for
//! is recorded by a command; and its end and its place taken: the line of
//! why it ends, a service manager's process that stays up and takes the
//! place of a command's, and a newer command that has an older process end;
//! and two homes on one computer, of which one alone has the address.
//! Each route's answer is a
//! unit of the lib, `src/commands/serve/serving_process.rs`, and the
//! asker's reading of each answer at the address another,
//! `src/commands/serve/host.rs`; the base a served layout is handed is
//! what npm and Cargo read in `npm_served.rs` and `cargo_served.rs`. Runs
//! the binary, so it is in the binary tier.

use std::fs;
use std::future::Future;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::keyless::StandIn;
use crate::own_computer::{self, STUDIO};
use crate::scratch::{free, git_command, Scratch, POLICY_FILE};
use crate::starts;
use git2::{IndexAddOption, Repository, RepositoryInitOptions, Signature};
use serde_json::{json, Value};
use tempfile::TempDir;
use timber_command::commands::serve::drive_store::Leading;
use timber_command::commands::serve::host::{checkout_of, find_or_start, name, Host, SERVING};
use timber_command::commands::serve::{serve_on, serve_with, Binder, Served, Started};
use timber_command::commands::status::page;
use timber_command::profiles::drive_store::drive::client::{Client, Starter};
use timber_command::profiles::drive_store::drive::open;
use timber_command::profiles::drive_store::drive::protocol::{Ask, Asked};
use timber_command::profiles::drive_store::drive::reach::Reaching;
use timber_command::Binding;
use timber_core::{
    artifact_name, place, sync_checkout, CheckoutAsk, History, Layouts, RepositoryName,
};
use timber_fakes::{FakeSharedHistory, FakeSigner, FakeStore, Fakes};
use timber_seams::{
    Artifact, ArtifactMeta, AskedOf, Asker, Audience, Branch, ChannelName, ClaimKind,
    ComponentName, Digest, DriveStore as _, Ecosystem, EcosystemName, IndexMeta, Manifest, Moved,
    NamedSigner, Pinned, Promotion, Publish, Record, Required, RequiredClaim, Revision, Satisfied,
    Seam, SeamResult, Signer, SignerId, Source, Store, StoreSync, Version,
};
use weir_resident::run::Why;

const MAIN: &str = "main";

/// The host the tests serve: a state directory, a bindings file, a home
/// and a data directory, all in `dir`.
fn host_in(dir: &Path) -> Host {
    Host {
        state: dir.join("state/timber"),
        config: dir.join("config/timber/config.toml"),
        home: Some(dir.join("home")),
        data: Some(dir.join("data")),
        cloud: None,
    }
}

/// A host of a temporary directory of its own, holding nothing.
struct Bare {
    dir: TempDir,
    host: Host,
}

impl Bare {
    fn new() -> Bare {
        let dir = TempDir::new().unwrap();
        let host = host_in(dir.path());
        Bare { dir, host }
    }

    /// The built binary's `timber serve` over this host, its home and
    /// its configuration, data and state directories this host's, once
    /// it ends. It is waited for up to a limit that no load of the host
    /// reaches, and stopped and failed at that limit alone.
    fn serve(&self) -> std::process::Output {
        let dir = self.dir.path();
        let mut serve = Command::new(crate::program::timber())
            .arg("serve")
            .env("HOME", dir.join("home"))
            .env("XDG_CONFIG_HOME", dir.join("config"))
            .env("XDG_DATA_HOME", dir.join("data"))
            .env("XDG_STATE_HOME", dir.join("state"))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary runs");
        let limit = Instant::now() + Duration::from_secs(60);
        while serve.try_wait().unwrap().is_none() {
            if Instant::now() > limit {
                serve.kill().unwrap();
                let _ = serve.wait();
                panic!("timber serve did not end");
            }
            thread::sleep(Duration::from_millis(50));
        }
        serve.wait_with_output().unwrap()
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// How long a test waits for the process to say something, so that a fault
/// fails and holds nothing.
const READ: Duration = Duration::from_secs(20);

/// A connection to the process on `host`'s socket, whose reads wait [`READ`].
fn on_socket(host: &Host) -> std::io::Result<UnixStream> {
    let stream = UnixStream::connect(host.state.join("drive-store.sock"))?;
    stream.set_read_timeout(Some(READ))?;
    Ok(stream)
}

/// `GET` of `path` asked at `address`: the status and the body.
fn get(address: SocketAddr, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(READ)).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answered = String::new();
    stream.read_to_string(&mut answered).unwrap();
    let (head, body) = answered.split_once("\r\n\r\n").expect("a head and a body");
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("a status");
    (status, body.to_string())
}

fn json(address: SocketAddr, path: &str) -> (u16, Value) {
    let (status, body) = get(address, path);
    (
        status,
        serde_json::from_str(&body).expect("a JSON document"),
    )
}

/// `serve_on` over `host` at a port of the test's own, in a thread, once
/// it answers: its address and the thread.
fn serving(host: &Host, idle: Duration) -> (SocketAddr, JoinHandle<SeamResult<Served>>) {
    let address = free();
    let host = host.clone();
    let server = thread::spawn(move || serve_on(address, &host, idle, &Started::default()));
    find_or_start(address, || Ok(())).expect("the process answers");
    (address, server)
}

// Requirement: The first asker that finds none starts it, and one lock
// keeps it one

/// The policy the scratch remote lands: `beta`, and `stable` bound to it.
const POLICY: &str = "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
                      [channels.beta]\nrequire = []\n\n[channels.stable]\npromotes_from = \"beta\"\n\
                      require = []\n";

#[test]
fn the_page_is_named_and_the_process_started_where_none_answers() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    repo.write(POLICY_FILE, POLICY);
    repo.commit("feat: the channels");
    repo.push();
    let host = host_in(&scratch.path());
    fs::create_dir_all(host.config.parent().unwrap()).unwrap();
    fs::write(
        &host.config,
        "[landing]\nbranch = { remote = \"origin\" }\n",
    )
    .unwrap();
    scratch.named("o/r");
    let address = free();
    let started = host.clone();
    let answered = page(
        &repo.path,
        &host,
        &timber_command::profiles::drive_store::drive::open::local(),
        address,
        &Reaching::new(
            &host.state,
            Arc::new(move || {
                let started = started.clone();
                thread::spawn(move || {
                    serve_on(
                        address,
                        &started,
                        Duration::from_secs(60),
                        &Started::default(),
                    )
                });
                Ok(())
            }),
        ),
    );
    assert_eq!(answered, Ok(format!("http://{address}/o/r/status")));
    let named = RepositoryName {
        owner: "o".into(),
        name: "r".into(),
    };
    assert_eq!(checkout_of(&host, &named), Ok(repo.path.clone()));
    let (status, served) = json(address, "/o/r/status.json");
    assert_eq!(status, 200, "{served}");
    assert_eq!(
        served["value"]["channels"]["answer"], "ok",
        "the landing and drive store answer through the rewritten remote: {served}"
    );

    // Asked again, the process answers and nothing is started.
    let again = page(
        &repo.path,
        &host,
        &timber_command::profiles::drive_store::drive::open::local(),
        address,
        &Reaching::new(&host.state, Arc::new(|| panic!("started a second"))),
    );
    assert_eq!(again, Ok(format!("http://{address}/o/r/status")));
}

#[test]
fn a_second_serve_with_the_lock_held_returns_at_once_saying_the_first_answers() {
    let bare = Bare::new();
    let (address, _) = serving(&bare.host, Duration::from_secs(60));
    let second = bare.serve();
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    assert_eq!(
        String::from_utf8_lossy(&second.stdout),
        format!(
            "the host's timber serve answers at http://{}\n",
            timber_command::commands::serve::address()
        )
    );
    let (status, named) = json(address, "/serving.json");
    assert_eq!(status, 200);
    assert_eq!(named["pid"], std::process::id(), "the first answers");
}

/// Two askers that find none at once each start one, and one process
/// serves both: the other start finds the host's lock held and ends
/// (one-serving-process-answers-a-host).
#[test]
fn two_askers_that_find_none_each_start_one_and_one_serves_both() {
    let bare = Bare::new();
    let address = free();
    // Each start waits for the other, so both askers find none.
    let starts = Arc::new((Mutex::new(0usize), Condvar::new()));
    let ended = Arc::new(Mutex::new(Vec::new()));
    let askers: Vec<_> = (0..2)
        .map(|_| {
            let (host, starts, ended) = (bare.host.clone(), starts.clone(), ended.clone());
            thread::spawn(move || {
                find_or_start(address, move || {
                    let (count, both) = &*starts;
                    let mut count = count.lock().unwrap();
                    *count += 1;
                    both.notify_all();
                    let _ = both
                        .wait_timeout_while(count, Duration::from_secs(5), |c| *c < 2)
                        .unwrap();
                    thread::spawn(move || {
                        let served =
                            serve_on(address, &host, Duration::from_secs(1), &Started::default());
                        ended.lock().unwrap().push(served);
                    });
                    Ok(())
                })
            })
        })
        .collect();
    let found: Vec<_> = askers
        .into_iter()
        .map(|asker| asker.join().unwrap().expect("each asker found one"))
        .collect();
    assert_eq!(*starts.0.lock().unwrap(), 2, "both askers started one");
    assert_eq!(found[0].pid, found[1].pid);
    let deadline = Instant::now() + Duration::from_secs(10);
    while ended.lock().unwrap().len() < 2 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    let mut ended = ended.lock().unwrap().clone();
    ended.sort_by_key(|e| format!("{e:?}"));
    assert_eq!(
        ended,
        [Ok(Served::Held { cannot_end: false }), Ok(Served::Idle)]
    );
}

#[test]
fn an_idle_process_ends_and_lets_the_lock_go() {
    let bare = Bare::new();
    let (address, server) = serving(&bare.host, Duration::from_secs(1));
    let asked = Instant::now();
    assert_eq!(get(address, "/serving.json").0, 200);
    assert_eq!(server.join().unwrap(), Ok(Served::Idle));
    assert!(asked.elapsed() >= Duration::from_secs(1));
    // Let go even where a git another test spawned at that moment holds
    // a copy of the lock's descriptor until it runs.
    let lock = fs::File::open(bare.host.state.join(SERVING)).unwrap();
    lock.try_lock().expect("the lock was let go");
    drop(lock);

    // The next asker starts one again.
    let again = free();
    let host = bare.host.clone();
    let found = find_or_start(again, move || {
        thread::spawn(move || serve_on(again, &host, Duration::from_secs(1), &Started::default()));
        Ok(())
    });
    assert_eq!(found.map(|s| s.pid), Ok(std::process::id()));
}

// Requirement: The process serves each served layout under its
// repository's path, and stays while one is served

const ECO: &str = "eco";

fn eco() -> Ecosystem {
    Ecosystem::new(ECO)
}

/// The signer whose move of a channel the consumer's policy for layouts
/// counts.
const PROMOTER: &str = "ci";

/// `pkg 1.2.0` published to `store` with its index named where a pin
/// resolves, and the promotion of `beta` to it by [`PROMOTER`] attached
/// to the index, as a move of the channel attaches it: made in a run of
/// main's workflow on `main` at the version's revision, its artifact
/// carrying [`PROMOTER`]'s provenance made in the same run, a move each
/// apply counts (a-given-layout-admits-what-a-counted-move-reached).
fn publish(store: &FakeStore) {
    let version = Version::new("1.2.0");
    let meta = ArtifactMeta::new(eco(), EcosystemName::new("pkg"), version.clone()).unwrap();
    let layer = store.put_bytes(b"pkg 1.2.0").unwrap();
    let artifact = Artifact {
        digest: store
            .put_artifact(&Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer.digest],
            })
            .unwrap()
            .digest,
        meta,
    };
    let built_on = artifact.digest.clone();
    let index = IndexMeta::new(ComponentName::new("pkg"), version.clone(), vec![artifact]).unwrap();
    let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
    let name = artifact_name(&eco(), &EcosystemName::new("pkg"), &version);
    store.name(&name, &index, None).unwrap();
    let promoter = SignerId::new(PROMOTER);
    let signer = FakeSigner::new();
    signer.hold(&promoter);
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        component: ComponentName::new("pkg"),
        to: Moved {
            version,
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asker: Asker::Ci,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: Revision::new("p1b11s4"),
            claims: vec![],
        },
        at: 1_793_000_000,
    };
    let claim = promotion.claim(Revision::new("p1b11s4"));
    let ran = timber_seams::Ran {
        branch: Some(Branch::new("main")),
        revision: Revision::new("p1b11s4"),
    };
    let forged = |envelope| FakeSigner::forge_run(&envelope, Some(&ran));
    store
        .attach(&index, &forged(signer.sign(&claim, &promoter).unwrap()))
        .unwrap();
    let built = timber_seams::Claim {
        subject: built_on.clone(),
        kind: ClaimKind::Provenance,
        revision: Revision::new("p1b11s4"),
        build: None,
        body: serde_json::json!({ "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(&ran.revision)] } }),
    };
    store
        .attach(&built_on, &forged(signer.sign(&built, &promoter).unwrap()))
        .unwrap();
}

/// A checkout of `agentplot/consumer` made in the test's own process and
/// named to a host of its own, its layout of the ecosystem synced over
/// fakes from a lockfile pinning `pkg 1.2.0`, which a move of `beta`
/// reached, as its policy for layouts requires.
struct Consumer {
    _dir: TempDir,
    host: Host,
    tree: PathBuf,
}

impl Consumer {
    fn new() -> Consumer {
        let dir = TempDir::new().unwrap();
        let host = host_in(dir.path());
        let repo = dir.path().join("consumer");
        let git =
            Repository::init_opts(&repo, RepositoryInitOptions::new().initial_head(MAIN)).unwrap();
        fs::write(repo.join("README"), "the consumer").unwrap();
        let mut index = git.index().unwrap();
        index
            .add_all(["README"], IndexAddOption::DEFAULT, None)
            .unwrap();
        let tree = git.find_tree(index.write_tree().unwrap()).unwrap();
        let author = Signature::now("A. Uthor", "author@example.com").unwrap();
        let head = git
            .commit(
                Some("HEAD"),
                &author,
                &author,
                "feat: the consumer\n",
                &tree,
                &[],
            )
            .unwrap();
        let head = Revision::new(head.to_string());
        let repository = RepositoryName {
            owner: "agentplot".into(),
            name: "consumer".into(),
        };
        name(
            &host,
            &repository,
            &repo,
            &timber_command::profiles::drive_store::drive::open::local(),
        )
        .unwrap();

        let mut fakes = Fakes::new();
        let projection = fakes.projection(&eco());
        let main = Branch::new(MAIN);
        fakes.landing.land(&main, &head);
        fakes.policy.require_at(
            &head,
            Audience::Layout,
            Required::Layout {
                claims: vec![RequiredClaim {
                    kind: ClaimKind::Promotion,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![NamedSigner {
                        id: SignerId::new(PROMOTER),
                        verified_by: "ci's key".into(),
                        kinds: vec![ClaimKind::Promotion],
                        checks: vec![],
                        root: None,
                        installations: None,
                        machines: None,
                    }],
                    asked_of: AskedOf::Every,
                }],
                given: false,
                signers: vec![],
            },
        );
        publish(&fakes.store);
        let history = History::reaching(
            &repo,
            Arc::new(FakeSharedHistory),
            Arc::new(timber_fakes::FakeTreeMerge::default()),
        )
        .unwrap();
        let tree = history.workdir().unwrap();
        projection.lockfile(
            &tree.display().to_string(),
            &[Pinned {
                name: EcosystemName::new("pkg"),
                version: Version::new("1.2.0"),
            }],
        );
        let synced = sync_checkout(
            &fakes.seams(),
            &history,
            &Layouts::at(&history),
            &CheckoutAsk {
                branch: main,
                revision: head,
                tree: tree.clone(),
                when: now(),
                trusted: vec![],
                repository: Ok(repository),
                upstreams: Default::default(),
                fetcher: None,
            },
        )
        .unwrap();
        assert!(
            matches!(synced.served.get(&eco()), Some(Ok(_))),
            "{synced:?}"
        );
        Consumer {
            _dir: dir,
            host,
            tree,
        }
    }

    /// The layout rendered: its place made, as a projection that writes
    /// files makes it, beside the record the sync wrote.
    fn rendered(&self) -> PathBuf {
        let at = place(&self.tree, &eco());
        fs::create_dir_all(&at).unwrap();
        at
    }
}

/// `seams` as the one binding a checkout is bound to.
fn binding(seams: timber_seams::Seams) -> Binding {
    Binding {
        state: None,
        drive: timber_command::profiles::drive_store::drive::open::local(),
        seams,
        store: Source::new(Seam::Store, "fake"),
        signer: None,
        trust: vec![],
        upstreams: Default::default(),
        landing_remote: None,
        landing_profile: None,
        shared: Arc::new(FakeSharedHistory),
        merges: Arc::new(timber_fakes::FakeTreeMerge::default()),
    }
}

/// A binding over fakes made anew on each call, on any thread: the
/// ecosystem's fake projection, serving.
fn fresh() -> Binder {
    Arc::new(move |_, _| {
        let mut fakes = Fakes::new();
        fakes.projection(&eco());
        Ok(binding(fakes.seams()))
    })
}

/// An idle of moments, which the test waits out several times over.
const MOMENTS: Duration = Duration::from_millis(200);

/// `serve_with` over `host` at a port of the test's own, each checkout
/// bound by `bind`, in a thread, once it answers. A process that serves
/// no layout ends `MOMENTS` after it was last asked, sooner than a loaded
/// host may wake an asker that polls every 100 ms; so a test that asks
/// the process renders a served layout first.
fn serving_with(host: &Host, bind: Binder) -> (SocketAddr, JoinHandle<SeamResult<Served>>) {
    let address = free();
    let host = host.clone();
    let server =
        thread::spawn(move || serve_with(address, &host, MOMENTS, &Started::default(), bind));
    find_or_start(address, || Ok(())).expect("the process answers");
    (address, server)
}

/// The process's answer once it ends within a few seconds.
fn ends(server: JoinHandle<SeamResult<Served>>) -> SeamResult<Served> {
    let asked = Instant::now();
    while !server.is_finished() {
        assert!(
            asked.elapsed() < Duration::from_secs(5),
            "the process did not end"
        );
        thread::sleep(Duration::from_millis(10));
    }
    server.join().unwrap()
}

/// A process stays past its idle time while a layout is served, the one
/// process answering each request, and ends at its next idle once the
/// layout is removed, letting the lock go.
#[test]
fn a_process_stays_while_a_layout_is_served_and_ends_once_it_is_removed() {
    let consumer = Consumer::new();
    let at = consumer.rendered();
    let (address, server) = serving_with(&consumer.host, fresh());
    let (_, first) = json(address, "/serving.json");
    thread::sleep(MOMENTS * 5);
    assert!(
        !server.is_finished(),
        "the process ended while a layout is served"
    );
    let (status, body) = get(address, "/agentplot/consumer/eco/pkg/1.2.0");
    assert_eq!(status, 200, "{body}");
    let (_, again) = json(address, "/serving.json");
    assert_eq!(again["pid"], first["pid"]);
    assert!(!server.is_finished());

    fs::remove_dir_all(&at).unwrap();
    assert_eq!(ends(server), Ok(Served::Idle));
    let lock = fs::File::open(consumer.host.state.join(SERVING)).unwrap();
    lock.try_lock().expect("the lock was let go");
}

// Requirement: Another tool on the host asks for a drive's versions

/// The identity main's CI job signs as, by its workflow identity.
const JOB: &str = "main";

/// A repository that a host's commands publish from the drive `local`,
/// every file of theirs in the scratch directory.
struct Publishing {
    scratch: Scratch,
    stand_in: StandIn,
    host: Host,
}

impl Publishing {
    fn new() -> Publishing {
        let scratch = Scratch::new();
        scratch.named("acme/app");
        let repo = &scratch.repo;
        repo.write(
            POLICY_FILE,
            &format!(
                "[signers.{JOB}]\nworkflow = \"{}\"\n\
                 kinds = [\"provenance\", \"promotion\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{JOB}\"] }}]\n",
                StandIn::identity_on("refs/heads/main")
            ),
        );
        let stand_in = StandIn::start();
        let host = host_in(&scratch.path());
        fs::create_dir_all(host.config.parent().unwrap()).unwrap();
        fs::write(
            &host.config,
            format!(
                "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
                 [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{JOB}\"\nworkflow = \"github-actions\"\n\n\
                 [sigstore]\nroot = \"{}\"\nsigning = \"{}\"\n",
                stand_in.root.display(),
                stand_in.signing.display()
            ),
        )
        .unwrap();
        Publishing {
            scratch,
            stand_in,
            host,
        }
    }

    /// The value the built binary answers `args` with in the repository.
    fn timber(&self, args: &[&str]) -> Value {
        self.timber_whole(args)["value"].clone()
    }

    /// The whole document the built binary answers `args` with there.
    fn timber_whole(&self, args: &[&str]) -> Value {
        let dir = self.scratch.path();
        let mut command = Command::new(crate::program::timber());
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if text.starts_with("SLUICE_") || text.starts_with("MOON_") {
                command.env_remove(&name);
            }
        }
        for (name, value) in git_command().get_envs() {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let out = command
            .args(args)
            .arg("--json")
            .current_dir(&self.scratch.repo.path)
            .envs(self.stand_in.settings())
            .env("HOME", dir.join("home"))
            .env("XDG_CONFIG_HOME", dir.join("config"))
            .env("XDG_DATA_HOME", dir.join("data"))
            .env("XDG_STATE_HOME", dir.join("state"))
            .output()
            .expect("the binary runs");
        let said = String::from_utf8_lossy(&out.stderr);
        let answer: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("timber {args:?} printed no JSON document ({e}): {said}"));
        assert_eq!(answer["answer"], "ok", "timber {args:?}: {answer}");
        answer
    }

    /// A commit of `message` landed and published: its version.
    fn publishes(&self, message: &str) -> String {
        let repo = &self.scratch.repo;
        repo.write("app.txt", message);
        let landed = repo.commit(message);
        repo.push();
        self.stand_in.run_on("refs/heads/main", &landed);
        let published = self.timber(&["publish", &landed]);
        let version = &published["components"][0]["value"]["version"];
        version.as_str().expect("a version").to_string()
    }

    /// The number of the last event of the drive's store, which no process
    /// leads: read by a lead of this test's own, ended before it returns.
    fn last_event(&self) -> u64 {
        let leading = Leading::new(&self.host.state, None).unwrap();
        let held = |event: &u64| leading.wait(&open::local(), *event, Instant::now()).is_ok();
        (1..).take_while(held).last().expect("the store has events")
    }
}

/// The answer on the next line of `lines`.
fn answered(lines: &mut BufReader<UnixStream>) -> Value {
    let mut line = String::new();
    lines.read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap_or_else(|e| panic!("no answer ({e}): {line:?}"))
}

#[test]
fn another_tool_asks_a_drives_versions_on_the_socket() {
    let publishing = Publishing::new();
    let version = publishing.publishes("feat: the first thing");
    publishing.timber(&["follow", &version]);
    let event = publishing.last_event();
    serving(&publishing.host, Duration::from_secs(60));
    let status = publishing.timber(&["status"]);
    // The checkout named to the host, as `timber status --page` names it,
    // which would ask at the host's one address.
    let app = RepositoryName {
        owner: "acme".into(),
        name: "app".into(),
    };
    let checkout = &publishing.scratch.repo.path;
    name(&publishing.host, &app, checkout, &open::local()).unwrap();

    let mut asker = on_socket(&publishing.host).unwrap();
    let mut lines = BufReader::new(asker.try_clone().unwrap());
    let hello = answered(&mut lines);
    // This test's own process serves, which no program gave its build.
    assert_eq!(
        hello,
        json!({
            "hello": "timber",
            "protocol": 19,
            "version": "",
            "managed": false,
            "tree": "unknown",
            "built_by": "unknown",
        })
    );

    let question = |event: u64| json!({ "question": "versions", "drive": "local", "event": event });
    writeln!(asker, "{}", question(event)).unwrap();
    let answer = answered(&mut lines);
    assert_eq!(answer["answer"], "ok", "{answer}");
    assert_eq!(answer["value"]["drive"], "local", "{answer}");
    let entry = &answer["value"]["repositories"][0];
    assert_eq!(
        entry["repository"],
        json!({ "owner": "acme", "name": "app" })
    );
    let beta = &status["channels"]["value"]["channels"][0];
    assert_eq!(beta["channel"]["name"], "beta", "{status}");
    let moved = &beta["at"]["value"]["head"];
    assert_eq!(moved["to"]["version"], json!(version), "{status}");
    assert!(moved["moved_at"].is_string(), "{status}");
    assert_eq!(
        entry["channels"],
        json!([{
            "component": moved["component"],
            "channel": "beta",
            "head": { "answer": "ok", "value": {
                "version": moved["to"]["version"],
                "index": moved["to"]["index"],
                "moved_at": moved["moved_at"],
            } },
        }]),
        "{answer}"
    );
    let shown = &status["published"]["value"]["components"][0]["versions"][0];
    let notes = shown["notes"]["value"].as_str().expect("status's notes");
    assert!(notes.contains("The first thing"), "{notes}");
    assert_eq!(
        entry["versions"],
        json!([{
            "component": shown["component"],
            "version": shown["version"],
            "index": shown["index"],
            "tag": shown["tag"],
            "moves": [{ "channel": "beta", "moved_at": moved["moved_at"] }],
            "notes": shown["notes"],
            "breaking": { "answer": "ok", "value": false },
            "runs": shown["runs"],
        }]),
        "{answer}"
    );

    // The event after the last is not there, so the question waits, and the
    // publish of a second version, by a command, answers it.
    writeln!(asker, "{}", question(event + 1)).unwrap();
    asker.set_nonblocking(true).unwrap();
    let early = lines.fill_buf().map(<[u8]>::to_vec);
    assert_eq!(early.unwrap_err().kind(), ErrorKind::WouldBlock);
    asker.set_nonblocking(false).unwrap();
    let second = publishing.publishes("feat!: the second thing");
    let answer = answered(&mut lines);
    assert_eq!(answer["answer"], "ok", "{answer}");
    let versions = &answer["value"]["repositories"][0]["versions"];
    assert_eq!(versions[1]["version"], json!(second), "{answer}");
    let breaking = [0, 1].map(|at| versions[at]["breaking"].clone());
    assert_eq!(
        breaking,
        [false, true].map(|said| json!({ "answer": "ok", "value": said })),
        "{answer}"
    );
}

// Requirement: A process that a service manager started stays up

/// A process of `version`, which a service manager started where it is
/// `managed`.
fn of(version: &str, managed: bool) -> Started {
    Started {
        version: version.into(),
        managed,
        ..Started::default()
    }
}

/// `started` over `host` at a port of the test's own, in a thread, once it
/// answers, which it does within five seconds.
fn starting(
    host: &Host,
    started: Started,
    idle: Duration,
    bind: Binder,
) -> (SocketAddr, JoinHandle<SeamResult<Served>>) {
    let address = free();
    let host = host.clone();
    let server = thread::spawn(move || serve_with(address, &host, idle, &started, bind));
    find_or_start(address, || Ok(())).expect("the process answers");
    (address, server)
}

/// An idle time that no test reaches.
const LONG: Duration = Duration::from_secs(600);

/// The first line of the process on `host`'s socket.
fn hello(host: &Host) -> Option<Value> {
    let asker = on_socket(host).ok()?;
    let mut line = String::new();
    BufReader::new(asker).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}

/// The process on `host`'s socket asked to end by a command of `version`:
/// the drives whose events wait.
fn asked_to_end(host: &Host, version: &str) -> Value {
    let mut asker = on_socket(host).unwrap();
    let mut lines = BufReader::new(asker.try_clone().unwrap());
    answered(&mut lines);
    writeln!(asker, "{}", json!({ "take_over": { "version": version } })).unwrap();
    let answer = answered(&mut lines);
    assert!(answer["answer"]["Ok"].is_object(), "{answer}");
    answer["answer"]["Ok"]["waiting"].clone()
}

/// The last line of `host`'s log, without its moment.
fn last_line(host: &Host) -> String {
    let log = fs::read_to_string(host.state.join("serve.log")).unwrap();
    let last = log.lines().last().expect("the log has a line");
    last.split_once(' ').unwrap().1.to_string()
}

fn assert_let_go(host: &Host) {
    let lock = fs::File::open(host.state.join(SERVING)).unwrap();
    lock.try_lock().expect("the lock was let go");
}

/// Waits until `is` holds.
fn until(what: &str, is: impl Fn() -> bool) {
    let asked = Instant::now();
    while !is() {
        assert!(asked.elapsed() < Duration::from_secs(30), "{what}");
        thread::sleep(Duration::from_millis(10));
    }
}

/// The process's answer once it ends.
fn ended(server: JoinHandle<SeamResult<Served>>) -> SeamResult<Served> {
    until("the process did not end", || server.is_finished());
    server.join().unwrap()
}

#[test]
fn a_process_ends_idle_and_one_a_service_manager_started_does_not() {
    let bare = Bare::new();
    // Asked nothing, since it may end before a loaded host wakes an asker.
    let idle = serve_on(free(), &bare.host, MOMENTS, &of("0.51.0", false));
    assert_eq!(idle, Ok(Served::Idle));
    assert_eq!(last_line(&bare.host), "timber serve: ends: idle for 0s");

    let (address, server) = starting(&bare.host, of("0.51.0", true), MOMENTS, fresh());
    thread::sleep(MOMENTS * 5);
    assert!(!server.is_finished(), "a managed process ended idle");
    assert_eq!(get(address, "/serving.json").0, 200);
    let said = json!({
        "hello": "timber",
        "protocol": 19,
        "version": "0.51.0",
        "managed": true,
        "tree": "unknown",
        "built_by": "unknown",
    });
    assert_eq!(hello(&bare.host), Some(said));
    assert_eq!(asked_to_end(&bare.host, "0.52.0"), json!([]));
    assert!(matches!(ended(server), Ok(Served::Ended(Why::TakeOver(_)))));
    assert_eq!(
        last_line(&bare.host),
        "timber serve: ends: 0.52.0 takes over"
    );
    assert_let_go(&bare.host);
}

// Requirement: The process writes why it ends

#[test]
fn an_address_that_cannot_be_bound_leaves_its_line() {
    let bare = Bare::new();
    // An address that is no computer's, so no process holds it either.
    let address: SocketAddr = "192.0.2.1:7499".parse().unwrap();
    let answer = serve_on(address, &bare.host, LONG, &of("0.51.0", false));
    assert!(
        matches!(answer, Err(timber_seams::SeamError::Unreadable(_))),
        "{answer:?}"
    );
    let line = last_line(&bare.host);
    assert!(line.starts_with("timber serve: ends: error: "), "{line}");
    assert!(line.contains(&address.to_string()), "{line}");
    assert!(!bare.host.state.join("resident/run").exists());
    assert_let_go(&bare.host);
}

// Requirement: A taken address stops no command

/// A process of `host` at `address`, which another holds, in a thread, once
/// it answers on its socket.
fn beside(address: SocketAddr, host: &Host) -> JoinHandle<SeamResult<Served>> {
    let of_host = host.clone();
    let server = thread::spawn(move || serve_on(address, &of_host, LONG, &of("0.51.0", true)));
    until("the process does not answer on its socket", || {
        assert!(!server.is_finished(), "the process ended");
        hello(host).is_some()
    });
    server
}

/// Who holds the address, as the process of `host` says.
fn taken_by(host: &Host) -> Option<Value> {
    hello(host).and_then(|hello| hello.get("address_taken").cloned())
}

/// A checkout of `acme/app` in `bare`, whose landing's remote names it.
fn checkout_in(bare: &Bare) -> PathBuf {
    let checkout = bare.dir.path().join("app");
    let repository = Repository::init(&checkout).unwrap();
    let remote = "https://example.com/acme/app.git";
    repository.remote("origin", remote).unwrap();
    fs::create_dir_all(bare.host.config.parent().unwrap()).unwrap();
    let landing = "[landing]\nbranch = { remote = \"origin\" }\n";
    fs::write(&bare.host.config, landing).unwrap();
    checkout
}

/// `timber status --page` in `checkout` on `host`, at `address`, by a
/// command that starts no process.
fn page_at(host: &Host, checkout: &Path, address: SocketAddr) -> SeamResult<String> {
    let reaching = Reaching::new(&host.state, none_started()).of_version("0.51.0");
    page(checkout, host, &open::local(), address, &reaching)
}

/// What a command that needs the address says where another holds it.
fn refused_page(host: &Host, checkout: &Path, address: SocketAddr) -> String {
    match page_at(host, checkout, address) {
        Err(timber_seams::SeamError::Unreadable(u)) => {
            assert!(u.what.contains(&address.to_string()), "{u:?}");
            u.said.expect("it says who holds the address")
        }
        other => panic!("the page was answered {other:?}"),
    }
}

#[test]
fn a_second_home_publishes_and_takes_the_address_once_the_first_ends() {
    let first = Bare::new();
    let (address, holder) = starting(&first.host, of("0.51.0", true), LONG, fresh());
    let second = Publishing::new();
    let server = beside(address, &second.host);
    assert_eq!(taken_by(&second.host), Some(json!("timber")));
    assert_eq!(taken_by(&first.host), None);

    // A publish and a status by the binary, over the second's own socket.
    let version = second.publishes("feat: the app");
    let status = second.timber_whole(&["status"]);
    assert!(status.to_string().contains(&version), "{status}");
    let warnings = status["warnings"].as_array().expect("a warning");
    assert_eq!(warnings.len(), 1, "{status}");
    let warning = warnings[0].as_str().unwrap();
    assert!(warning.contains("another user or home"), "{warning}");
    let published = second.timber_whole(&["verify", &version]);
    assert!(!published.to_string().contains("another user or home"));

    // A command that needs the address says who holds it.
    let checkout = &second.scratch.repo.path;
    let said = refused_page(&second.host, checkout, address);
    assert!(said.contains("another user or home"), "{said}");

    // The first is untouched, and once it ends the second answers there, by
    // the same process.
    assert!(!holder.is_finished());
    assert_eq!(asked_to_end(&first.host, "9.0.0"), json!([]));
    assert!(matches!(ended(holder), Ok(Served::Ended(_))));
    until("the second did not take the address", || {
        taken_by(&second.host).is_none()
    });
    let answered = page_at(&second.host, checkout, address);
    assert_eq!(answered, Ok(format!("http://{address}/acme/app/status")));
    assert_eq!(json(address, "/acme/app/status.json").0, 200);
    let status = second.timber_whole(&["status"]);
    assert_eq!(status.get("warnings"), None, "{status}");
    assert_eq!(asked_to_end(&second.host, "9.0.0"), json!([]));
    assert!(matches!(ended(server), Ok(Served::Ended(_))));
}

/// An address in front of the process at `server`, which answers there as that
/// process does; and how many connections came to it.
fn counted(server: SocketAddr) -> (SocketAddr, Arc<AtomicUsize>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let came = Arc::clone(&count);
    thread::spawn(move || {
        for asker in listener.incoming() {
            came.fetch_add(1, Ordering::SeqCst);
            let asker = asker.unwrap();
            let process = TcpStream::connect(server).unwrap();
            for (from, to) in [(&asker, &process), (&process, &asker)] {
                let (mut from, mut to) = (from.try_clone().unwrap(), to.try_clone().unwrap());
                // Either end may close first, which ends its direction alone.
                thread::spawn(move || {
                    let _ = std::io::copy(&mut from, &mut to);
                    let _ = to.shutdown(std::net::Shutdown::Write);
                });
            }
        }
    });
    (address, count)
}

/// A launch hands on a start in a home whose process has not the address. The
/// deploy reads its version and records its begin and its end over its own
/// home's socket, and the process of the other home hears nothing of it.
#[test]
fn a_deploy_of_a_second_home_records_its_run_and_asks_the_first_nothing() {
    let first = Bare::new();
    let (its, holder) = starting(&first.host, of("0.51.0", true), LONG, fresh());
    let (address, came) = counted(its);

    let second = own_computer::Host::new();
    second.signs_as(STUDIO);
    second.deploys_at_the_revision();
    let root = second.scratch.path();
    let host = host_in(&root);
    let server = beside(address, &host);
    assert_eq!(taken_by(&host), Some(json!("timber")));
    let looked = came.load(Ordering::SeqCst);
    assert!(looked > 0, "the second never looked who has the address");

    let (version, index) = second.published(&second.land("feat: the site"));
    let (code, followed) = second.timber(&["follow", &version]);
    assert_eq!(code, Some(0), "{followed}");
    let store = starts::store(&host.state, None, &second.scratch.repo.path);
    let start = starts::started(&store, "repository", "production");
    let file = root.join("launch.json");
    let params = json!({
        "drive": "local",
        "component": "repository",
        "installation": "production",
        "start": start,
    });
    fs::write(&file, params.to_string()).unwrap();
    let (code, applied) = second.timber(&["apply", "--yes", "--params", file.to_str().unwrap()]);

    assert_eq!(code, Some(0), "{applied}");
    assert_eq!(applied["start"], start.as_str(), "{applied}");
    assert_eq!(applied["value"]["applied"], true, "{applied}");
    assert_eq!(second.runs(), index);
    let events = store.apply_events(None).unwrap().events;
    let begins: Vec<_> = events
        .iter()
        .filter(|event| event.name == "v1.ApplyJobStarted")
        .collect();
    assert_eq!(begins.len(), 1, "{events:?}");
    assert_eq!(begins[0].args["start"], start.as_str(), "{begins:?}");
    let ends = starts::ends(&store, "repository", "production");
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(ends[0]["start"], start.as_str(), "{ends:?}");
    assert_eq!(ends[0]["run"], begins[0].args["run"], "{ends:?}");
    assert_eq!(ends[0]["answer"]["type"], "converged", "{ends:?}");

    // The second's process led the store throughout, still without the address.
    assert_eq!(taken_by(&host), Some(json!("timber")));
    assert_eq!(came.load(Ordering::SeqCst), looked);
    assert!(!first.host.state.join("stores/timber_local").exists());
    drop(store);
    assert_eq!(asked_to_end(&host, "9.0.0"), json!([]));
    assert!(matches!(ended(server), Ok(Served::Ended(_))));
    assert_eq!(asked_to_end(&first.host, "9.0.0"), json!([]));
    assert!(matches!(ended(holder), Ok(Served::Ended(_))));
}

#[test]
fn an_address_that_another_program_holds_is_left_to_it_and_said() {
    // On one address and on each of the computer's, which macOS would let
    // another program bind over.
    for held in ["127.0.0.1", "0.0.0.0"] {
        let address = free();
        let program = std::net::TcpListener::bind((held, address.port())).unwrap();
        program.set_nonblocking(true).unwrap();
        let bare = Bare::new();
        let checkout = checkout_in(&bare);
        let server = beside(address, &bare.host);
        assert_eq!(taken_by(&bare.host), Some(json!("program")), "{held}");
        let said = refused_page(&bare.host, &checkout, address);
        assert!(said.starts_with("Another program"), "{said}");

        // Past a few of its tries, the program still has each connection.
        thread::sleep(Duration::from_secs(3));
        assert_eq!(taken_by(&bare.host), Some(json!("program")), "{held}");
        while program.accept().is_ok() {}
        let _asker = TcpStream::connect(address).unwrap();
        until("the program lost its address", || program.accept().is_ok());
        assert!(!server.is_finished());
        assert_eq!(asked_to_end(&bare.host, "9.0.0"), json!([]));
        assert!(matches!(ended(server), Ok(Served::Ended(_))));
    }
}

#[test]
fn another_homes_timber_at_the_address_is_not_taken_for_ones_own() {
    let first = Bare::new();
    let (address, holder) = starting(&first.host, of("0.51.0", true), LONG, fresh());
    let second = Bare::new();
    let checkout = checkout_in(&second);
    let said = refused_page(&second.host, &checkout, address);
    assert!(said.contains("another user or home"), "{said}");
    assert_eq!(asked_to_end(&first.host, "9.0.0"), json!([]));
    assert!(matches!(ended(holder), Ok(Served::Ended(_))));
}

/// SIGTERM sent to this program ends the one process that it serves with an
/// ear for signals.
#[test]
fn a_signal_ends_the_process_with_its_line() {
    let bare = Bare::new();
    let started = Started {
        signals: true,
        ..of("0.51.0", true)
    };
    let (_, server) = starting(&bare.host, started, LONG, fresh());
    let sent = Command::new("kill")
        .args(["-TERM", &std::process::id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    assert_eq!(ended(server), Ok(Served::Ended(Why::Signal(15))));
    assert_eq!(last_line(&bare.host), "timber serve: ends: signal SIGTERM");
    assert_let_go(&bare.host);
}

// Requirement: A service manager's process takes the place of a command's

/// A credential store that keeps no key, so no sync reaches anything.
struct NoKeys;

impl weir_attach::KeyStore for NoKeys {
    fn keep(
        &self,
        _: &weir_attach::KeyName,
        _: &weir_attach::HostKey,
    ) -> Result<(), weir_attach::KeyError> {
        Err(weir_attach::KeyError::NoStore("no key".into()))
    }

    fn read<'a>(
        &'a self,
        _: &'a weir_attach::KeyName,
        _: &'a weir_bounded::Halt,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Option<weir_attach::HostKey>, weir_attach::KeyError>>
                + Send
                + 'a,
        >,
    > {
        Box::pin(std::future::ready(Err(weir_attach::KeyError::NoStore(
            "no key".into(),
        ))))
    }
}

/// `host`'s accounts, one of which attaches the drive `d1` to an origin that
/// nothing answers at, so each event of `d1` waits.
fn attached(host: &Host) -> open::Accounts {
    let accounts = host.accounts().unwrap();
    let folder = accounts.join("acc-a");
    fs::create_dir_all(&folder).unwrap();
    weir_attach::write_attachment(
        &folder.join(open::HOST_TOML),
        &weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: "acc-a".into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: vec![weir_attach::Drive {
                id: "d1".into(),
                name: None,
                stores: vec!["timber".into()],
            }],
            tools: Default::default(),
        },
    )
    .unwrap();
    open::Accounts::with_keys(&accounts, Arc::new(NoKeys))
}

/// [`of`] with `accounts` in place of the host's.
fn syncing(version: &str, managed: bool, accounts: &open::Accounts) -> Started {
    Started {
        accounts: Some(accounts.clone()),
        ..of(version, managed)
    }
}

/// A starter that a test's command never runs.
fn none_started() -> Starter {
    Arc::new(|| panic!("the command started a process"))
}

fn app() -> RepositoryName {
    RepositoryName {
        owner: "acme".into(),
        name: "app".into(),
    }
}

/// The drive store of a command of `version` for `drive`.
fn command(host: &Host, drive: &str, version: &str, start: Starter) -> Client {
    let drive = open::drive(Some(drive), None).unwrap();
    let accounts = host.accounts();
    Client::new(
        &host.state,
        &drive,
        &app(),
        &[],
        accounts.as_deref(),
        None,
        start,
    )
    .of_version(version)
    .answered_within(READ)
}

/// The publish of `lib` at `version`.
fn lib(version: &str) -> Publish {
    Publish {
        component: ComponentName::new("lib"),
        version: Version::new(version),
        tag: format!("lib-v{version}"),
        revision: Revision::new("4f2a9c1"),
        branch: Branch::new(MAIN),
        index: Digest::of(version.as_bytes()),
        store: Source::new(Seam::Store, "registry ghcr.io/acme/app"),
        notes: None,
        link: None,
        outputs: vec![],
    }
}

/// The process on `host`'s socket leads the store of `d1`, with no ask of
/// it, and an event of it waits there: the process is asked to end after.
fn assert_leads_d1(host: &Host) {
    until("no process leads the store of d1", || {
        let looking = Leading::new(&host.state, None).unwrap();
        let d1 = open::drive(Some("d1"), None).unwrap();
        looking.wait(&d1, 0, Instant::now()).is_err()
    });
    assert_eq!(asked_to_end(host, "9.0.0"), json!(["d1"]));
}

/// The first order of the two: a command's process runs and serves a
/// layout, and the service manager's starts after it.
#[test]
fn a_managed_start_takes_the_place_of_a_commands_process_that_serves_a_layout() {
    let consumer = Consumer::new();
    consumer.rendered();
    let host = &consumer.host;
    let layout = "/agentplot/consumer/eco/pkg/1.2.0";
    let (first, server) = starting(host, of("0.51.0", false), MOMENTS, fresh());
    assert_eq!(get(first, layout).0, 200);
    thread::sleep(MOMENTS * 2);
    assert!(!server.is_finished(), "the layout did not keep the process");

    let asked = Instant::now();
    let (second, managed) = starting(host, of("0.51.0", true), MOMENTS, fresh());
    assert!(asked.elapsed() < Duration::from_secs(5));
    assert_eq!(hello(host).unwrap()["managed"], true);
    assert_eq!(get(second, layout).0, 200);
    let pid = std::process::id();
    match ended(server) {
        Ok(Served::Ended(Why::Asked { version, pid: by })) => {
            assert_eq!((version.to_string().as_str(), by), ("0.51.0", pid));
        }
        other => panic!("the first ended with {other:?}"),
    }
    assert_eq!(
        last_line(host),
        format!("timber serve: ends: asked to end by 0.51.0, pid {pid}")
    );
    assert!(!managed.is_finished());
    asked_to_end(host, "9.0.0");
    ended(managed).unwrap();
}

#[test]
fn a_managed_start_leads_the_store_whose_event_waited_with_no_command_asking() {
    let bare = Bare::new();
    let host = &bare.host;
    let accounts = attached(host);
    let (_, first) = starting(host, syncing("0.51.0", false, &accounts), LONG, fresh());
    command(host, "d1", "0.51.0", none_started())
        .record(&Record::Publish(lib("0.1.0")))
        .unwrap();
    let (_, managed) = starting(host, syncing("0.51.0", true, &accounts), LONG, fresh());
    assert!(matches!(ended(first), Ok(Served::Ended(Why::Asked { .. }))));
    assert_leads_d1(host);
    ended(managed).unwrap();
}

/// The second order: a managed process ends, a command that nothing told
/// starts one for its write, and the next managed one starts as that one
/// takes the lock.
#[test]
fn a_command_in_the_gap_is_answered_and_the_managed_process_holds_the_lock() {
    let bare = Bare::new();
    let host = &bare.host;
    let accounts = attached(host);
    let (_, before) = starting(host, syncing("0.51.0", true, &accounts), LONG, fresh());
    asked_to_end(host, "0.52.0");
    ended(before).unwrap();

    let servers = Arc::new(Mutex::new(Vec::new()));
    let start: Starter = {
        let (host, accounts) = (host.clone(), accounts.clone());
        let servers = Arc::clone(&servers);
        Arc::new(move || {
            let (host, started) = (host.clone(), syncing("0.51.0", false, &accounts));
            let address = free();
            let server = thread::spawn(move || serve_with(address, &host, LONG, &started, fresh()));
            servers.lock().unwrap().push(server);
            Ok(())
        })
    };
    let next = {
        let (host, started) = (host.clone(), syncing("0.51.0", true, &accounts));
        thread::spawn(move || {
            until("the command started no process", || {
                let lock = fs::File::open(host.state.join(SERVING)).unwrap();
                lock.try_lock().is_err()
            });
            serve_with(free(), &host, LONG, &started, fresh())
        })
    };
    let writer = command(host, "d1", "0.51.0", start);
    assert_eq!(writer.record(&Record::Publish(lib("0.1.0"))), Ok(()));
    until("the managed process does not answer", || {
        hello(host).is_some_and(|hello| hello["managed"] == true)
    });
    match command(host, "d1", "0.51.0", none_started()).sync() {
        Ok(StoreSync::Cloud(cloud)) => assert_eq!(cloud.waiting, 1, "the publish is held once"),
        other => panic!("the store of d1 answered {other:?}"),
    }
    let servers = std::mem::take(&mut *servers.lock().unwrap());
    for server in servers {
        ended(server).unwrap();
    }
    assert!(!next.is_finished(), "the managed process does not run");
    asked_to_end(host, "9.0.0");
    ended(next).unwrap();
    // Read with no backend, since a store whose object was never reached
    // reads as one that was never read.
    let looking = Leading::new(&host.state, None).unwrap();
    let held = looking.ask(Asked {
        drive: "d1".into(),
        repository: app(),
        roots: vec![],
        ask: Ask::Published { component: None },
    });
    assert_eq!(held, Ok(serde_json::to_value([lib("0.1.0")]).unwrap()));
}

// Requirement: A newer command has an older process end

/// A process of 0.50.0 that a newer command has end as an older one
/// publishes, with an event of `d1` that waits: what holds after, where a
/// service manager started it or not.
fn assert_handed_over(managed: bool) {
    let bare = Bare::new();
    let host = &bare.host;
    let accounts = attached(host);
    let (_, old) = starting(host, syncing("0.50.0", managed, &accounts), LONG, fresh());
    command(host, "d1", "0.50.0", none_started())
        .record(&Record::Publish(lib("0.1.0")))
        .unwrap();

    // What starts the next process, the service manager once the old one is
    // gone or the command, and its thread.
    let (host_of_next, started) = (host.clone(), syncing("0.51.0", managed, &accounts));
    let next = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&next);
    let start = move || {
        let (host, started) = (host_of_next.clone(), started.clone());
        let address = free();
        let server = thread::spawn(move || serve_with(address, &host, LONG, &started, fresh()));
        kept.lock().unwrap().push(server);
    };
    let versions: Vec<String> = (1..=40).map(|n| format!("0.{n}.0")).collect();
    let (begun, publishing) = std::sync::mpsc::channel();
    let publisher = {
        let older = command(host, "local", "0.50.0", none_started());
        let versions = versions.clone();
        thread::spawn(move || {
            for version in versions {
                older.record(&Record::Publish(lib(&version))).unwrap();
                let _ = begun.send(());
            }
        })
    };
    publishing.recv().unwrap();
    let newer = if managed {
        let started = thread::spawn(move || {
            assert!(matches!(ended(old), Ok(Served::Ended(Why::TakeOver(_)))));
            start();
        });
        let newer = command(host, "local", "0.51.0", none_started());
        newer.sync().unwrap();
        started.join().unwrap();
        newer
    } else {
        let newer = command(
            host,
            "local",
            "0.51.0",
            Arc::new(move || {
                start();
                Ok(())
            }),
        );
        newer.sync().unwrap();
        ended(old).unwrap();
        newer
    };
    publisher.join().unwrap();
    let held: Vec<String> = newer
        .published(None)
        .unwrap()
        .iter()
        .map(|publish| publish.version.to_string())
        .collect();
    assert_eq!(held, versions, "each publish is held one time");
    let said = hello(host).unwrap();
    assert_eq!(said["version"], "0.51.0");
    assert_eq!(said["managed"], managed);
    assert_eq!(next.lock().unwrap().len(), 1, "one process was started");
    assert_leads_d1(host);
    let server = next.lock().unwrap().pop().unwrap();
    ended(server).unwrap();
}

#[test]
fn a_newer_command_has_a_managed_process_end_and_waits_for_the_next() {
    assert_handed_over(true);
}

#[test]
fn a_newer_command_has_a_commands_process_end_and_starts_its_own() {
    assert_handed_over(false);
}
