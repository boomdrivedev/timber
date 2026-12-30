//! Why a result does not count, and the lines that would let it, over the
//! fake signer, whose listing of a computer's key a test scripts, and over
//! the real host key half where a signature must be good.

use serde_json::json;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};
use timber_fakes::form::{ran, ran_for, run, signed_by};
use timber_fakes::{FakePolicy, FakeSigner, Fault, SignerOp, Times};
use timber_seams::{AskedOf, BuildId, ChannelName, ComponentName, Signature, IN_TOTO};

use super::*;
use crate::names::{Asked, Own};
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
        machines: None,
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

/// The fakes' repository, which each run of a test names.
fn own() -> Own<impl Asked> {
    let taken = || Ok(timber_seams::Taken::default());
    Own::of((|| Ok(Some(timber_fakes::address())), taken))
}

/// The key of the build that each result is of.
const BUILD: &str = "b7e1";

/// A merge queue's statement that each of `checks` passed on [`BUILD`].
fn pass(checks: &[&str]) -> Vec<u8> {
    let passed: Vec<(&str, Outcome)> = checks.iter().map(|c| (*c, Outcome::Pass)).collect();
    ran("4f2a9c1", BUILD, &passed)
}

/// A pass of `check` that `id` signed on `fake`.
fn passed(fake: &FakeSigner, id: &str, check: &str) -> Envelope {
    fake.hold(&SignerId::new(id));
    signed_by(id, pass(&[check]))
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
    let envelope = passed(&fake, id, check);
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
        &own(),
        (&revision(), signers),
        Some(Requirement {
            claim: &required(check, asked),
            table: ACCEPTANCE_TABLE,
        }),
        Recorded {
            signer: &SignerId::new(id),
            check: &Check::new(check),
            build: &BuildId::new(BUILD),
            outcome: Outcome::Pass,
            envelope,
            replays: &[],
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
        "a result recorded under the name studio does not count: the policy at 4f2a9c1 lists no \
         key that made it. Compare the key on that computer first. \
         To name it, write under [signers.studio]: ssh = \"ssh-ed25519 AAAA\", \
         kinds = [\"verdict\"], checks = [\"cli:dist\"]; and under [acceptance]: \
         { kind = \"verdict\", check = \"cli:dist\", signers = [\"forge\", \"studio\"] }. \
         It counts for the landings after the one that writes it"
    );
}

/// The name that a result was recorded under is told on the one line of why it
/// does not count.
#[test]
fn uncounted_name_that_breaks_a_line_is_told_on_one() {
    let why = told_of(("a\n::error::b", DIST), &[forge()], &[forge()]).unwrap();
    let said = why.to_string();
    assert!(!said.contains(char::is_control), "{said:?}");
    let begins = |line: &str| line.trim_start().starts_with("::");
    assert!(!said.lines().any(begins), "{said}");
}

/// `studio` is listed under another key, by which the signature is none of
/// its own.
#[test]
fn uncounted_key_beside_a_table_with_another_gives_both_fingerprints_and_no_line() {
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
    assert_eq!((why.because, lines(&why)), (Because::OtherKey, vec![]));
    let of = |key: &PrivateKey| key.fingerprint(HashAlg::Sha256).to_string();
    assert_eq!(
        why.to_string(),
        format!(
            "a result recorded under the name studio does not count: the key {} made it, and \
             this is NOT the key listed for studio in the policy at 4f2a9c1, {}",
            of(&key),
            of(&other)
        )
    );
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

/// A result of another repository is told as that, and no line is given for
/// its signer, since none would let it count.
#[test]
fn uncounted_result_of_another_repository_names_both_and_gives_no_line() {
    let site = timber_seams::Address::parse("https://github.com/acme/site");
    let run = ran_for(site.as_ref(), "4f2a9c1", BUILD, &[(DIST, Outcome::Pass)]);
    let entry = studio(&[ClaimKind::Verdict], &[DIST]);
    for signers in [vec![entry], vec![]] {
        let fake = FakeSigner::new();
        fake.hold(&SignerId::new("studio"));
        fake.lists(&SignerId::new("studio"), KEY);
        let envelope = signed_by("studio", run.clone());
        let bound: Vec<Box<dyn Signer>> = vec![Box::new(fake)];
        let why = asked_over(bound, ("studio", DIST), &envelope, &signers, &signers).unwrap();
        assert_eq!((why.because, why.lines.len()), (Because::Repository, 0));
        let words = why.to_string();
        for address in ["https://github.com/acme/site", timber_fakes::ADDRESS] {
            assert!(words.contains(address), "{words}");
        }
    }
}

/// Whether `envelope`, recorded as a pass of [`DIST`] on [`BUILD`], counts by
/// `signers`, as the real key check tells it.
fn recorded(signers: &[NamedSigner], envelope: &Envelope, replays: &[Replay]) -> Told {
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(HostKey::at(0))];
    let result = Recorded {
        signer: &SignerId::new("studio"),
        check: &Check::new(DIST),
        build: &BuildId::new(BUILD),
        outcome: Outcome::Pass,
        envelope,
        replays,
    };
    result_by(&bound, signers, &own(), result).unwrap()
}

/// A pass of [`DIST`] signed by `key` in the signing name `namespace`.
fn signed(key: &PrivateKey, namespace: &str) -> Envelope {
    sealed(key, namespace, pass(&[DIST]))
}

fn sealed(key: &PrivateKey, namespace: &str, payload: Vec<u8>) -> Envelope {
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

/// A claim of each kind counts on the digest that its signed statement names,
/// and on no other, though a listed key signed it.
#[test]
fn tell_counts_a_claim_only_on_the_subject_that_its_statement_names() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(HostKey::at(0))];
    let (its, other) = (Digest::of(b"its own"), Digest::of(b"another"));
    for kind in [
        ClaimKind::Provenance,
        ClaimKind::Rebuild,
        ClaimKind::Test,
        ClaimKind::Link,
        ClaimKind::Promotion,
    ] {
        let claim = Claim {
            subject: its.clone(),
            kind,
            revision: revision(),
            build: None,
            body: json!({ "repository": null }),
        };
        let envelope = sealed(&key, NAMESPACE, claim.payload());
        let listed = [NamedSigner {
            verified_by: key.public_key().to_openssh().unwrap(),
            ..studio(&[kind], &[])
        }];
        for (on, counts) in [(&its, true), (&other, false)] {
            let told = tell(&bound, &listed, on, &envelope, Some(kind)).unwrap();
            assert_eq!(told.counts, counts, "{kind}");
            assert_eq!(told.made_by, Some(SignerId::new("studio")));
        }
    }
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
    for (namespace, checks, made, counts) in [
        (RESULT_NAMESPACE, DIST, true, true),
        (RESULT_NAMESPACE, "site:release", true, false),
        (NAMESPACE, DIST, false, false),
    ] {
        let envelope =
            signed(&key, namespace).changed(|held| held.signatures[0].signer = SignerId::new(""));
        let signers = [entry(&[checks])];
        let told = recorded(&signers, &envelope, &[]);
        let maker = made.then(|| SignerId::new("studio"));
        assert_eq!((told.made_by, told.counts), (maker, counts), "{namespace}");
    }
}

/// One key under two names counts by the one that may claim the check,
/// whichever the policy lists first.
#[test]
fn result_by_counts_a_key_under_two_names_by_the_one_that_claims_the_check() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let entry = |id: &str, kinds: &[ClaimKind], checks: &[&str]| NamedSigner {
        verified_by: key.public_key().to_openssh().unwrap(),
        ..listed(id, kinds, checks)
    };
    let studio = entry("studio", &[ClaimKind::Verdict], &[DIST]);
    let envelope = signed(&key, RESULT_NAMESPACE);
    for other in [
        entry("box", &[ClaimKind::Verdict], &["site:release"]),
        entry("box", &[ClaimKind::Report], &[DIST]),
    ] {
        for signers in [
            [other.clone(), studio.clone()],
            [studio.clone(), other.clone()],
        ] {
            let told = recorded(&signers, &envelope, &[]);
            assert_eq!(told.made_by, Some(SignerId::new("studio")));
            assert!(told.counts, "{told:?}");
        }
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
    let changed = signed(&key, RESULT_NAMESPACE).changed(|held| held.payload = b"changed".to_vec());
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
        assert!(why.to_string().contains(words), "{why}");
        assert!(why.to_string().contains("under the name studio"), "{why}");
    }
}

/// The policy lists nobody of the name: the line for the key that made the
/// result comes with its fingerprint, to compare on that computer first.
#[test]
fn uncounted_name_that_the_policy_does_not_list_gives_the_keys_fingerprint_first() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let envelope = signed(&key, RESULT_NAMESPACE);
    let bound: Vec<Box<dyn Signer>> = vec![Box::new(HostKey::at(0))];
    let forge = NamedSigner {
        verified_by: {
            let other = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
            other.public_key().to_openssh().unwrap()
        },
        ..forge()
    };
    let signers = [forge];
    let why = asked_over(bound, ("studio", DIST), &envelope, &signers, &signers).unwrap();
    assert_eq!(why.because, Because::Key);
    let made = key.fingerprint(HashAlg::Sha256).to_string();
    assert_eq!(why.made_with.as_deref(), Some(made.as_str()));
    let words = format!("It was made with {made}: compare it on that computer first");
    let said = why.to_string();
    let (first, line) = (said.find(&words), said.find("To name it"));
    assert!(first.is_some() && first < line, "{said}");
    assert_eq!(why.lines.len(), 4, "{said}");
}

/// What a check came to is what the signed statement says: words around it
/// that say otherwise make it count for nothing, with no line to write.
#[test]
fn result_by_counts_what_the_signed_statement_says_alone() {
    let key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap();
    let signers = [NamedSigner {
        verified_by: key.public_key().to_openssh().unwrap(),
        ..studio(&[ClaimKind::Verdict], &[DIST])
    }];
    let result = |check: &str, build: &str, outcome: &str, replayed: bool| json!({ "check": check, "key": build, "outcome": outcome, "replayed": replayed });
    let passes = result(DIST, BUILD, "pass", false);
    for (results, counts) in [
        (vec![passes.clone()], true),
        (
            vec![passes.clone(), result("lint", "a1", "fail", false)],
            true,
        ),
        (vec![passes, result(DIST, BUILD, "fail", false)], false),
        (vec![result(DIST, BUILD, "fail", false)], false),
        (vec![result("lint", BUILD, "pass", false)], false),
        (vec![result(DIST, "a1", "pass", false)], false),
        (vec![result(DIST, BUILD, "pass", true)], false),
    ] {
        let statement = run("c0ffee", "linux-x64", &results);
        let payload = serde_json::to_vec(&statement).unwrap();
        let envelope = sealed(&key, RESULT_NAMESPACE, payload);
        let told = recorded(&signers, &envelope, &[]);
        assert_eq!(told.counts, counts, "{results:?}");
        let bound: Vec<Box<dyn Signer>> = vec![Box::new(HostKey::at(0))];
        let why = asked_over(bound, ("studio", DIST), &envelope, &signers, &signers);
        let because = why.as_ref().map(|why| (why.because, lines(why)));
        let none = (!counts).then(|| (Because::Statement, vec![]));
        assert_eq!(because, none, "{results:?}");
    }
}

/// A pass of another commit counts through a replay that a signer which may
/// claim the check made, of the pass's own check, key and system.
#[test]
fn result_by_counts_a_replayed_pass_through_a_listed_signers_replay() {
    let [studios, unlisted] =
        [(); 2].map(|()| PrivateKey::random(&mut OsRng, Algorithm::Ed25519).unwrap());
    let signers = [NamedSigner {
        verified_by: studios.public_key().to_openssh().unwrap(),
        ..studio(&[ClaimKind::Verdict], &[DIST])
    }];
    let statement = |system: &str, check: &str, build: &str, replayed: bool| {
        let result =
            json!({ "check": check, "key": build, "outcome": "pass", "replayed": replayed });
        serde_json::to_vec(&run("c0ffee", system, &[result])).unwrap()
    };
    let pass = sealed(
        &studios,
        RESULT_NAMESPACE,
        statement("mac", DIST, BUILD, false),
    );
    let replay = |key: &PrivateKey, (system, check, build, replayed)| Replay {
        signer: SignerId::new("studio"),
        envelope: sealed(
            key,
            RESULT_NAMESPACE,
            statement(system, check, build, replayed),
        ),
        found: "a test".into(),
    };
    let its = ("mac", DIST, BUILD, true);
    for (replays, counts) in [
        (vec![], true),
        (vec![replay(&studios, its)], true),
        (vec![replay(&unlisted, its), replay(&studios, its)], true),
        (vec![replay(&unlisted, its)], false),
        (vec![replay(&studios, ("linux", DIST, BUILD, true))], false),
        (vec![replay(&studios, ("mac", "lint", BUILD, true))], false),
        (vec![replay(&studios, ("mac", DIST, "a1", true))], false),
        (vec![replay(&studios, ("mac", DIST, BUILD, false))], false),
    ] {
        let told = recorded(&signers, &pass, &replays);
        assert_eq!(told.counts, counts, "{replays:?}");
    }
}

#[test]
fn uncounted_by_a_profile_that_gives_no_listing_gives_no_line() {
    let fake = FakeSigner::new();
    let envelope = passed(&fake, "pool", DIST);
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
    let envelope = passed(&fake, "studio", DIST);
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
