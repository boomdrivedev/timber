//! Why a result does not count, and the lines that would let it, over the
//! fake signer, whose listing of a computer's key a test scripts, and over
//! the real host key half where a signature must be good.

use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_fakes::{FakePolicy, FakeSigner, Fault, SignerOp, Times};
use timber_seams::{AskedOf, BuildId, ChannelName, ComponentName, Signature, IN_TOTO};

use super::*;
use crate::profiles::signer::host_key::{pae, HostKey, NAMESPACE, RESULT_NAMESPACE};

const DIST: &str = "cli:dist";
const KEY: &str = "ssh-ed25519 AAAA";

fn revision() -> Revision {
    Revision::new("4f2a9c1")
}

fn listed(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
    }
}

fn forge() -> NamedSigner {
    listed("forge", &[ClaimKind::Verdict], &[DIST])
}

fn studio(kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
    listed("studio", kinds, checks)
}

/// A verdict of `check` required from `signers`.
fn required(check: &str, signers: &[NamedSigner]) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: signers.to_vec(),
        asked_of: AskedOf::Built,
    }
}

fn pass() -> Claim {
    Claim {
        subject: Digest::of(b"b7e1"),
        kind: ClaimKind::Verdict,
        revision: revision(),
        build: Some(BuildId::new("b7e1")),
        body: json!({ "outcome": "pass" }),
    }
}

/// A pass that `id` signed on `fake`.
fn passed(fake: &FakeSigner, id: &str) -> Envelope {
    let id = SignerId::new(id);
    fake.hold(&id);
    fake.sign(&pass(), &id).unwrap()
}

/// Why a pass of `check` by `id`, whose maker's key is [`KEY`], does not
/// count by `signers`, required of `asked`.
fn told_of(
    (id, check): (&str, &str),
    signers: &[NamedSigner],
    asked: &[NamedSigner],
) -> Option<Uncounted> {
    let fake = FakeSigner::new();
    fake.lists(&SignerId::new(id), KEY);
    let envelope = passed(&fake, id);
    asked_over(vec![Box::new(fake)], (id, check), &envelope, signers, asked)
}

fn asked_over(
    bound: Vec<Box<dyn Signer>>,
    (id, check): (&str, &str),
    envelope: &Envelope,
    signers: &[NamedSigner],
    asked: &[NamedSigner],
) -> Option<Uncounted> {
    uncounted(
        &bound,
        (&revision(), signers),
        Some(Requirement {
            claim: &required(check, asked),
            table: ACCEPTANCE_TABLE,
        }),
        Recorded {
            signer: &SignerId::new(id),
            check: &Check::new(check),
            envelope,
        },
    )
}

fn lines(uncounted: &Uncounted) -> Vec<(&str, &str)> {
    uncounted
        .lines
        .iter()
        .map(|l| (l.table.as_str(), l.line.as_str()))
        .collect()
}

#[test]
fn uncounted_key_that_no_entry_lists_gives_its_table_and_the_requirement() {
    let why = told_of(("studio", DIST), &[forge()], &[forge()]).unwrap();
    assert_eq!(why.because, Because::Key);
    assert_eq!(
        lines(&why),
        [
            ("[signers.studio]", "ssh = \"ssh-ed25519 AAAA\""),
            ("[signers.studio]", "kinds = [\"verdict\"]"),
            ("[signers.studio]", "checks = [\"cli:dist\"]"),
            (
                "[acceptance]",
                "{ kind = \"verdict\", check = \"cli:dist\", signers = [\"forge\", \"studio\"] }"
            ),
        ]
    );
    assert_eq!(
        why.to_string(),
        "the result by studio does not count: the policy at 4f2a9c1 lists no key that made it. \
         To name it, write under [signers.studio]: ssh = \"ssh-ed25519 AAAA\", \
         kinds = [\"verdict\"], checks = [\"cli:dist\"]; and under [acceptance]: \
         { kind = \"verdict\", check = \"cli:dist\", signers = [\"forge\", \"studio\"] }. \
         It counts for the landings after the one that writes it"
    );
}

/// `studio` is listed under another key, by which the signature is none of
/// its own.
#[test]
fn uncounted_key_beside_a_table_with_another_gives_the_key_alone() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let other = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let ssh = |key: &PrivateKey| key.public_key().to_openssh().unwrap();
    let of_other = NamedSigner {
        verified_by: ssh(&other),
        ..studio(&[ClaimKind::Verdict], &[DIST])
    };
    let envelope = signed(&key, RESULT_NAMESPACE);
    let signers = [of_other];
    let bound = || -> Vec<Box<dyn Signer>> { vec![Box::new(HostKey::at(0))] };
    let why = asked_over(bound(), ("studio", DIST), &envelope, &signers, &signers).unwrap();
    assert_eq!(why.because, Because::Key);
    let line = format!("ssh = \"{}\"", ssh(&key));
    assert_eq!(lines(&why), [("[signers.studio]", line.as_str())]);
}

#[test]
fn uncounted_kind_gives_the_kinds_with_a_verdict_added() {
    let entry = studio(&[ClaimKind::Report], &[DIST]);
    let why = told_of(
        ("studio", DIST),
        std::slice::from_ref(&entry),
        std::slice::from_ref(&entry),
    )
    .unwrap();
    assert_eq!(why.because, Because::Kind);
    assert_eq!(
        lines(&why),
        [("[signers.studio]", "kinds = [\"report\", \"verdict\"]")]
    );
    let neither = studio(&[ClaimKind::Report], &[]);
    let why = told_of(
        ("studio", DIST),
        std::slice::from_ref(&neither),
        std::slice::from_ref(&neither),
    )
    .unwrap();
    assert_eq!(why.because, Because::Kind);
    assert_eq!(why.lines.len(), 2, "{why}");
}

#[test]
fn uncounted_check_gives_the_checks_with_it_added_and_no_key() {
    let entry = studio(&[ClaimKind::Verdict], &["site:release"]);
    let why = told_of(
        ("studio", DIST),
        std::slice::from_ref(&entry),
        std::slice::from_ref(&entry),
    )
    .unwrap();
    assert_eq!(why.because, Because::Check);
    assert_eq!(
        lines(&why),
        [(
            "[signers.studio]",
            "checks = [\"site:release\", \"cli:dist\"]"
        )]
    );
}

/// A signer that lacks the check and that the requirement does not name
/// takes both lines; one that lacks its name there alone takes that one.
#[test]
fn uncounted_signer_missing_from_the_requirement_gives_its_line_too() {
    let entry = studio(&[ClaimKind::Verdict], &["site:release"]);
    let why = told_of(("studio", DIST), &[forge(), entry], &[forge()]).unwrap();
    assert_eq!(why.because, Because::Check);
    assert_eq!(why.lines.len(), 2, "{why}");
    assert_eq!(why.lines[1].table, "[acceptance]");

    let entry = studio(&[ClaimKind::Verdict], &[DIST]);
    let why = told_of(("studio", DIST), &[forge(), entry], &[forge()]).unwrap();
    assert_eq!(why.because, Because::Requirement);
    assert_eq!(why.lines.len(), 1, "{why}");
    assert!(
        why.lines[0].line.contains("[\"forge\", \"studio\"]"),
        "{why}"
    );
}

#[test]
fn uncounted_is_none_of_a_result_that_counts() {
    let entry = studio(&[ClaimKind::Verdict], &[DIST]);
    assert_eq!(
        told_of(
            ("studio", DIST),
            std::slice::from_ref(&entry),
            std::slice::from_ref(&entry)
        ),
        None
    );
}

/// [`pass`] signed by `key` in the signing name `namespace`.
fn signed(key: &PrivateKey, namespace: &str) -> Envelope {
    let payload = pass().payload();
    let sig = key
        .sign(namespace, HashAlg::Sha512, &pae(IN_TOTO, &payload))
        .and_then(|sig| sig.to_pem(LineEnding::LF))
        .unwrap();
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new("studio"),
            keyid: String::new(),
            sig: sig.into_bytes(),
            material: None,
        },
    )
}

/// The one rule, over entries that the caller hands in: the signing name,
/// the check and the entry's key decide, and never the name, here none, that
/// the envelope gives its signer.
#[test]
fn result_by_counts_a_listed_key_in_the_merge_queues_name_alone() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let entry = |checks: &[&str]| NamedSigner {
        verified_by: key.public_key().to_openssh().unwrap(),
        ..studio(&[ClaimKind::Verdict], checks)
    };
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(HostKey::at(0))];
    for (namespace, checks, made, counts) in [
        (RESULT_NAMESPACE, DIST, true, true),
        (RESULT_NAMESPACE, "site:release", true, false),
        (NAMESPACE, DIST, false, false),
    ] {
        let mut envelope = signed(&key, namespace);
        envelope.signatures[0].signer = SignerId::new("");
        let signers = [entry(&[checks])];
        let told = result_by(&bound, &signers, &Check::new(DIST), &envelope).unwrap();
        let maker = made.then(|| SignerId::new("studio"));
        assert_eq!((told.made_by, told.counts), (maker, counts), "{namespace}");
    }
}

#[test]
fn uncounted_signing_name_and_a_signature_not_good_give_no_line() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let entry = NamedSigner {
        verified_by: key.public_key().to_openssh().unwrap(),
        ..studio(&[ClaimKind::Verdict], &[DIST])
    };
    let of_timbers = signed(&key, NAMESPACE);
    let changed = Envelope {
        payload: b"changed".to_vec(),
        ..signed(&key, RESULT_NAMESPACE)
    };
    for (envelope, because, words) in [
        (
            of_timbers,
            Because::SigningName,
            "merge queue's signing name",
        ),
        (changed, Because::Key, "lists no signer that made it"),
    ] {
        let signers = [entry.clone()];
        let bound: Vec<Box<dyn Signer>> = vec![Box::new(HostKey::at(0))];
        let why = asked_over(bound, ("studio", DIST), &envelope, &signers, &[forge()]).unwrap();
        assert_eq!((why.because, lines(&why)), (because, vec![]));
        assert!(why.to_string().ends_with(words), "{why}");
        assert!(why.to_string().contains("by studio"), "{why}");
    }
}

#[test]
fn uncounted_by_a_profile_that_gives_no_listing_gives_no_line() {
    let fake = FakeSigner::new();
    let envelope = passed(&fake, "pool");
    let why = asked_over(
        vec![Box::new(fake)],
        ("pool", DIST),
        &envelope,
        &[forge()],
        &[forge()],
    )
    .unwrap();
    assert_eq!((why.because, lines(&why)), (Because::Key, vec![]));
}

/// An entry that could not be asked may be the one that made the result.
#[test]
fn uncounted_is_none_where_an_entry_could_not_be_asked() {
    let fake = FakeSigner::new();
    let envelope = passed(&fake, "studio");
    let not = Fault::Unreadable("no answer".into());
    fake.fault(SignerOp::Verify, not, Times::Once);
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(fake)];
    let why = asked_over(bound, ("studio", DIST), &envelope, &[forge()], &[forge()]);
    assert_eq!(why, None);
}

/// The names and the check come from a ref and a record: each line is one
/// that TOML reads back as the name it was given.
#[test]
fn uncounted_lines_of_names_out_of_the_bare_form_parse_as_toml() {
    for (id, check) in [("mac studio", DIST), ("a]\n[b.\"c", "x\"]\ny = [\"")] {
        let why = told_of((id, check), &[forge()], &[forge()]).unwrap();
        let mut file = String::new();
        for PolicyLine { table, line } in &why.lines {
            if !file.contains(&format!("{table}\n")) {
                file.push_str(&format!("{table}\n"));
            }
            let entry = line.starts_with('{');
            let line = if entry {
                format!("require = [{line}]")
            } else {
                line.clone()
            };
            file.push_str(&format!("{line}\n"));
        }
        let read: toml::Table = file.parse().unwrap_or_else(|e| panic!("{file}: {e}"));
        let entry = &read["signers"][id];
        assert_eq!(entry["ssh"].as_str(), Some(KEY));
        assert_eq!(entry["checks"][0].as_str(), Some(check));
        let asked = &read["acceptance"]["require"][0];
        assert_eq!(asked["check"].as_str(), Some(check));
        assert_eq!(asked["signers"][1].as_str(), Some(id));
    }
    let why = told_of(("mac studio", DIST), &[forge()], &[forge()]).unwrap();
    assert_eq!(why.lines[0].table, "[signers.\"mac studio\"]");
}

#[test]
fn uncounted_requirement_of_a_channel_is_under_its_own_table() {
    let policy = FakePolicy::new();
    let name = || ChannelName::new("live");
    for (component, table) in [
        (None, "[channels.live]"),
        (Some("shop"), "[channels.shop.live]"),
    ] {
        let channel = ChannelId::new(component.map(ComponentName::new), name());
        assert_eq!(channel_table(&policy, &revision(), &channel), table);
    }
}
