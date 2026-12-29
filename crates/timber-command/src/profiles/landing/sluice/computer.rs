//! A release on what a team's own computer, `studio`, signed: a run record
//! in sluice's form, signed here by a fresh key as `ssh-keygen -Y sign -n
//! sluice-run` signs one and read by this landing's own reader; the policy's
//! `[signers]`, `[acceptance]` and `beta` read from the text of a
//! `.config/timber.toml` by the policy file's own reader; and the key told
//! by the host key profile bound verify-only, as every host binds it
//! (a-claim-counts-only-through-a-signer-the-policy-names,
//! each-check-of-a-move-works-out-the-acceptance). Every other seam is a
//! fake, and the world is [`super::followed`]'s.

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_conformance::world::{one_component_declared, FakeWorld, FILE, HOST, TARGET, WHEN};
use timber_core::{
    apply, cache_name_at, follow_publish, publish, After, ApplyAsk, Ask, FollowPublish, Promoted,
    Published,
};
use timber_seams::{
    AgentRules, Asker, Audience, Branch, BuildId, BuildTask, Cause, ChannelName, ComponentName,
    Declarations, DeclaredInstallation, Digest, DriveStore, Ecosystem, Envelope, Executor,
    InstallationName, Moved, Origin, Outcome, OutputName, Promotion, Revision, Satisfied, Seam,
    SeamError, SeamResult, Seams, Signature, SignerId, Source, Store, TargetProfile, TargetTable,
    Verdict, Version, Why, IN_TOTO, REPOSITORY_COMPONENT,
};
use timber_verify::policy::{Givens, Parsed, ReadFrom};
use timber_verify::profiles::signer::host_key::{pae, NAMESPACE, RESULT_NAMESPACE};

use super::followed::{beta, followed, published};
use super::records;
use crate::profiles::signer::host_key::HostKey;

/// The computer's name: its signer's, and its ref's.
pub(super) const STUDIO: &str = "studio";

/// The system that the computer runs on.
const SYSTEM: &str = "darwin-arm64";

/// The one archive, and the task that makes it.
pub(super) const ARCHIVE: (&str, &str) = ("cli.tar.gz", "cli:dist");

/// The computer's key.
pub(super) struct Computer(PrivateKey);

impl Computer {
    pub(super) fn new() -> Computer {
        Computer(PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap())
    }

    /// The key kept at a file of `dir`, as a host keeps its own; its path.
    fn kept(&self, dir: &Path) -> PathBuf {
        let path = dir.join("signing");
        let text = self.0.to_openssh(LineEnding::LF).unwrap();
        std::fs::write(&path, text.as_bytes()).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        path
    }

    /// The key as a policy's `ssh` line lists it.
    pub(super) fn ssh(&self) -> String {
        self.0.public_key().to_openssh().unwrap()
    }

    /// The armored signature of `payload`, an in-toto statement, in the
    /// signing name `namespace`.
    pub(super) fn sig(&self, namespace: &str, payload: &[u8]) -> String {
        self.0
            .sign(namespace, HashAlg::Sha512, &pae(IN_TOTO, payload))
            .and_then(|sig| sig.to_pem(LineEnding::LF))
            .unwrap()
    }

    /// [`record_on`](Computer::record_on) the computer's own system.
    pub(super) fn record(
        &self,
        name: &str,
        namespace: &str,
        combination: &str,
        results: &[serde_json::Value],
    ) -> records::Held {
        self.record_on(SYSTEM, (name, namespace), combination, results)
    }

    /// The record of a run of `results` for `combination` on `system`, signed in `namespace` and found under `name`'s ref, as this
    /// landing's own reader reads it.
    pub(super) fn record_on(
        &self,
        system: &str,
        (name, namespace): (&str, &str),
        combination: &str,
        results: &[serde_json::Value],
    ) -> records::Held {
        let statement = records::tests::statement(combination, system, results);
        let payload = serde_json::to_vec(&statement).unwrap();
        let sig = self.sig(namespace, &payload);
        let bytes = serde_json::to_vec(&json!({
            "payload": STANDARD.encode(&payload),
            "payloadType": IN_TOTO,
            "signatures": [{ "keyid": name, "sig": STANDARD.encode(sig), "signer": name }],
        }))
        .unwrap();
        let source = Source::new(Seam::Landing, "sluice");
        let path = format!("{combination}/{system}/0123456789abcdef.json");
        records::Held {
            signer: name.into(),
            record: records::record(&source, "origin", name, &path, &bytes).unwrap(),
            path,
        }
    }

    /// The verdict of the archive's task that this landing reads from the
    /// record of `studio`'s run of `revision`, signed in `namespace`.
    fn verdict(&self, namespace: &str, revision: &Revision) -> Verdict {
        let key = Digest::of(revision.as_str().as_bytes()).hex().to_string();
        let results = [json!({ "check": ARCHIVE.1, "key": key, "outcome": "pass" })];
        let combination = revision.as_str();
        let held = self.record(STUDIO, namespace, combination, &results);
        let mut verdicts = records::verdicts("origin", combination, &[held], || {
            panic!("no result was replayed")
        })
        .unwrap();
        assert_eq!(verdicts.len(), 1);
        verdicts.remove(0)
    }
}

/// `studio`'s table with `ssh`, for `kinds` and a verdict of `check`.
pub(super) fn studios(ssh: &str, kinds: &str, check: &str) -> String {
    format!("[signers.studio]\nssh = \"{ssh}\"\nkinds = {kinds}\nchecks = [\"{check}\"]\n")
}

/// A policy file: main's CI job, which publishes and moves `beta`, the
/// pool's workflow `forge`, `studio`'s table where there is one, and the
/// archive's verdict required of `forge` or, where it has a table, `studio`.
pub(super) fn policy(studio: &str) -> String {
    let signers = if studio.is_empty() {
        "[\"forge\"]"
    } else {
        "[\"forge\", \"studio\"]"
    };
    let workflows = "https://github.com/acme/cli/.github/workflows";
    format!(
        "[signers.{HOST}]\n\
         workflow = \"{workflows}/timber.yml@refs/heads/main\"\n\
         kinds = [\"provenance\", \"promotion\"]\n\n\
         [signers.forge]\n\
         workflow = \"{workflows}/sluice.yml@refs/heads/main\"\n\
         kinds = [\"verdict\"]\n\
         checks = [\"{task}\"]\n\n\
         {studio}\n\
         [acceptance]\n\
         require = [\n  \
         {{ kind = \"provenance\", signers = [\"{HOST}\"] }},\n  \
         {{ kind = \"verdict\", check = \"{task}\", signers = {signers} }},\n]\n",
        task = ARCHIVE.1,
    )
}

/// The repository's one component, its one archive made by its task.
fn one_archive() -> Declarations {
    let mut declared = one_component_declared();
    let (output, task) = (OutputName::new(ARCHIVE.0), BuildTask::new(ARCHIVE.1));
    declared.components[0].outputs = vec![output.clone()];
    declared.tasks = BTreeMap::from([(output.clone(), task)]);
    declared.projections.insert(
        ComponentName::new(REPOSITORY_COMPONENT),
        BTreeMap::from([(output, Ecosystem::new(FILE))]),
    );
    declared
}

/// The policy at `revision` is `text`, as the policy file's reader reads it.
pub(super) fn holds(world: &FakeWorld, revision: &Revision, text: &str) {
    let from = ReadFrom::Revision(revision.clone());
    let text = Some(text.as_bytes().to_vec());
    let read = Parsed::new(from, Givens::shipped().unwrap(), text, &|_| Ok(None)).unwrap();
    let fake = &world.fakes.policy;
    fake.signers_at(revision, &read.signers());
    for audience in [Audience::Acceptance, Audience::Channel(beta())] {
        let required = read.policy_for(&audience).unwrap();
        fake.require_at(revision, audience, required);
    }
}

/// The world's start and head under the policy `text`, the head landed and
/// judged by the start's; `beta` follows each publish.
pub(super) fn under(text: &str) -> FakeWorld {
    let world = FakeWorld::new();
    world.fakes.policy.declares(one_archive());
    world.fakes.policy.auto(&beta(), false);
    for revision in [&world.start, &world.head] {
        holds(&world, revision, text);
    }
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    world
}

/// The world's seams, the host key profile bound verify-only.
pub(super) fn seams(world: &FakeWorld) -> Seams {
    let mut seams = world.seams();
    seams.signers.push(Box::new(HostKey::verifying()));
    seams
}

/// `revision` published on `verdict`, which the landing recorded for it,
/// and `beta`'s answer to the version; or the publish's refusal.
fn released(world: &FakeWorld, revision: &Revision, verdict: &Verdict) -> SeamResult<After> {
    let verdicts = std::slice::from_ref(verdict);
    let landing = &world.fakes.landing;
    landing.verdict(revision, verdict.clone());
    world.pushed(verdicts);
    world.outputs(revision, &[(ARCHIVE.0, Outcome::Pass)]);
    let seams = seams(world);
    let ask = world.ask(revision);
    let mut answered = timber_core::publish(&seams, &world.history(), &ask).unwrap();
    let version = answered.components.remove(0).1?;
    let Published::Version { version, .. } = version else {
        panic!("{revision} is a new version")
    };
    followed(world, &seams, version.as_str(), None)
}

/// The claims that `beta`'s move counted.
fn counted(answer: SeamResult<After>) -> Vec<Digest> {
    match answer {
        Ok(After::Promoted(Promoted::Moved { policy, .. })) => policy.claims,
        other => panic!("beta did not move: {other:?}"),
    }
}

/// The words of the refusal of a version whose archive no result that counts
/// made, `beta` where it was.
fn refused(world: &FakeWorld, answer: SeamResult<After>) -> String {
    let refusal = match answer {
        Err(SeamError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!(refusal.why, Why::Said);
    let chain = world.fakes.drive_store.chain(&beta());
    assert!(matches!(chain, Err(SeamError::Absent(_))), "beta moved");
    let said = refusal.said.unwrap();
    let of_it = format!(
        "{} is made by {}, and no pass of it counts",
        ARCHIVE.0, ARCHIVE.1
    );
    assert!(said.contains(&of_it), "{said}");
    let named = "a result recorded under the name studio does not count";
    assert!(said.contains(named), "{said}");
    said
}

// Requirement: A result that a listed computer signed counts as a
// workflow's does

/// The head is published and `beta` moves to its version, counting
/// `studio`'s result.
#[test]
fn a_listed_computers_result_is_released() {
    let studio = Computer::new();
    let world = under(&policy(&studios(&studio.ssh(), "[\"verdict\"]", ARCHIVE.1)));
    let verdict = studio.verdict(RESULT_NAMESPACE, &world.head);
    let claims = counted(released(&world, &world.head, &verdict));
    assert!(claims.contains(&verdict.envelope.digest()), "{claims:?}");
}

// Requirement: The refusal gives the line that would name the signer

/// `text` with each line that the refusal `said` gives written into it:
/// each key under its table, and the requirement in place of the one of its
/// kind and check.
fn with_the_lines(text: &str, said: &str) -> String {
    let given = said.split_once("To name it, write under ").unwrap().1;
    let given = given.split_once(". It counts for").unwrap().0;
    let mut file: toml::Table = text.parse().unwrap();
    for lines in given.split("; and under ") {
        let (table, lines) = lines.split_once(": ").unwrap();
        if table == "[acceptance]" {
            let entry: toml::Table = format!("entry = {lines}").parse().unwrap();
            let entry = entry["entry"].clone();
            let required = file["acceptance"]["require"].as_array_mut().unwrap();
            let same = |held: &toml::Value| {
                held["kind"] == entry["kind"] && held.get("check") == entry.get("check")
            };
            let place = required.iter().position(same).unwrap();
            required[place] = entry;
        } else {
            // The words give the keys in one line, as an inline table does.
            let written: toml::Table = format!("{table}\nkeys = {{ {lines} }}").parse().unwrap();
            for (name, held) in written["signers"].as_table().unwrap() {
                let signers = file["signers"].as_table_mut().unwrap();
                let entry = signers
                    .entry(name.clone())
                    .or_insert(toml::Value::Table(toml::Table::new()));
                let keys = held["keys"].as_table().unwrap().clone();
                entry.as_table_mut().unwrap().extend(keys);
            }
        }
    }
    toml::to_string(&file).unwrap()
}

/// One landing more, judged by `judging`'s policy and holding `text`.
pub(super) fn lands(world: &FakeWorld, judging: &Revision, text: &str, file: &str) -> Revision {
    let revision = world
        .repo()
        .commit(&[(file, "more")], "feat: the site grows more");
    world.repo().push();
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &revision, judging);
    holds(world, &revision, text);
    revision
}

/// The key taken out: the refusal gives its table and the requirement. A
/// landing writes them, and the next one's result, by the same key, is
/// released.
#[test]
fn refused_with_the_key_taken_out_and_released_once_its_lines_are_written() {
    let studio = Computer::new();
    let text = policy("");
    let world = under(&text);
    let verdict = studio.verdict(RESULT_NAMESPACE, &world.head);
    let said = refused(&world, released(&world, &world.head, &verdict));
    let ssh = format!("[signers.studio]: ssh = \"{}\"", studio.ssh());
    assert!(said.contains(&ssh), "{said}");
    assert!(said.contains("signers = [\"forge\", \"studio\"]"), "{said}");

    let mended = with_the_lines(&text, &said);
    let writes_them = lands(&world, &world.head, &mended, "site/one.html");
    let next = lands(&world, &writes_them, &mended, "site/two.html");
    let verdict = studio.verdict(RESULT_NAMESPACE, &next);
    let claims = counted(released(&world, &next, &verdict));
    assert!(claims.contains(&verdict.envelope.digest()), "{claims:?}");
}

#[test]
fn refused_with_another_checks_name_gives_the_checks() {
    let studio = Computer::new();
    let listed = studios(&studio.ssh(), "[\"verdict\"]", "site:release");
    let world = under(&policy(&listed));
    let verdict = studio.verdict(RESULT_NAMESPACE, &world.head);
    let said = refused(&world, released(&world, &world.head, &verdict));
    let line = "write under [signers.studio]: checks = [\"site:release\", \"cli:dist\"]. ";
    assert!(said.contains(line), "{said}");
    assert!(!said.contains("ssh = "), "{said}");
}

#[test]
fn refused_with_the_result_in_timbers_own_name_gives_no_line() {
    let studio = Computer::new();
    let listed = studios(&studio.ssh(), "[\"verdict\"]", ARCHIVE.1);
    let world = under(&policy(&listed));
    let verdict = studio.verdict(NAMESPACE, &world.head);
    let said = refused(&world, released(&world, &world.head, &verdict));
    assert!(said.contains("the merge queue's signing name"), "{said}");
    assert!(!said.contains("write under"), "{said}");
}

// Requirement: A key listed for results moves no channel

/// The installation that follows `beta`.
pub(super) fn site() -> DeclaredInstallation {
    DeclaredInstallation {
        name: InstallationName::new("site"),
        channel: beta(),
        waits: false,
        approvers: vec![],
        target: Some(TargetTable {
            profile: TargetProfile::new(TARGET),
            settings: json!({}),
            definition: None,
        }),
        applied_by: None,
        setup: vec![],
        address: None,
        agents: AgentRules::default(),
    }
}

/// An apply refuses `beta`'s first move, a promotion of the head's version
/// that `studio`, listed for `kinds`, signed in `namespace`, as made by none
/// of the channel's `promoters`, and applies nothing.
fn moves_nothing(namespace: &str, kinds: &str, promoters: &[&str]) {
    let studio = Computer::new();
    let world = under(&policy(&studios(&studio.ssh(), kinds, ARCHIVE.1)));
    let verdict = studio.verdict(RESULT_NAMESPACE, &world.head);
    world.fakes.landing.verdict(&world.head, verdict.clone());
    world.pushed(std::slice::from_ref(&verdict));
    world.outputs(&world.head, &[(ARCHIVE.0, Outcome::Pass)]);
    let seams = seams(&world);
    let Published::Version { version, index, .. } = published(&world, &seams) else {
        panic!("the head is a new version")
    };
    let payload = first_move(&world, version, index);
    let envelope = Envelope::signed(
        IN_TOTO,
        payload.clone(),
        Signature {
            signer: SignerId::new(STUDIO),
            keyid: String::new(),
            sig: studio.sig(namespace, &payload).into_bytes(),
            material: None,
        },
    );
    let drive_store = &world.fakes.drive_store;
    drive_store.append(&beta(), &envelope, None).unwrap();
    world.fakes.policy.declares_at(&world.head, site());

    let ask = ApplyAsk {
        branch: world.main.clone(),
        component: None,
        installation: InstallationName::new("site"),
        signer: SignerId::new(HOST),
        at: WHEN,
    };
    let refusal = match apply(&seams, &world.history(), &ask) {
        Err(SeamError::Refused(refusal)) => refusal,
        other => panic!("the apply was not refused: {other:?}"),
    };
    let not_promoter = Why::NotPromoter {
        channel: beta(),
        signer: SignerId::new(STUDIO),
        promoters: promoters.iter().map(|id| SignerId::new(*id)).collect(),
    };
    assert_eq!(refusal.why, not_promoter);
}

/// What a claim of the world's repository names.
pub(super) fn origin() -> Origin {
    Origin {
        address: Some(timber_fakes::address()),
        branch: Some(Branch::new("main")),
    }
}

/// The statement of the policy's move of `beta` from nothing to `version`.
fn first_move(world: &FakeWorld, version: Version, index: Digest) -> Vec<u8> {
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        component: ComponentName::new(REPOSITORY_COMPONENT),
        to: Moved {
            version,
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asker: Asker::Ci,
        cause: Some(Cause::Publish {
            revision: world.head.clone(),
            index,
        }),
        executor: None,
        policy: Satisfied {
            revision: world.head.clone(),
            claims: vec![],
        },
        at: WHEN,
    };
    let claim = promotion.claim(world.head.clone());
    claim.naming(&origin(), None).payload()
}

/// `studio` may claim a promotion, and signed this one as a result.
#[test]
fn moves_nothing_by_a_promotion_signed_as_a_result() {
    moves_nothing(
        RESULT_NAMESPACE,
        "[\"verdict\", \"promotion\"]",
        &[HOST, STUDIO],
    );
}

#[test]
fn moves_nothing_by_a_key_listed_for_verdicts_alone() {
    moves_nothing(NAMESPACE, "[\"verdict\"]", &[HOST]);
}

// Requirement: A move the policy makes is signed by an executor that the
// channel's policy trusts

/// The policy of one computer that runs each check, builds each version,
/// moves `beta` and applies, with no workflow in it.
fn of_one_computer(studio: &Computer) -> String {
    let kinds = "[\"verdict\", \"provenance\", \"promotion\", \"report\"]";
    format!(
        "{}\n\
         [acceptance]\n\
         require = [\n  \
         {{ kind = \"provenance\", signers = [\"{STUDIO}\"] }},\n  \
         {{ kind = \"verdict\", check = \"{}\", signers = [\"{STUDIO}\"] }},\n]\n",
        studios(&studio.ssh(), kinds, ARCHIVE.1),
        ARCHIVE.1,
    )
}

/// The archive as a run on `studio` pushed it, its result signed by the
/// computer's key as `name`, and `world`'s landed head naming that result.
fn archive_named(world: &FakeWorld, studio: &Computer, name: &str) {
    let head = &world.head;
    let key = Digest::of(b"the archive's inputs").hex().to_string();
    let store = &world.fakes.store;
    let archive = store.put_bytes(b"the archive").unwrap().digest;
    let entry = cache_name_at(&BuildId::new(key.as_str()), &archive);
    store.name(&entry, &archive, None).unwrap();
    let result = json!({
        "check": ARCHIVE.1,
        "key": key,
        "outcome": "pass",
        "files": { format!("{key}.tar.gz"): archive.hex() },
    });
    let record = studio.record(name, RESULT_NAMESPACE, head.as_str(), &[result]);
    let verdicts = records::verdicts("origin", head.as_str(), &[record], || {
        panic!("no result was replayed")
    })
    .unwrap();
    let [verdict] = <[Verdict; 1]>::try_from(verdicts).unwrap();
    world.names_result(head, &verdict);
    world.fakes.landing.verdict(head, verdict);
    world.outputs(head, &[(ARCHIVE.0, Outcome::Pass)]);
}

/// One computer, and no forge: `studio`'s key signs the result that the
/// landing commit names, the provenance of the file that this result pushed,
/// and `beta`'s move to the version, and an apply that knows the key by the
/// policy's text alone runs it
/// (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch,
/// a-channels-policy-says-which-executors-it-trusts).
#[test]
fn one_computer_builds_moves_and_applies_a_version() {
    let (studio, dir) = (Computer::new(), tempfile::tempdir().unwrap());
    let world = under(&of_one_computer(&studio));
    // The policy's text lists each signer, and the fake adds none to them.
    world.fakes.policy.makers(&[]);
    let head = &world.head;

    archive_named(&world, &studio, STUDIO);

    // The one signer bound is the computer's own key.
    let signer = SignerId::new(STUDIO);
    let mut seams = world.seams();
    seams.signers = vec![Box::new(HostKey::new(
        signer.clone(),
        studio.kept(dir.path()),
    ))];
    let ask = Ask {
        signer: signer.clone(),
        ..world.ask(head)
    };
    let mut answered = publish(&seams, &world.history(), &ask).unwrap().components;
    let Published::Version { version, index, .. } = answered.remove(0).1.unwrap() else {
        panic!("the head is a new version")
    };

    let ask = FollowPublish {
        signer: signer.clone(),
        ..world.follow_ask(version.as_str(), None)
    };
    let mut answered = follow_publish(&seams, &world.history(), &ask)
        .unwrap()
        .channels;
    let (channel, moved) = answered.remove(0);
    assert_eq!(channel, beta());
    assert!(
        matches!(&moved, Ok(After::Promoted(Promoted::Moved { .. }))),
        "beta did not move: {moved:?}"
    );
    let chain = world.fakes.drive_store.chain(&beta()).unwrap().claims;
    let claim = timber_seams::Claim::from_envelope(&chain[0]).unwrap();
    let made = Promotion::of(&claim).unwrap();
    assert_eq!(made.asker, Asker::Ci);
    assert_eq!(made.executor, Some(Executor::open(&signer)));

    world.fakes.policy.declares_at(head, site());
    let ask = ApplyAsk {
        branch: world.main.clone(),
        component: None,
        installation: InstallationName::new("site"),
        signer: signer.clone(),
        at: WHEN,
    };
    let applied = apply(&seams, &world.history(), &ask).unwrap();
    assert!(applied.applied, "the target was handed nothing");
    assert_eq!((applied.version, applied.index), (version, index));
    assert_eq!((applied.asker, applied.signer), (Asker::Ci, signer));
    assert_eq!(applied.member, None);
}

/// A signature's name is covered by no signature, so a result that a listed
/// key signed under another's name is refused naming both.
#[test]
fn a_result_signed_under_another_signers_name_is_refused() {
    let studio = Computer::new();
    let world = under(&of_one_computer(&studio));
    world.fakes.policy.makers(&[]);
    archive_named(&world, &studio, "box");
    let dir = tempfile::tempdir().unwrap();
    let signer = SignerId::new(STUDIO);
    let mut seams = world.seams();
    seams.signers = vec![Box::new(HostKey::new(
        signer.clone(),
        studio.kept(dir.path()),
    ))];
    let ask = Ask {
        signer,
        ..world.ask(&world.head)
    };
    let mut answered = publish(&seams, &world.history(), &ask).unwrap().components;
    let Err(not @ SeamError::Refused(_)) = answered.remove(0).1 else {
        panic!("a result under another signer's name was taken")
    };
    let words = not.to_string();
    let why = "its signature names the signer box, and studio made it";
    assert!(words.contains(why), "{words}");
}
