//! The verify group: which named signer made each attestation on a
//! version, and whether it counts, as far as verify's answer goes for a
//! verdict from a signer the policy does not name and for a version
//! published with no verdict
//! (the-suites-register-names-each-uncited-clause-as-pending).

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::json;
use timber_core::{verify, Published, Told, Verified};
use timber_fakes::{FakeLanding, FakeSigner, Fault, LandingOp, PolicyOp, StoreOp, Times};
use timber_seams::{
    ActionCommit, Approvers, AskedOf, Asker, Audience, Cause, ChannelId, ChannelName, Check, Claim,
    ClaimKind, DeclaredInstallation, Envelope, Held, InstallationName, Manifest, Moved,
    NamedSigner, Outcome, Policy, PolicyChannels, Promotion, Required, RequiredClaim, Revision,
    Satisfied, Seam, SeamError, SeamResult, Signer, SignerId, Store, Verdict,
};

use crate::core::publish::{one, passing_with, tasks_passed, version_of, VERSION};
use crate::fixture::POLICY_FILE;
use crate::world::{build_of, FakeWorld, Write, HOST, LANDING, POLICY};
use crate::{ok, Scenario};

pub const GROUP: &str = "verify";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        Scenario {
            name: "a verdict from a signer the policy does not name",
            plays: Some("S5"),
            cites: &[3, 9, 80],
            run: a_verdict_from_a_signer_the_policy_does_not_name,
        },
        Scenario {
            name: "no landing gate",
            plays: Some("S13"),
            cites: &[9, 15, 111],
            run: no_landing_gate,
        },
        Scenario {
            name: "the policy read at the landed revision",
            plays: None,
            cites: &[65],
            run: the_policy_read_at_the_landed_revision,
        },
        Scenario {
            name: "an expired signer",
            plays: None,
            cites: &[81, 117],
            run: an_expired_signer,
        },
        Scenario {
            name: "a signer beyond its reach",
            plays: None,
            cites: &[9, 116],
            run: a_signer_beyond_its_reach,
        },
        Scenario {
            name: "a changed attestation",
            plays: None,
            cites: &[10],
            run: a_changed_attestation,
        },
        Scenario {
            name: "claims that cannot be read",
            plays: None,
            cites: &[58, 59],
            run: claims_that_cannot_be_read,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a landing that names its judging revision",
            plays: None,
            cites: &[65],
            run: a_landing_that_names_its_judging_revision,
        },
        Scenario {
            name: "a dropped signer's claim a move counted",
            plays: None,
            cites: &[9, 65],
            run: a_dropped_signers_claim_a_move_counted,
        },
        Scenario {
            name: "a dropped signer's claim no move counted",
            plays: None,
            cites: &[9, 65],
            run: a_dropped_signers_claim_no_move_counted,
        },
        Scenario {
            name: "a claim that a computer's move counted",
            plays: None,
            cites: &[9, 65],
            run: verify_counts_a_claim_by_a_computers_move,
        },
        Scenario {
            name: "a move by a key that is no promoter",
            plays: None,
            cites: &[9, 65],
            run: verify_passes_over_a_move_by_a_key_that_is_no_promoter,
        },
    ]
}

fn named(id: &str, kinds: &[ClaimKind], checks: &[&str]) -> NamedSigner {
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

fn provenance_from(signer: NamedSigner) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![signer],
        asked_of: AskedOf::Every,
    }
}

fn verdict_from(signer: NamedSigner, check: &str) -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Verdict,
        check: Some(Check::new(check)),
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![signer],
        asked_of: AskedOf::Every,
    }
}

/// Acceptance requires the host's provenance and the landing's verdict of
/// `test`.
fn acceptance() -> Required {
    Required::Acceptance {
        claims: vec![
            provenance_from(named(HOST, &[ClaimKind::Provenance], &[])),
            verdict_from(named(LANDING, &[ClaimKind::Verdict], &["test"]), "test"),
        ],
    }
}

/// The head published with the landing's passing verdicts of `test` and
/// of each output's task, under the acceptance policy.
fn published(world: &FakeWorld) -> Published {
    passing_with(world, &world.head, &["test"]);
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    ok(one(world.publish(&world.ask(&world.head))), "the publish")
}

fn verified(world: &FakeWorld) -> Verified {
    ok(
        world.verify(&world.verify_ask(VERSION, Audience::Acceptance)),
        "verify",
    )
}

fn told<'a>(verified: &'a Verified, envelope: &Envelope) -> &'a Told {
    verified
        .claims
        .iter()
        .find(|t| t.envelope == envelope.digest())
        .unwrap_or_else(|| panic!("verify did not list {}", envelope.digest()))
}

fn provenances(verified: &Verified) -> Vec<&Told> {
    verified
        .claims
        .iter()
        .filter(|t| t.kind == Some(ClaimKind::Provenance))
        .collect()
}

fn a_verdict_from_a_signer_the_policy_does_not_name(world: &FakeWorld) {
    let head = &world.head;
    let (site, server) = (build_of("site", head), build_of("server", head));
    let stranger = world.verdict(head, "test", &site, Outcome::Pass, "stranger");
    let landing = [
        world.verdict(head, "test", &site, Outcome::Pass, LANDING),
        world.verdict(head, "test", &server, Outcome::Pass, LANDING),
    ];
    let mut verdicts: Vec<Verdict> = landing.to_vec();
    verdicts.push(stranger.clone());
    verdicts.extend(tasks_passed(world, head));
    world.land(head, &verdicts);
    world.pushed(&verdicts);
    world.outputs(head, &[("site", Outcome::Pass), ("server", Outcome::Pass)]);
    world
        .fakes
        .policy
        .require(Audience::Acceptance, acceptance());
    let published = ok(one(world.publish(&world.ask(head))), "the publish");
    let (_, index) = version_of(&published);
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    let writes = world.writes();
    let asked = world.fakes.store.calls().len();

    let verified = verified(world);

    // The version found by its record, which names its index, so no name
    // is resolved and the index is read by digest first, and every act is
    // on it (every-act-resolves-a-name-to-a-digest-first,
    // a-published-version-stays-where-it-was-published).
    assert_eq!(&verified.index, index, "verify named another index");
    let calls = &world.fakes.store.calls()[asked..];
    assert_eq!(calls[0].op, StoreOp::Read, "{calls:?}");
    assert_eq!(calls[0].given["digest"], index.as_str(), "{calls:?}");
    assert!(
        calls.iter().all(|call| call.op != StoreOp::Resolve),
        "verify resolved a name: {calls:?}"
    );

    // The stranger's verdict listed, made by no signer the policy names,
    // checked against those it names, and not counted
    // (a-claim-counts-only-through-a-signer-the-policy-names).
    let theirs = told(&verified, &stranger.envelope);
    assert_eq!(theirs.kind, Some(ClaimKind::Verdict));
    assert_eq!(theirs.made_by, None, "{theirs:?}");
    assert_eq!(
        theirs.checked,
        [SignerId::new(HOST), SignerId::new(LANDING)],
        "verify checked other signers"
    );
    assert!(!theirs.counts, "a verdict from no named signer counted");
    for verdict in &landing {
        let told = told(&verified, &verdict.envelope);
        assert_eq!(told.made_by, Some(SignerId::new(LANDING)));
        assert!(told.counts, "the landing's verdict did not count: {told:?}");
    }

    // Kept attached, inside the provenance that carried it.
    let site_artifact = artifacts
        .iter()
        .find(|a| a.build == site)
        .expect("the site was published");
    let held = ok(
        world.fakes.store.claims_of(&site_artifact.digest),
        "claims-of",
    );
    let carried = timber_core::Provenance::of(
        &Claim::from_envelope(&held[0]).expect("a claim of timber's form"),
    )
    .expect("a provenance")
    .carried;
    assert!(
        carried.iter().any(|c| c.envelope == stranger.envelope),
        "the stranger's verdict is no longer kept"
    );

    // Nothing moves: no write since the publish, the publish's names, its
    // two artifacts' and its version's, and no append.
    assert_eq!(world.writes(), writes, "verify wrote to the store");
    let names: Vec<&Write> = writes
        .iter()
        .filter(|w| matches!(w, Write::Name { .. }))
        .collect();
    assert_eq!(
        names.len(),
        3,
        "a name but the artifacts' and the version's moved: {names:?}"
    );
    assert_eq!(world.chain_calls(), [], "a chain was asked");
    assert!(
        world.only_publishes_and_policies_recorded(),
        "the drive store recorded {:?}, not the publish and its policy alone",
        world.records_given()
    );
    assert_eq!(world.target_calls(), [], "a target was asked");

    // The version reads back by digest as it was offered.
    let offered = writes
        .iter()
        .find_map(|w| match w {
            Write::Manifest(m @ Manifest::Index(_)) => Some(m.clone()),
            _ => None,
        })
        .expect("an index was offered");
    assert_eq!(
        world.fakes.store.read(index),
        Ok(Held::Manifest(offered)),
        "the index read back is not the index offered"
    );
}

fn no_landing_gate(world: &FakeWorld) {
    world.land(&world.head, &[]);
    world.outputs(
        &world.head,
        &[("site", Outcome::Pass), ("server", Outcome::Pass)],
    );
    let published = ok(one(world.publish(&world.ask(&world.head))), "the publish");
    let Published::Version { artifacts, .. } = &published else {
        panic!("a revision with no verdicts was not offered: {published:?}")
    };
    assert_eq!(
        artifacts.len(),
        2,
        "not every output was offered on its pass"
    );

    let policy = &world.fakes.policy;
    policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![verdict_from(
                named(LANDING, &[ClaimKind::Verdict], &["test"]),
                "test",
            )],
        },
    );
    let requiring_a_verdict = verified(world);
    assert!(
        !requiring_a_verdict
            .claims
            .iter()
            .any(|t| t.kind == Some(ClaimKind::Verdict)),
        "a verdict was found where the landing carried none: {:?}",
        requiring_a_verdict.claims
    );
    assert!(
        !requiring_a_verdict.claims.iter().any(|t| t.counts),
        "a claim counted under a policy naming none of its signers"
    );

    policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance_from(named(HOST, &[ClaimKind::Provenance], &[]))],
        },
    );
    let requiring_provenance = verified(world);
    // The two outputs' provenances and the notes'.
    let counted = provenances(&requiring_provenance);
    assert_eq!(counted.len(), 3, "{counted:?}");
    for told in counted {
        assert!(told.counts, "the host's provenance did not count: {told:?}");
    }
}

/// A policy that hands every asking to its fake and keeps, at each, what
/// the landing had answered of each revision by then.
struct Watched<'a> {
    inner: Box<dyn Policy + 'a>,
    landing: FakeLanding,
    seen: Rc<RefCell<Vec<Vec<(Revision, bool)>>>>,
}

impl Policy for Watched<'_> {
    fn policy_for(&self, revision: &Revision, audience: &Audience) -> SeamResult<Required> {
        let answered = self
            .landing
            .calls()
            .into_iter()
            .filter(|c| c.op == LandingOp::Landed)
            .map(|c| {
                (
                    serde_json::from_value(c.given["revision"].clone()).expect("a revision"),
                    c.answer.as_ref().is_ok_and(|a| a["landed"] == json!(true)),
                )
            })
            .collect();
        self.seen.borrow_mut().push(answered);
        self.inner.policy_for(revision, audience)
    }

    fn channels(&self, revision: &Revision) -> SeamResult<PolicyChannels> {
        self.inner.channels(revision)
    }

    fn installations(&self, revision: &Revision) -> SeamResult<Vec<DeclaredInstallation>> {
        self.inner.installations(revision)
    }

    fn cache_kept(&self, revision: &Revision) -> SeamResult<timber_seams::Keeping> {
        self.inner.cache_kept(revision)
    }

    fn declarations(&self, revision: &Revision) -> SeamResult<timber_seams::Declarations> {
        self.inner.declarations(revision)
    }

    fn signers(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::NamedSigner>> {
        self.inner.signers(revision)
    }

    fn signed_over(&self, revision: &Revision) -> SeamResult<timber_seams::SignedOver> {
        self.inner.signed_over(revision)
    }

    fn first_counted(&self, revision: &Revision) -> SeamResult<Option<Revision>> {
        self.inner.first_counted(revision)
    }

    fn workflow_action(&self, revision: &Revision) -> SeamResult<Option<ActionCommit>> {
        self.inner.workflow_action(revision)
    }

    fn secrets(&self, revision: &Revision) -> SeamResult<Option<timber_seams::Secrets>> {
        self.inner.secrets(revision)
    }

    fn release(&self, revision: &Revision) -> SeamResult<timber_seams::ReleaseBinding> {
        self.inner.release(revision)
    }

    fn tools_told(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::ToolTold>> {
        self.inner.tools_told(revision)
    }

    fn written(&self, revision: &Revision) -> SeamResult<Option<String>> {
        self.inner.written(revision)
    }

    fn written_for(
        &self,
        revision: &Revision,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        self.inner.written_for(revision, channel, installation)
    }

    fn older(&self) -> Box<dyn Policy + '_> {
        Box::new(Watched {
            inner: self.inner.older(),
            landing: self.landing.clone(),
            seen: self.seen.clone(),
        })
    }

    fn unknown_keys(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::UnknownKey>> {
        self.inner.unknown_keys(revision)
    }

    fn workflow(&self) -> SeamResult<timber_seams::WorkflowPolicy> {
        self.inner.workflow()
    }

    fn domains(&self, revision: &Revision) -> SeamResult<Vec<timber_seams::PinnedDomain>> {
        self.inner.domains(revision)
    }
}

/// A version whose landing names no judging revision, so its own revision
/// judged it: the policy for the audience is asked once, there, after the
/// landing said it is landed (the-policy-is-read-from-a-landed-revision).
fn the_policy_read_at_the_landed_revision(world: &FakeWorld) {
    published(world);
    let landing = ok(
        timber_seams::Landing::landed(&world.fakes.landing, &world.main, &world.head),
        "the landing",
    );
    assert!(landing.landed, "{landing:?}");
    assert_eq!(
        landing.judging, None,
        "the landing names a judging revision"
    );
    let repo = world.repo();
    let later = repo.commit(
        &[(POLICY_FILE, &format!("{POLICY}\n# A later rule.\n"))],
        "chore: a later policy",
    );
    world.land(&later, &[]);
    repo.write(POLICY_FILE, "this checkout's policy is [not a policy");

    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut seams = world.seams();
    seams.policy = Box::new(Watched {
        inner: Box::new(world.fakes.policy.clone()),
        landing: world.fakes.landing.clone(),
        seen: seen.clone(),
    });
    let before = world.fakes.policy.calls().len();
    let verified = ok(
        verify(
            &seams,
            &world.history(),
            &world.verify_ask(VERSION, Audience::Acceptance),
        ),
        "verify",
    );
    assert_eq!(
        verified.revision, world.head,
        "verify read another revision"
    );

    // The declarations, the channels and the signers' entries are the landed
    // head's; the policy for the audience is the version's revision's, asked
    // once, and the keys that it was read without are asked at that revision
    // alone.
    let (keys, asked): (Vec<_>, Vec<_>) = world.fakes.policy.calls()[before..]
        .iter()
        .cloned()
        .partition(|c| c.op == PolicyOp::UnknownKeys);
    for keys in &keys {
        assert_eq!(
            keys.given["revision"],
            world.head.as_str(),
            "the unknown keys were asked at another revision than the version's"
        );
    }
    let (asked, at_head): (Vec<_>, Vec<_>) =
        asked.into_iter().partition(|c| c.op == PolicyOp::PolicyFor);
    assert_eq!(asked.len(), 1, "the policy was asked {} times", asked.len());
    for call in &at_head {
        assert_eq!(call.given["revision"], later.as_str(), "{call:?}");
    }
    assert_eq!(verified.policy_at, world.head);
    assert_eq!(
        asked[0].given["revision"],
        world.head.as_str(),
        "the policy was read at another revision than the version's"
    );
    assert_eq!(asked[0].given["audience"], json!("acceptance"));
    let seen = seen.borrow();
    assert!(
        seen[0].contains(&(world.head.clone(), true)),
        "the policy was asked before the landing said the revision is landed: {seen:?}"
    );
}

/// A version whose landing names a judging revision: the policy for
/// acceptance is asked once, there, and the answer names it
/// (each-check-of-a-move-works-out-the-acceptance).
fn a_landing_that_names_its_judging_revision(world: &FakeWorld) {
    published(world);
    let landing = &world.fakes.landing;
    landing.land_judged(&world.main, &world.head, &world.start);
    let before = world.fakes.policy.calls().len();
    let verified = verified(world);
    assert_eq!(
        (&verified.revision, &verified.policy_at),
        (&world.head, &world.start)
    );
    let asked: Vec<_> = world.fakes.policy.calls()[before..]
        .iter()
        .filter(|c| c.op == PolicyOp::PolicyFor)
        .map(|c| (c.given["audience"].clone(), c.given["revision"].clone()))
        .collect();
    assert_eq!(asked, [(json!("acceptance"), json!(world.start))]);
}

/// The head published, `beta`, whose one promoter is `promoter`, moved to it
/// by `signer`, by its key where the world lists it by one and as main's CI
/// job otherwise, counting its provenances, and the landed head then listing
/// their signer no more; how verify tells each provenance.
fn dropped_after_a_move_by(world: &FakeWorld, signer: &str, promoter: &str) -> Vec<Told> {
    let published = published(world);
    let (version, index) = version_of(&published);
    let counted = provenances(&verified(world))
        .iter()
        .map(|told| told.envelope.clone())
        .collect();
    let beta = ChannelId::new(None, ChannelName::new("beta"));
    world.fakes.policy.require(
        Audience::Channel(beta.clone()),
        Required::Channel {
            claims: vec![],
            promotes_from: None,
            promoted_by: vec![named(promoter, &[ClaimKind::Promotion], &[])],
            approvers: Approvers::NoneNamed(vec![]),
        },
    );
    world.fakes.policy.auto(&beta, false);
    let promotion = Promotion {
        channel: beta.name.clone(),
        component: beta.component_name(),
        to: Moved {
            version: version.clone(),
            index: index.clone(),
        },
        from: None,
        predecessor: None,
        asker: Asker::Ci,
        cause: Some(Cause::Publish {
            revision: world.head.clone(),
            index: index.clone(),
        }),
        executor: None,
        policy: Satisfied {
            revision: world.head.clone(),
            claims: counted,
        },
        at: crate::world::WHEN,
    };
    let signer = SignerId::new(signer);
    let theirs = FakeSigner::new();
    theirs.hold(&signer);
    if world.is_by_key(signer.as_str()) {
        theirs.by_key(&signer);
    } else {
        theirs.in_run(&signer, Some(&world.main));
    }
    let claim = promotion.claim(world.head.clone());
    let envelope = ok(theirs.sign(&claim, &signer), "the move's sign");
    let drive_store = &world.fakes.drive_store;
    ok(
        timber_seams::DriveStore::append(drive_store, &beta, &envelope, None),
        "the move's append",
    );
    let later = world.land_policy(&format!("{POLICY}\n# A signer dropped.\n"));
    let landing = named(LANDING, &[ClaimKind::Verdict], &["test"]);
    let mut listed = vec![landing];
    if world.is_by_key(signer.as_str()) {
        let kind = match signer.as_str() == promoter {
            true => ClaimKind::Promotion,
            false => ClaimKind::Provenance,
        };
        listed.push(named(signer.as_str(), &[kind], &[]));
    }
    world.fakes.policy.signers_at(&later, &listed);
    let verified = verified(world);
    provenances(&verified).into_iter().cloned().collect()
}

/// `beta`'s move counted the provenances, so they count still
/// (each-check-of-a-move-works-out-the-acceptance).
fn a_dropped_signers_claim_a_move_counted(world: &FakeWorld) {
    let told = dropped_after_a_move_by(world, HOST, HOST);
    assert!(!told.is_empty());
    for told in told {
        assert!(told.counts, "a provenance a move counted: {told:?}");
        assert_eq!(told.made_by, Some(SignerId::new(HOST)));
    }
}

/// The one move of `beta` is by none of its promoters, so it counted
/// nothing (offering-is-never-trusting).
fn a_dropped_signers_claim_no_move_counted(world: &FakeWorld) {
    let told = dropped_after_a_move_by(world, "stranger", HOST);
    assert!(!told.is_empty());
    for told in told {
        assert!(!told.counts, "a dropped signer's provenance: {told:?}");
        assert_eq!(told.made_by, None);
    }
}

/// `studio`, a computer that the policy lists by its key among `beta`'s
/// promoters, moved `beta` counting the provenances, so they count still, as
/// an apply counts the move
/// (a-channels-policy-says-which-executors-it-trusts).
fn verify_counts_a_claim_by_a_computers_move(world: &FakeWorld) {
    world.by_key("studio");
    let told = dropped_after_a_move_by(world, "studio", "studio");
    assert!(!told.is_empty());
    for told in told {
        assert!(
            told.counts,
            "a provenance a computer's move counted: {told:?}"
        );
        assert_eq!(told.made_by, Some(SignerId::new(HOST)));
    }
}

/// The same move by a key that the head lists for provenance alone is
/// passed over, and changes nothing of what verify tells.
fn verify_passes_over_a_move_by_a_key_that_is_no_promoter(world: &FakeWorld) {
    world.by_key("studio");
    let told = dropped_after_a_move_by(world, "studio", HOST);
    assert!(!told.is_empty());
    for told in told {
        assert!(!told.counts, "a dropped signer's provenance: {told:?}");
        assert_eq!(told.made_by, None);
    }
}

fn an_expired_signer(world: &FakeWorld) {
    published(world);
    world.fakes.signer.expire(&SignerId::new(HOST));
    let verified = verified(world);
    // The two outputs' provenances and the notes'.
    let told = provenances(&verified);
    assert_eq!(told.len(), 3, "{told:?}");
    for told in told {
        assert_eq!(told.made_by, Some(SignerId::new(HOST)), "{told:?}");
        assert!(told.expired, "an expired signer was not told as expired");
        assert!(
            told.counts,
            "a claim stopped counting when its signer expired"
        );
    }
}

fn a_signer_beyond_its_reach(world: &FakeWorld) {
    published(world);
    let policy = &world.fakes.policy;
    let carried = |verified: &Verified| -> Vec<Told> {
        verified
            .claims
            .iter()
            .filter(|t| t.carried_in.is_some())
            .cloned()
            .collect()
    };

    // The landing made the results of `test`, and a signer that no claim
    // names those of the tasks.
    let landings = |told: &Told| {
        let test = told.check.as_ref().is_some_and(|c| c.as_str() == "test");
        test.then(|| SignerId::new(LANDING))
    };

    // The landing named for provenance alone.
    policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![provenance_from(named(
                LANDING,
                &[ClaimKind::Provenance],
                &[],
            ))],
        },
    );
    let verdicts = carried(&verified(world));
    assert_eq!(
        verdicts.len(),
        4,
        "test's and the task's of each output: {verdicts:?}"
    );
    for told in &verdicts {
        assert_eq!(told.made_by, landings(told), "{told:?}");
        assert!(
            !told.counts,
            "a verdict counted from a signer named for provenance"
        );
    }

    // The landing named for verdicts of another check.
    policy.require(
        Audience::Acceptance,
        Required::Acceptance {
            claims: vec![verdict_from(
                named(LANDING, &[ClaimKind::Verdict], &["lint"]),
                "lint",
            )],
        },
    );
    for told in &carried(&verified(world)) {
        let check = told.check.as_ref().map(Check::as_str);
        assert!(
            matches!(check, Some("test" | "site:make" | "server:make")),
            "{told:?}"
        );
        assert_eq!(told.made_by, landings(told), "{told:?}");
        assert!(
            !told.counts,
            "a verdict counted for a check its signer may not claim"
        );
    }
}

fn a_changed_attestation(world: &FakeWorld) {
    let published = published(world);
    let Published::Version { artifacts, .. } = &published else {
        unreachable!()
    };
    let store = &world.fakes.store;
    let subject = &artifacts[0].digest;
    let held = ok(store.claims_of(subject), "claims-of")[0].clone();
    let claim = timber_fakes::form::at_revision(
        Claim::from_envelope(&held).expect("a claim of timber's form"),
        Revision::new("0".repeat(40)),
    );
    let changed = held.changed(|held| held.payload = claim.payload());
    ok(store.attach(subject, &changed), "attach");

    let verified = verified(world);
    let told = told(&verified, &changed);
    assert_eq!(
        told.made_by, None,
        "a changed attestation was told as signed"
    );
    assert!(!told.counts, "a changed attestation counted");
    let after = ok(store.claims_of(subject), "claims-of");
    assert!(
        after.contains(&held) && after.contains(&changed),
        "an attestation left the digest: {after:?}"
    );
}

fn claims_that_cannot_be_read(world: &FakeWorld) {
    published(world);
    world.fakes.store.fault(
        StoreOp::ClaimsOf,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    match world.verify(&world.verify_ask(VERSION, Audience::Acceptance)) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Store, "{u:?}");
            assert_eq!(
                u.said.as_deref(),
                Some("connection refused"),
                "the store's words were not carried unchanged"
            );
        }
        other => panic!("verify of claims that cannot be read answered {other:?}"),
    }
}
