//! A change of who signs a person's move counted once a counted approver
//! signs it, over real profiles in one checkout of a scratch repository:
//! a bare remote and a clone, bound to an OCI layout and a plain branch
//! landing, its drive's store in a state directory of its own. The
//! repository commits the stand-in instance's trusted root, and a first
//! policy letting `chuck`, a member under it, claim a promotion, so that
//! he alone signs a person's move of `stable`, which names no approvers;
//! then a commit letting `alice` claim one too. `timber policy` shows the change that waits,
//! `chuck` moves `beta`, which `stable` is bound to, a move of `stable`
//! `alice` signed is refused at its record, `chuck`'s device signs
//! the statement `timber policy --json` answers, `timber policy --signed`
//! holds it, and `alice`'s move is then recorded. Each case of the counted
//! policy is the core's tests' and the conformance suite's. Runs git, so
//! it is in the binary tier
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).

use std::fs;
use std::path::PathBuf;

use crate::keyless::member::Device;
use crate::keyless::StandIn;
use crate::scratch::{Repo, Scratch, MAIN, POLICY_FILE};
use clap::Parser;
use serde_json::Value;
use timber_command::bindings::{self, For};
use timber_command::profiles::store::layout::Layout;
use timber_command::{run, Binding, Cli};
use timber_seams::{
    ComponentName, Digest, IndexMeta, Manifest, Name, Revision, SeamResult, Version,
};

/// The member id the stand-in's authority certifies `chuck`'s device as.
const CHUCK: &str = "mbr_7Q2";

/// The member id it certifies `alice`'s device as.
const ALICE: &str = "mbr_alice";

/// Where the repository commits the stand-in's trusted root.
const ROOT: &str = ".config/timber/roots/acme.json";

/// The policy file: the one component, the stand-in's root, `chuck` and
/// each of `more` members under it that may claim a promotion, and
/// `stable` manual, bound to `beta` as the given channels make it, naming
/// no approvers, so each of those members signs a person's move of it.
fn policy(more: &[(&str, &str)]) -> String {
    let mut text = format!(
        "outputs = [\"site\"]\n\n[projections]\nsite = \"file\"\n\n\
         [roots.acme]\ntrusted_root = \"{ROOT}\"\n\n\
         [signers.chuck]\npasskey = \"{CHUCK}@acme\"\nkinds = [\"promotion\"]\n\n"
    );
    for (name, member) in more {
        text.push_str(&format!(
            "[signers.{name}]\npasskey = \"{member}@acme\"\nkinds = [\"promotion\"]\n\n"
        ));
    }
    text.push_str("[channels.stable]\npolicy = \"manual\"\n");
    text
}

/// The clone, its layout, bindings file and home under a directory of its
/// own, and the state directory that holds its drive's store.
struct Machine {
    repo: Repo,
    dir: PathBuf,
    state: PathBuf,
}

impl Machine {
    fn new(repo: Repo, dir: PathBuf, state: PathBuf) -> Machine {
        let machine = Machine { repo, dir, state };
        Layout::create(machine.dir.join("layout")).unwrap();
        let file = machine.bindings_file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            format!(
                "[store]\nlayout = {:?}\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n",
                machine.dir.join("layout").display().to_string()
            ),
        )
        .unwrap();
        machine
    }

    fn bindings_file(&self) -> PathBuf {
        bindings::path(Some(self.dir.join("config").as_os_str()), None).unwrap()
    }

    /// The binding for `command`, its drive store the drive `local`'s store in
    /// the state directory, as the binary's is.
    fn bind(&self, command: For) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.bindings_file(),
            Some(&self.dir.join("home")),
            None,
            &self.repo.path,
            command,
            &timber_command::profiles::drive_store::drive::open::local(),
            &bindings::DriveStorePlace {
                state: self.state.join("timber"),
                accounts: None,
                job: None,
                start: std::sync::Arc::new(|| panic!("a test started a serving process")),
                cloud: None,
                run_registry: None,
            },
        )
    }

    /// `args` asked through `timber_command::run` over a binding made for
    /// `command` and let go after: the exit and what it printed.
    fn run(&self, command: For, args: &[&str]) -> (i32, String) {
        let binding = self.bind(command);
        let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .expect("the arguments parse");
        let mut out = Vec::new();
        let code = run(&cli, &binding, &self.repo.path, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// `bundle` written into the machine's directory; its path.
    fn written(&self, bundle: &Value) -> String {
        let digest = Digest::of(bundle.to_string().as_bytes());
        let path = self.dir.join(format!("yes-{}.sigstore.json", digest.hex()));
        fs::write(&path, bundle.to_string()).unwrap();
        path.to_str().unwrap().to_string()
    }

    /// The move of `channel` to 0.1.0 asked, signed on `device` and
    /// recorded with `timber promote --signed`: the record's exit and what
    /// it printed.
    fn moved_by(&self, stand_in: &StandIn, device: &mut Device, channel: &str) -> (i32, String) {
        let (code, printed) = self.run(
            For::Promote,
            &["promote", "0.1.0", "--to", channel, "--json"],
        );
        assert_eq!(code, 0, "{printed}");
        let answer: Value = serde_json::from_str(&printed).unwrap();
        let statement = answer["value"]["statement"]["payload"]
            .as_str()
            .unwrap_or_else(|| panic!("the ask answered no move: {answer}"));
        let path = self.written(&stand_in.yes(device, statement.as_bytes()));
        self.run(For::Promote, &["promote", "--signed", &path])
    }
}

#[test]
fn a_change_of_who_signs_stable_counts_once_chuck_signs_it() {
    let scratch = Scratch::new();
    scratch.named("agentplot/policy-signed");
    let stand_in = StandIn::start();
    let (mut chuck, mut alice) = (stand_in.device(CHUCK), stand_in.device(ALICE));
    let repo = scratch.repo.clone();
    repo.write(POLICY_FILE, &policy(&[]));
    repo.write(ROOT, &String::from_utf8(stand_in.root_bytes()).unwrap());
    repo.write("site/index.html", "<p>hello</p>");
    let first = Revision::new(repo.commit("feat: the site"));
    repo.write(POLICY_FILE, &policy(&[("alice", ALICE)]));
    let head = Revision::new(repo.commit("chore: alice signs for stable"));
    repo.git(&["tag", "v0.1.0", first.as_str()]);
    repo.git(&["push", "-q", "origin", MAIN, "v0.1.0"]);
    let machine = Machine::new(repo, scratch.path().join("a"), scratch.path().join("state"));
    {
        let binding = machine.bind(For::Promote).expect("the machine binds");
        let meta = IndexMeta::new(
            ComponentName::new("repository"),
            Version::new("0.1.0"),
            vec![],
        )
        .unwrap();
        let store = &binding.seams.store;
        let index = store.put_artifact(&Manifest::Index(meta)).unwrap().digest;
        store.name(&Name::new("v0.1.0"), &index, None).unwrap();
    }

    // The change adding alice waits, chuck its one counted approver, for
    // stable and for beta, neither naming approvers, so the members sign.
    let (code, printed) = machine.run(For::Policy, &["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert!(
        printed.contains("    signed for a person by any member that may claim a promotion"),
        "{printed}"
    );
    assert!(
        printed.contains(&format!("changes that wait at {head}")),
        "{printed}"
    );
    for channel in ["beta", "stable"] {
        assert!(
            printed.contains(&format!("  {channel} adds alice; signed by one of chuck")),
            "{printed}"
        );
    }

    // stable is bound to beta, so chuck, beta's one counted approver,
    // moves beta to 0.1.0 first.
    let (code, printed) = machine.moved_by(&stand_in, &mut chuck, "beta");
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("beta moved to 0.1.0"), "{printed}");

    // alice's move is refused at its record, naming the change.
    let (code, printed) = machine.moved_by(&stand_in, &mut alice, "stable");
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.contains("alice may not ask for stable"),
        "{printed}"
    );
    assert!(
        printed.contains(&format!("the change of its approvers at {head} waits")),
        "{printed}"
    );

    // chuck signs the statement timber policy answers, and it is held.
    let (code, printed) = machine.run(For::Policy, &["policy", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let answer: Value = serde_json::from_str(&printed).unwrap();
    let stable = answer["value"]["channels"]["value"]["in_force"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["channel"]["name"] == "stable")
        .unwrap_or_else(|| panic!("no stable: {answer}"))
        .clone();
    let statement = stable["counted"]["value"]["waits"]["statement"]["payload"]
        .as_str()
        .unwrap_or_else(|| panic!("no statement to sign: {answer}"));
    let path = machine.written(&stand_in.yes(&mut chuck, statement.as_bytes()));
    let (code, printed) = machine.run(For::Policy, &["policy", "--signed", &path]);
    assert_eq!(code, 0, "{printed}");
    // Neither names approvers, so each one's approvers are the members,
    // whom the same commit added alice to: the one signature counts for
    // both.
    assert!(printed.contains("it counts for beta, stable"), "{printed}");
    let (code, printed) = machine.run(For::Policy, &["policy"]);
    assert_eq!(code, 0, "{printed}");
    assert!(!printed.contains("changes that wait"), "{printed}");

    // alice's move is then recorded.
    let (code, printed) = machine.moved_by(&stand_in, &mut alice, "stable");
    assert_eq!(code, 0, "{printed}");
    assert!(printed.contains("stable moved to 0.1.0"), "{printed}");
    assert!(printed.contains(&format!("signed by {ALICE}")), "{printed}");
}
