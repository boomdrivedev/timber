//! An installation applied through a definition the repository writes, by
//! the built binary (timber-meets-each-system-through-an-adapter): a
//! scratch repository on a plain branch whose build moon runs, its policy
//! file defining `[adapters.scripted]`, whose apply runs `sh deploy.sh`
//! and whose read runs `sh read.sh`, two scripts the repository holds, and
//! an installation `production` following `beta` through `scripted`, with
//! a state file of the test's own and a credential of the installation's
//! place, a `dotenv://` file that the policy's `[secrets]` names, handed by
//! the path of a file in memory. The host is a stand-in GitHub Actions
//! job of main's workflow, signing by its workflow identity through a
//! stand-in Sigstore instance. One `timber publish` offers the version and
//! moves nothing, `timber follow`, the policy's move, moves `beta` to it,
//! and `timber apply production` runs `deploy.sh`, which writes the version's
//! `TIMBER_INDEX`, `TIMBER_AT` and the credential's path to the state
//! file and the bytes it read at that path beside it, and reads it back through `read.sh`; a second apply finds the
//! installation running that version and runs no `deploy.sh`. The scripts
//! are shell programs that only a shell proves, so this runs in the binary
//! tier (logic-is-tested-as-units-and-few-tests-run-the-binary). The
//! binary runs with its home, its configuration and its state in the
//! scratch directory, the state holding the drive's store. Needs moon.
//!
//! The definition's apply names `{{asking}}`, which stands for `--yes` in
//! a job: `deploy.sh` given `--yes` deploys unasked, and given none shows
//! its plan and asks on its terminal, and deploys only on `y`. Run under a
//! pseudo-terminal, as a person runs it, `timber apply` hands the run its
//! terminal, so the test sees the plan and the question and its answer
//! decides; run with no terminal, the same apply of a second installation
//! runs the job's way. A person's applies are of `asked` and `unasked`,
//! which name no credential, since a host's kept address is in weir's
//! store, which is this machine's keychain. While the apply waits on the person, it
//! holds no store: a second command reads the drive store at once, and the
//! report written after the wait lands, with timber's serving process
//! answering and with none
//! (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).

use std::io::{Read as _, Write as _};
use std::net::SocketAddr;
use std::os::fd::{FromRawFd as _, OwnedFd};
use std::process::Stdio;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use timber_command::commands::serve::{serve_on, Served, Started};
use timber_command::profiles::drive_store::drive::client::Client;
use timber_command::profiles::drive_store::drive::open;
use timber_command::profiles::store::layout::Layout;
use timber_seams::{
    ChannelId, ChannelName, Claim, ClaimKind, Digest, DriveStore as _, Held, Manifest,
    NamedRepository, Store as _,
};

use crate::keyless::StandIn;
use crate::scratch;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use scratch::{git_command, moon_workspace, policy_file, Repo, Scratch, Task};
use serde_json::Value;

/// The identity main's CI job signs as by its workflow identity, which
/// may claim each version's provenance, `beta`'s promotion and
/// `production`'s report.
const MAIN: &str = "main";

/// The credential that `production`'s place holds.
const CREDENTIAL: &str = "a-credential-of-the-test";

/// The definition's apply: given `--yes`, as in a job, it asks nothing;
/// given none, it shows its plan and asks on its terminal, refusing where
/// its stdin or stdout is none, and goes on only on `y`. Then the version,
/// its moment and the credential's path written to the state file it is
/// handed, and beside it the bytes at that path where it is handed one, and
/// each run counted, with how it was answered.
const DEPLOY: &str = "way=\"$2\"\n\
                      if [ \"$way\" != --yes ]; then\n\
                      [ -t 0 ] && [ -t 1 ] || { echo 'no terminal to ask on' >&2; exit 2; }\n\
                      printf 'plan: deploy %s to %s\\n' \"$TIMBER_VERSION\" \"$1\"\n\
                      printf 'Deploy? [y/n] '\n\
                      read -r answer\n\
                      [ \"$answer\" = y ] || { echo 'not deployed' >&2; exit 1; }\n\
                      way=asked\n\
                      fi\n\
                      printf '%s\\n%s\\n%s\\n' \"$TIMBER_INDEX\" \"$TIMBER_AT\" \"$DEPLOY_CREDENTIAL\" > \"$1\"\n\
                      [ -z \"$DEPLOY_CREDENTIAL\" ] || cat \"$DEPLOY_CREDENTIAL\" > \"$1.credential\"\n\
                      echo \"deployed $way\" >> \"$1.runs\"\n";

/// The definition's read: the state file's index and moment as the
/// definition's pointers find them, or the words of a state never
/// written.
const READ: &str = "[ -f \"$1\" ] || { echo \"no state at $1\" >&2; exit 1; }\n\
                    { read -r index; read -r at; } < \"$1\"\n\
                    printf '{\"timber\": {\"index\": \"%s\", \"at\": \"%s\"}}\\n' \"$index\" \"$at\"\n";

/// The host: a scratch repository on a plain branch with moon's task and
/// the scripts, its remote naming `agentplot/adapter`, a policy naming
/// main's workflow identity among the given `beta`'s promoters, the
/// adapter, the store of each installation's keys and the installations; a
/// home and a configuration binding a layout, the branch and the workflow
/// identity through the stand-in instance, and a state directory of its
/// own, which holds the drive's store; and each installation's state file
/// and `production`'s place, in the test's own folder.
struct Host {
    scratch: Scratch,
    stand_in: Rc<StandIn>,
    home: PathBuf,
    config: PathBuf,
    drive: PathBuf,
    state: PathBuf,
}

impl Host {
    fn new() -> Host {
        Host::of("agentplot/adapter", Rc::new(StandIn::start()))
    }

    /// The host of the repository `owner_name`, whose policy lists the
    /// workflow identity that `stand_in` issues for.
    fn of(owner_name: &str, stand_in: Rc<StandIn>) -> Host {
        let scratch = Scratch::new();
        scratch.named(owner_name);
        let repo = &scratch.repo;
        // The shared history the version's name is claimed in
        // (the-version-is-derived-and-claimed-before-anything-is-packed).
        repo.git(&["config", "branch.main.remote", "origin"]);
        repo.git(&["config", "branch.main.merge", "refs/heads/main"]);

        let home = scratch.path().join("home");
        let config = scratch.path().join("config");
        let drive = scratch.path().join("state");
        let state = scratch.path().join("production.state");
        let place = scratch.path().join("repository-production.env");
        fs::write(&place, format!("DEPLOY={CREDENTIAL}\n")).unwrap();

        moon_workspace(repo, &[Task::new("web", "build", "site.txt", true, 0)]);
        repo.write("deploy.sh", DEPLOY);
        repo.write("read.sh", READ);
        let main = StandIn::identity_on("refs/heads/main");
        policy_file(
            repo,
            &[("site", "web:build")],
            &format!(
                "\n[projections]\nsite = \"file\"\n\n\
                 [signers.{MAIN}]\nworkflow = \"{main}\"\n\
                 kinds = [\"provenance\", \"promotion\", \"report\"]\n\n\
                 [acceptance]\nrequire = [{{ kind = \"provenance\", signers = [\"{MAIN}\"] }}]\n\n\
                 [adapters.scripted]\ncredentials = \"path\"\n\
                 apply = [[\"sh\", \"deploy.sh\", \"{{{{state}}}}\", \"{{{{asking}}}}\"]]\n\
                 asking = {{ job = [\"--yes\"] }}\n\n\
                 [adapters.scripted.settings]\nstate = {{}}\n\n\
                 [adapters.scripted.read]\nrun = [[\"sh\", \"read.sh\", \"{{{{state}}}}\"]]\n\
                 index = \"/timber/index\"\nat = \"/timber/at\"\n\n\
                 [secrets]\nstore = \"dotenv://{}/{{installation}}.env\"\nsign_in = []\n\n\
                 [installations.production]\nchannel = \"beta\"\n\n\
                 [installations.production.target.scripted]\nstate = \"{}\"\n\
                 credentials = {{ DEPLOY_CREDENTIAL = \"DEPLOY\" }}\n\n\
                 [installations.asked]\nchannel = \"beta\"\n\n\
                 [installations.asked.target.scripted]\nstate = \"{}\"\n\n\
                 [installations.unasked]\nchannel = \"beta\"\n\n\
                 [installations.unasked.target.scripted]\nstate = \"{}\"\n",
                scratch.path().display(),
                state.display(),
                state.with_file_name("asked.state").display(),
                state.with_file_name("unasked.state").display()
            ),
        );

        let bindings = config.join("timber/config.toml");
        fs::create_dir_all(bindings.parent().unwrap()).unwrap();
        fs::write(
            &bindings,
            format!(
                "[store]\nlayout = \"~/.local/share/timber/layout\"\n\n\
                 [landing]\nbranch = {{ remote = \"origin\" }}\n\n\
                 [signing]\nsigner = \"{MAIN}\"\nworkflow = \"github-actions\"\n\n\
                 [sigstore]\nroot = \"{}\"\nsigning = \"{}\"\n",
                stand_in.root.display(),
                stand_in.signing.display()
            ),
        )
        .unwrap();
        Host {
            scratch,
            stand_in,
            home,
            config,
            drive,
            state,
        }
    }

    fn repo(&self) -> &Repo {
        &self.scratch.repo
    }

    /// The built binary to run in the repository with `args`.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(crate::program::timber());
        for (name, _) in std::env::vars_os() {
            let name = name.to_string_lossy().to_string();
            if ["SLUICE_", "MOON_", "GITHUB_", "SECRETSPEC_"]
                .iter()
                .any(|start| name.starts_with(start))
            {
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
        for (name, value) in self.stand_in.settings() {
            command.env(name, value);
        }
        command
            .args(args)
            .current_dir(&self.repo().path)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("XDG_STATE_HOME", &self.drive);
        command
    }

    /// The built binary run in the repository with `args` and no
    /// terminal, as in a job: its exit and the one JSON document it
    /// printed.
    fn timber(&self, args: &[&str]) -> (Option<i32>, Value) {
        self.answered(args, self.command(args))
    }

    /// `production` applied in a job, whose variable is the address that
    /// the setup kept for it.
    fn applied_in_a_job(&self) -> (Option<i32>, Value) {
        let args = ["apply", "production", "--json"];
        let place = self.state.with_file_name("repository-production.env");
        let mut command = self.command(&args);
        command.env("GITHUB_ACTIONS", "true").env(
            "SECRETSPEC_PROVIDER",
            format!("dotenv://{}", place.display()),
        );
        self.answered(&args, command)
    }

    /// What `command`, the binary with `args`, exited with and the one JSON
    /// document it printed.
    fn answered(&self, args: &[&str], mut command: Command) -> (Option<i32>, Value) {
        let out = command.output().expect("the binary runs");
        let json = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "timber {args:?} printed no JSON document ({e}): {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (out.status.code(), json)
    }

    /// The built binary run in the repository with `args` under a
    /// pseudo-terminal of the test's own, its stdin, stdout and stderr, as
    /// a person runs it: once the terminal shows `asked`, the test does
    /// `meanwhile`, then types `answer` and a newline there. Its exit, and
    /// all the terminal showed.
    fn at_terminal(
        &self,
        args: &[&str],
        asked: &str,
        meanwhile: impl FnOnce(),
        answer: &str,
    ) -> (Option<i32>, String) {
        let (mut leader, mut follower) = (0, 0);
        let opened = unsafe {
            libc::openpty(
                &mut leader,
                &mut follower,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(opened, 0, "{}", std::io::Error::last_os_error());
        let (leader, follower) =
            unsafe { (OwnedFd::from_raw_fd(leader), OwnedFd::from_raw_fd(follower)) };
        let mut command = self.command(args);
        // A person's terminal, though a job runs this test.
        command
            .env_remove("GITHUB_ACTIONS")
            .stdin(Stdio::from(follower.try_clone().unwrap()))
            .stdout(Stdio::from(follower.try_clone().unwrap()))
            .stderr(Stdio::from(follower));
        let mut child = command.spawn().expect("the binary runs");
        // The terminal ends for the test once the binary and its runs
        // close it, so no copy of it stays here.
        drop(command);

        let shown = Arc::new(Mutex::new(Vec::new()));
        let mut screen = std::fs::File::from(leader.try_clone().unwrap());
        let kept = shown.clone();
        let reader = std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            // A terminal no one holds any more reads as its end, or as an
            // error on some systems.
            while let Ok(n @ 1..) = screen.read(&mut chunk) {
                kept.lock().unwrap().extend_from_slice(&chunk[..n]);
            }
        });
        let text = |shown: &Arc<Mutex<Vec<u8>>>| {
            String::from_utf8_lossy(&shown.lock().unwrap()).into_owned()
        };
        let until = Instant::now() + Duration::from_secs(120);
        while !text(&shown).contains(asked) {
            if let Some(status) = child.try_wait().unwrap() {
                panic!(
                    "timber {args:?} exited {status} before asking: {}",
                    text(&shown)
                );
            }
            assert!(
                Instant::now() < until,
                "timber {args:?} never asked: {}",
                text(&shown)
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        meanwhile();
        let mut keys = std::fs::File::from(leader);
        writeln!(keys, "{answer}").unwrap();
        let status = child.wait().unwrap();
        drop(keys);
        reader.join().unwrap();
        (status.code(), text(&shown))
    }

    /// The built binary's `timber status` with no terminal, while an apply
    /// waits on its person: it answers at once, well inside the 30 seconds
    /// a command waits for a store another holds, and never says another
    /// holds the store.
    fn status_answers_at_once(&self) {
        let started = Instant::now();
        let out = self
            .command(&["status", "--json"])
            .output()
            .expect("the binary runs");
        let (took, said) = (
            started.elapsed(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        );
        assert!(!said.contains("holds the store"), "{said}");
        assert!(
            took < Duration::from_secs(15),
            "status took {took:?}: {said}"
        );
        assert_eq!(out.status.code(), Some(0), "{said}");
    }

    /// timber's serving process over this host, in a thread of the test's
    /// own, ending once nothing asks it for `idle`: once its socket
    /// answers, the thread it serves on.
    fn serving(&self, idle: Duration) -> std::thread::JoinHandle<timber_seams::SeamResult<Served>> {
        use std::sync::atomic::{AtomicU16, Ordering};
        static NEXT: AtomicU16 = AtomicU16::new(0);
        // A port of the test's own, beyond the serving process's tests'.
        let port =
            28_000 + (std::process::id() % 400) as u16 * 4 + NEXT.fetch_add(1, Ordering::SeqCst);
        let address = SocketAddr::from(([127, 0, 0, 1], port));
        let host = timber_command::commands::serve::host::Host {
            state: self.drive.join("timber"),
            config: self.config.join("timber/config.toml"),
            home: Some(self.home.clone()),
            data: None,
        };
        let socket = host.state.join("drive-store.sock");
        let served =
            std::thread::spawn(move || serve_on(address, &host, idle, &Started::default()));
        let until = Instant::now() + Duration::from_secs(30);
        while std::os::unix::net::UnixStream::connect(&socket).is_err() {
            assert!(
                !served.is_finished(),
                "the serving process ended before it answered"
            );
            assert!(Instant::now() < until, "the serving process never answered");
            std::thread::sleep(Duration::from_millis(20));
        }
        served
    }

    /// The state file of `installation`.
    fn state_of(&self, installation: &str) -> PathBuf {
        self.state.with_file_name(format!("{installation}.state"))
    }

    /// How each run of `deploy.sh` that wrote `state` was answered:
    /// `asked`, or `--yes`.
    fn runs(&self, state: &std::path::Path) -> Vec<String> {
        let runs = state.with_extension("state.runs");
        fs::read_to_string(runs).map_or(Vec::new(), |text| {
            text.lines()
                .map(|line| line.trim_start_matches("deployed ").to_string())
                .collect()
        })
    }

    /// The version offered for the repository's head and `beta` moved to
    /// it by the policy's move: its index and its version.
    fn offered(&self) -> (String, String) {
        let revision = self.repo().commit("feat: the site and its adapter");
        self.repo().push();
        // The job's run is a run of main's workflow at the landing.
        self.stand_in.run_on("refs/heads/main", &revision);
        let (code, published) = self.timber(&["publish", &revision, "--json"]);
        assert_eq!(code, Some(0), "{published}");
        let component = &published["value"]["components"][0];
        let index = component["value"]["index"].as_str().unwrap().to_string();
        let version = component["value"]["version"].as_str().unwrap().to_string();
        assert!(component.get("gate").is_none(), "{published}");

        let (code, followed) = self.timber(&["follow", &version, "--json"]);
        assert_eq!(code, Some(0), "{followed}");
        assert_eq!(
            followed["value"]["channels"][0]["value"]["promoted"], "moved",
            "{followed}"
        );
        (index, version)
    }
}

#[test]
fn an_installation_is_applied_through_the_repositorys_definition() {
    let host = Host::new();
    let (index, version) = host.offered();

    let (code, applied) = host.applied_in_a_job();
    assert_eq!(code, Some(0), "{applied}");
    let value = &applied["value"];
    assert_eq!(value["applied"], true, "{applied}");
    // beta's head is the policy's move main signed, naming no member.
    assert_eq!(value["asker"], "ci", "{applied}");
    assert_eq!(value["signer"], MAIN, "{applied}");
    assert!(value.get("member").is_none(), "{applied}");
    assert_eq!(value["version"], version.as_str(), "{applied}");
    assert_eq!(value["index"], index.as_str(), "{applied}");
    assert_eq!(value["current"]["answer"], "unreadable", "{applied}");
    assert_eq!(value["running"]["answer"], "ok", "{applied}");
    assert_eq!(
        value["running"]["value"]["digest"],
        index.as_str(),
        "{applied}"
    );
    assert_eq!(value["report"]["answer"], "ok", "{applied}");
    let state = fs::read_to_string(&host.state).unwrap();
    let lines: Vec<&str> = state.lines().collect();
    let [handed, at, credential] = lines.as_slice() else {
        panic!("deploy.sh wrote {state:?}")
    };
    assert_eq!(*handed, index);
    assert_eq!(value["running"]["value"]["converged_at"], *at, "{applied}");
    let handed = host.state.with_extension("state.credential");
    assert_eq!(fs::read_to_string(handed).unwrap(), CREDENTIAL);
    assert!(
        !std::path::Path::new(credential).exists(),
        "the credential's file is there after the apply: {credential}"
    );
    assert!(!applied.to_string().contains(CREDENTIAL), "{applied}");
    assert_eq!(host.runs(&host.state), ["--yes"], "a job's apply asked");

    let (code, again) = host.applied_in_a_job();
    assert_eq!(code, Some(0), "{again}");
    assert_eq!(again["value"]["applied"], false, "{again}");
    assert_eq!(
        again["value"]["current"]["value"],
        index.as_str(),
        "{again}"
    );
    assert_eq!(
        host.runs(&host.state).len(),
        1,
        "the second apply ran deploy.sh"
    );
}

#[test]
fn an_apply_in_a_terminal_asks_there_and_with_none_runs_the_jobs_way() {
    let host = Host::new();
    let (_, version) = host.offered();
    let state = host.state_of("asked");
    let plan = format!("plan: deploy {version} to {}", state.display());

    // timber's own question comes first, and a no there runs nothing.
    let (code, shown) = host.at_terminal(&["apply", "asked"], "live? [y/N] ", || {}, "n");
    assert_ne!(code, Some(0), "{shown}");
    assert!(shown.contains("built by"), "{shown}");
    assert!(!shown.contains(&plan), "{shown}");
    assert!(host.runs(&state).is_empty(), "a no deployed: {shown}");

    let args = ["apply", "asked", "--yes"];
    let (code, shown) = host.at_terminal(&args, "Deploy? [y/n] ", || {}, "n");
    assert_ne!(code, Some(0), "{shown}");
    assert!(shown.contains(&plan), "{shown}");
    assert!(shown.contains("not deployed"), "{shown}");
    assert!(host.runs(&state).is_empty(), "a no deployed: {shown}");

    // With no serving process, the apply held the store alone until it
    // let it go to wait; the report it writes after opens it again.
    let (code, shown) = host.at_terminal(
        &["apply", "asked", "--yes"],
        "Deploy? [y/n] ",
        || host.status_answers_at_once(),
        "y",
    );
    assert_eq!(code, Some(0), "{shown}");
    assert!(shown.contains(&plan), "{shown}");
    assert!(shown.contains("report: sha256:"), "{shown}");
    assert_eq!(host.runs(&state), ["asked"], "{shown}");

    let (code, applied) = host.timber(&["apply", "unasked", "--json"]);
    assert_eq!(code, Some(0), "{applied}");
    assert_eq!(applied["value"]["applied"], true, "{applied}");
    assert_eq!(host.runs(&host.state_of("unasked")), ["--yes"], "{applied}");
}

#[test]
fn the_serving_process_ending_while_an_apply_waits_loses_no_report() {
    let host = Host::new();
    host.offered();
    let served = host.serving(Duration::from_secs(2));

    // The apply asks the serving process, lets its socket go to wait, and
    // the serving process ends idle meanwhile; the report it writes after
    // takes a way to the store again.
    let (code, shown) = host.at_terminal(
        &["apply", "asked", "--yes"],
        "Deploy? [y/n] ",
        || {
            host.status_answers_at_once();
            let ended = served.join().expect("the serving process ran");
            assert!(matches!(ended, Ok(Served::Idle)), "{ended:?}");
        },
        "y",
    );
    assert_eq!(code, Some(0), "{shown}");
    assert!(shown.contains("report: sha256:"), "{shown}");
    assert_eq!(host.runs(&host.state_of("asked")), ["asked"], "{shown}");
}

// Requirement: Each claim that timber signs names its repository
// Requirement: A claim for another repository counts for nothing

impl Host {
    /// The drive store of the repository's records, as the binary's binding
    /// keeps them; it holds the store until it is dropped.
    fn drive_store(&self) -> Client {
        Client::of(
            &self.drive.join("timber"),
            &open::local(),
            timber_command::bindings::repository_named(&self.repo().path, Some("origin")),
            &[],
            None,
            None,
            Arc::new(|| panic!("a test's read started a serving process")),
        )
    }

    /// Each claim held on the version at `index`, on it and on each artifact
    /// that it names.
    fn claims_of(&self, index: &str) -> Vec<Claim> {
        let layout = Layout::open(self.home.join(".local/share/timber/layout")).unwrap();
        let index = Digest::parse(index).unwrap();
        let Ok(Held::Manifest(Manifest::Index(meta))) = layout.read(&index) else {
            panic!("the layout holds no index {index}")
        };
        let artifacts = meta.artifacts().iter().map(|a| a.digest.clone());
        artifacts
            .chain([index.clone()])
            .flat_map(|digest| layout.claims_of(&digest).unwrap())
            .filter_map(|envelope| Claim::from_envelope(&envelope))
            .collect()
    }
}

/// Two repositories whose policies list one key, `acme/shop` and `acme/site`:
/// what the first signs names its address under the type of its kind that
/// lasts, and its move given to the second one's channel is refused there with
/// both.
#[test]
fn names_of_one_repositorys_claims_count_for_nothing_in_another() {
    let shop = Host::of("acme/shop", Rc::new(StandIn::start()));
    let (index, _) = shop.offered();
    let (code, applied) = shop.timber(&["apply", "unasked", "--json"]);
    assert_eq!(code, Some(0), "{applied}");
    assert_eq!(applied["value"]["report"]["answer"], "ok", "{applied}");

    let address = "https://example.com/acme/shop";
    let at = NamedRepository::At(timber_seams::Address::parse(address).unwrap());
    let claims = shop.claims_of(&index);
    for kind in [ClaimKind::Provenance, ClaimKind::Link, ClaimKind::Report] {
        assert!(claims.iter().any(|c| c.kind == kind), "no {kind:?}");
    }
    for claim in &claims {
        assert_eq!(claim.names(), at, "{claim:?}");
        let signed_under = match claim.kind {
            ClaimKind::Provenance => "https://slsa.dev/provenance/v1",
            ClaimKind::Link => "https://in-toto.io/attestation/link/v0.3",
            ClaimKind::LayoutPolicy => "https://timber.dev/claim/layout_policy/v2",
            ClaimKind::Report => "https://timber.dev/claim/report/v2",
            ClaimKind::Promotion => "https://timber.dev/claim/promotion/v2",
            other => panic!("a claim of {other:?} on the version"),
        };
        assert_eq!(claim.predicate_type(), signed_under);
    }
    let beta = ChannelId::new(None, ChannelName::new("beta"));
    let chain = shop.drive_store().chain(&beta).unwrap().claims;
    let [moved] = chain.as_slice() else {
        panic!("beta's chain holds other than one move: {chain:?}")
    };
    let of_beta = Claim::from_envelope(moved).unwrap();
    assert_eq!(of_beta.names(), at);
    assert_eq!(
        of_beta.predicate_type(),
        "https://timber.dev/claim/promotion/v2"
    );

    let site = Host::of("acme/site", Rc::clone(&shop.stand_in));
    site.repo().commit("feat: the site and its adapter");
    site.repo().push();
    site.drive_store().append(&beta, moved, None).unwrap();
    let (code, refused) = site.timber(&["apply", "unasked", "--json"]);
    assert_ne!(code, Some(0), "{refused}");
    assert_eq!(refused["answer"], "refused", "{refused}");
    let words = refused.to_string();
    for named in [address, "https://example.com/acme/site"] {
        assert!(words.contains(named), "{words}");
    }
    let state = site.state_of("unasked");
    assert!(site.runs(&state).is_empty(), "another's move deployed");
}
