//! How a required check stands for a version, over the fakes: the signed
//! results the fake landing holds at the version's revision, told by the
//! fake signer, and judged by the one module every move, each apply and
//! status ask.

use crate::computer::{self, Computer, STUDIO};
use crate::world::{verdict_at, E2E, FORGE, TOOLS};
use proptest::prelude::*;
use timber_core::checks::{self, Checks, Requiring};
use timber_core::SignerEntries;
use timber_fakes::{Fakes, LandingOp, NOW};
use timber_seams::{
    AskedOf, BuildId, Check, CheckStanding, ClaimKind, Digest, NamedSigner, Outcome, Read,
    RequiredClaim, Revision, Seam, SeamError, SeamResult, Seams, SignerId, Standing, Verdict,
};
use timber_verify::profiles::signer::host_key::{NAMESPACE, RESULT_NAMESPACE};

const BOX: &str = "box";

fn revision() -> Revision {
    Revision::new("4f2a9c1")
}

/// `id`, which may claim a verdict of each of `checks`.
fn signer(id: &str, checks: &[&str]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: vec![ClaimKind::Verdict],
        checks: checks.iter().map(|c| Check::new(*c)).collect(),
        root: None,
        installations: None,
        machines: None,
    }
}

fn required(kind: ClaimKind, check: Option<&str>, signers: Vec<NamedSigner>) -> RequiredClaim {
    RequiredClaim {
        kind,
        check: check.map(Check::new),
        installation: None,
        suite: None,
        soak_time: None,
        signers,
        asked_of: AskedOf::Version,
    }
}

/// [`TOOLS`] required of `forge`, which may claim a verdict of it.
fn tools() -> RequiredClaim {
    required(ClaimKind::Check, Some(TOOLS), vec![signer(FORGE, &[TOOLS])])
}

/// The result of `check` by `by` at `at`, run on `system`.
fn result(at: &Revision, check: &str, outcome: Outcome, by: &str, system: &str) -> Verdict {
    verdict_at(at, &[(check, outcome)], &BuildId::new(system), by).remove(0)
}

/// The fakes, the landing holding `results` at [`revision`].
fn holding(results: &[Verdict]) -> Fakes {
    let fakes = Fakes::new();
    for result in results {
        fakes.landing.check(&revision(), result.clone());
    }
    fakes
}

/// How each of `required` stands at [`revision`], nothing counted before.
fn stand(fakes: &Fakes, required: &[RequiredClaim]) -> Vec<CheckStanding> {
    stand_counting(fakes, required, &[])
}

/// `required`, read at the landed head, judged over `fakes`' landing at
/// [`revision`], `counted` being what the channel's move counted.
fn judged(
    fakes: &Fakes,
    required: &[RequiredClaim],
    counted: &[Digest],
) -> SeamResult<Option<Checks>> {
    judged_over(&fakes.seams(), required, counted)
}

/// [`judged`], over `seams`.
fn judged_over(
    seams: &Seams,
    required: &[RequiredClaim],
    counted: &[Digest],
) -> SeamResult<Option<Checks>> {
    let head = Revision::new("9c8b7a6");
    let requiring = Requiring {
        signers: &seams.signers,
        entries: &SignerEntries::at_head(seams.policy.as_ref(), &head, &head)?,
        policy: seams.policy.as_ref(),
        required,
        read_at: &head,
        revision: &revision(),
        counted,
    };
    checks::judged(&requiring, |_| seams.landing.checks_at(&revision()))
}

fn stand_counting(
    fakes: &Fakes,
    required: &[RequiredClaim],
    counted: &[Digest],
) -> Vec<CheckStanding> {
    judged(fakes, required, counted)
        .unwrap()
        .expect("a check is required")
        .standings
}

/// How [`TOOLS`] stands at [`revision`].
fn tools_stand(fakes: &Fakes) -> Standing {
    let mut standings = stand(fakes, &[tools()]);
    assert_eq!(standings.len(), 1, "{standings:?}");
    let one = standings.remove(0);
    assert_eq!(one.check, Check::new(TOOLS));
    assert_eq!(one.signers, [SignerId::new(FORGE)]);
    one.standing
}

fn passed(result: &Verdict) -> Standing {
    Standing::Passed {
        by: result.signer.clone(),
        envelope: result.envelope.digest(),
    }
}

fn failed_by(by: &str) -> Standing {
    Standing::Failed {
        by: SignerId::new(by),
    }
}

const MISSING: Standing = Standing::Missing { expired: None };

// Requirement: A listed computer's pass meets a required check

/// How [`TOOLS`], required of `studio`, listed by its key, stands on its
/// pass signed in the signing name `namespace`, and that pass.
fn a_computers_pass(namespace: &str) -> (Standing, Verdict) {
    let studio = Computer::new();
    let pass = studio.pass(namespace, &revision(), TOOLS, "aarch64-darwin");
    let fakes = holding(std::slice::from_ref(&pass));
    let listed = studio.listed(&[ClaimKind::Verdict], &[TOOLS]);
    let required = [required(ClaimKind::Check, Some(TOOLS), vec![listed])];
    let judged = judged_over(&computer::seams(&fakes), &required, &[]);
    let mut standings = judged.unwrap().unwrap().standings;
    (standings.remove(0).standing, pass)
}

#[test]
fn a_computers_pass_by_a_listed_key_meets_the_check() {
    let (standing, pass) = a_computers_pass(RESULT_NAMESPACE);
    assert_eq!(pass.signer, SignerId::new(STUDIO));
    assert_eq!(standing, passed(&pass));
}

#[test]
fn a_computers_pass_in_timbers_signing_name_leaves_it_missing() {
    let (standing, _) = a_computers_pass(NAMESPACE);
    assert_eq!(standing, MISSING);
}

// Requirement: A required check is met by a pass at the version's own
// revision

/// A pass recorded once the version was published meets the check: missing
/// before it, passed on its envelope after.
#[test]
fn a_pass_made_after_the_publish_meets_it() {
    let fakes = holding(&[]);
    assert_eq!(tools_stand(&fakes), MISSING);
    let pass = result(&revision(), TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
    fakes.landing.check(&revision(), pass.clone());
    assert_eq!(tools_stand(&fakes), passed(&pass));
}

/// A pass at another revision, and the merge's verdict of the revision
/// itself, meet no check.
#[test]
fn a_pass_at_another_revision_is_none() {
    let fakes = holding(&[]);
    let before = Revision::new("0a1b2c3");
    let pass = result(&before, TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
    fakes.landing.check(&before, pass.clone());
    fakes.landing.verdict(&revision(), pass);
    assert_eq!(tools_stand(&fakes), MISSING);
}

/// A pass by a signer the entry does not name is none, whatever verdicts
/// the policy lets that signer claim.
#[test]
fn a_pass_by_a_signer_not_named_for_the_check_is_none() {
    let fakes = holding(&[result(
        &revision(),
        TOOLS,
        Outcome::Pass,
        BOX,
        "x86_64-linux",
    )]);
    assert_eq!(tools_stand(&fakes), MISSING);
}

/// A named signer whose `checks` list another check alone, or whose
/// `kinds` hold no verdict, meets nothing.
#[test]
fn a_signer_that_may_claim_no_verdict_of_the_check_meets_none() {
    let fakes = holding(&[result(
        &revision(),
        TOOLS,
        Outcome::Pass,
        FORGE,
        "x86_64-linux",
    )]);
    let of_another = signer(FORGE, &[E2E]);
    let of_no_verdict = NamedSigner {
        kinds: vec![ClaimKind::Test],
        ..signer(FORGE, &[TOOLS])
    };
    for named in [of_another, of_no_verdict] {
        let standings = stand(
            &fakes,
            &[required(ClaimKind::Check, Some(TOOLS), vec![named])],
        );
        assert_eq!(standings[0].standing, MISSING);
    }
}

/// A pass of another check leaves this one missing.
#[test]
fn a_pass_of_another_check_is_none() {
    let e2e = result(&revision(), E2E, Outcome::Pass, FORGE, "x86_64-linux");
    let fakes = holding(std::slice::from_ref(&e2e));
    let both = [
        required(ClaimKind::Check, Some(TOOLS), vec![signer(FORGE, &[TOOLS])]),
        required(ClaimKind::Check, Some(E2E), vec![signer(FORGE, &[E2E])]),
    ];
    let standings: Vec<Standing> = stand(&fakes, &both)
        .into_iter()
        .map(|s| s.standing)
        .collect();
    assert_eq!(standings, [MISSING, passed(&e2e)]);
}

// Requirement: A failure at the revision leaves a required check unmet

/// A pass and a failure by the named signer, in either order, on one
/// system or on two, leave the check failed.
#[test]
fn a_failure_beside_a_pass_fails_it_in_either_order_and_on_any_system() {
    for system in ["x86_64-linux", "aarch64-darwin"] {
        let pass = result(&revision(), TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
        let failure = result(&revision(), TOOLS, Outcome::Fail, FORGE, system);
        for order in [
            [pass.clone(), failure.clone()],
            [failure.clone(), pass.clone()],
        ] {
            assert_eq!(tools_stand(&holding(&order)), failed_by(FORGE), "{system}");
        }
    }
}

/// A failure by a named signer stands once its identity has expired.
#[test]
fn an_expired_signers_failure_still_fails_it() {
    let fakes = holding(&[
        result(&revision(), TOOLS, Outcome::Fail, FORGE, "x86_64-linux"),
        result(&revision(), TOOLS, Outcome::Pass, FORGE, "aarch64-linux"),
    ]);
    fakes.signer.expire(&SignerId::new(FORGE));
    assert_eq!(tools_stand(&fakes), failed_by(FORGE));
}

/// A failure by a signer the entry does not name changes nothing.
#[test]
fn a_strangers_failure_changes_nothing() {
    let pass = result(&revision(), TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
    let theirs = result(&revision(), TOOLS, Outcome::Fail, BOX, "x86_64-linux");
    let fakes = holding(&[theirs, pass.clone()]);
    assert_eq!(tools_stand(&fakes), passed(&pass));
}

// Requirement: An expired signer's pass meets no required check

/// The one pass by a signer since expired leaves the check missing, naming
/// that signer; one the channel's move counted keeps counting, beside a
/// failure recorded since as well.
#[test]
fn an_expired_signers_pass_meets_it_only_where_a_move_counted_it() {
    let pass = result(&revision(), TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
    let fakes = holding(std::slice::from_ref(&pass));
    fakes.signer.expire(&SignerId::new(FORGE));
    assert_eq!(
        tools_stand(&fakes),
        Standing::Missing {
            expired: Some(SignerId::new(FORGE))
        }
    );
    let counted = [pass.envelope.digest()];
    assert_eq!(
        stand_counting(&fakes, &[tools()], &counted)[0].standing,
        passed(&pass)
    );
    let since = result(&revision(), TOOLS, Outcome::Fail, FORGE, "x86_64-linux");
    fakes.landing.check(&revision(), since);
    assert_eq!(
        stand_counting(&fakes, &[tools()], &counted)[0].standing,
        passed(&pass)
    );
}

/// A pass that the channel's move counted counts for no requirement that
/// names another signer since.
#[test]
fn a_counted_pass_meets_no_requirement_that_names_another_signer() {
    let pass = result(&revision(), TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
    let fakes = holding(std::slice::from_ref(&pass));
    let of_box = required(ClaimKind::Check, Some(TOOLS), vec![signer(BOX, &[TOOLS])]);
    let counted = [pass.envelope.digest()];
    let standings = stand_counting(&fakes, &[of_box], &counted);
    assert_eq!(standings[0].standing, MISSING);
    assert_eq!(standings[0].signers, [SignerId::new(BOX)]);
}

/// One record of a pass of one check and of a pass and a failure of
/// another, counted for the first, counts for no other: the second stays
/// failed.
#[test]
fn a_record_counted_for_one_check_meets_no_other_that_it_fails() {
    let record = verdict_at(
        &revision(),
        &[
            (E2E, Outcome::Pass),
            (TOOLS, Outcome::Pass),
            (TOOLS, Outcome::Fail),
        ],
        &BuildId::new("x86_64-linux"),
        FORGE,
    );
    let counted = [record[0].envelope.digest()];
    let fakes = holding(&record);
    let both = [
        required(ClaimKind::Check, Some(E2E), vec![signer(FORGE, &[E2E])]),
        tools(),
    ];
    let standings = stand_counting(&fakes, &both, &counted);
    assert_eq!(standings[0].standing, passed(&record[0]));
    assert_eq!(standings[1].standing, failed_by(FORGE));
}

// Requirement: The results are read only where a check is required

/// A policy requiring provenance alone asks the landing for no result; one
/// requiring two checks asks once.
#[test]
fn the_landing_is_asked_once_and_only_where_a_check_is_required() {
    let fakes = holding(&[]);
    let provenance = required(ClaimKind::Provenance, None, vec![signer(BOX, &[])]);
    let none = judged(&fakes, std::slice::from_ref(&provenance), &[]);
    assert_eq!(none, Ok(None));
    assert_eq!(fakes.landing.calls().len(), 0);

    let e2e = required(ClaimKind::Check, Some(E2E), vec![signer(FORGE, &[E2E])]);
    stand(&fakes, &[provenance, tools(), e2e]);
    let asked: Vec<LandingOp> = fakes.landing.calls().into_iter().map(|c| c.op).collect();
    assert_eq!(asked, [LandingOp::ChecksAt]);
}

// Requirement: Results that cannot be read are never a missing check

/// A landing that cannot answer is the answer, in its words. One that
/// answers as last fetched says so beside the standings, and an act counts
/// from it only what its move counted.
#[test]
fn results_as_last_fetched_prove_no_absence_to_an_act() {
    let unread = Fakes::new();
    unread.landing.unreachable("no route");
    match judged(&unread, &[tools()], &[]) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Landing);
            assert_eq!(u.said.as_deref(), Some("no route"));
        }
        other => panic!("{other:?}"),
    }

    let pass = result(&revision(), TOOLS, Outcome::Pass, FORGE, "x86_64-linux");
    let fakes = holding(std::slice::from_ref(&pass));
    tools_stand(&fakes);
    fakes.landing.unreachable("no route");
    let counted = [pass.envelope.digest()];
    let answered = |counted: &[Digest]| judged(&fakes, &[tools()], counted).unwrap().unwrap();
    let kept = answered(&counted);
    assert_eq!(
        kept.read,
        Read::Kept {
            at: NOW,
            said: "no route".into()
        }
    );
    assert_eq!(
        kept.acted_on(&revision(), &counted).unwrap()[0].standing,
        passed(&pass)
    );
    match answered(&[]).acted_on(&revision(), &[]) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Landing);
            assert!(
                u.what.contains(TOOLS) && u.what.contains("4f2a9c1"),
                "{u:?}"
            );
            assert_eq!(u.said.as_deref(), Some("no route"));
        }
        other => panic!("{other:?}"),
    }
}

/// Results of two checks by the named signer, an expired one and a
/// stranger, on two systems, each envelope its own.
fn results() -> impl Strategy<Value = Vec<Verdict>> {
    let one = (
        prop::sample::select(vec![TOOLS, E2E]),
        prop::sample::select(vec![Outcome::Pass, Outcome::Fail]),
        prop::sample::select(vec![FORGE, "lapsed", BOX]),
        prop::sample::select(vec!["x86_64-linux", "aarch64-darwin"]),
    )
        .prop_map(|(check, outcome, by, system)| result(&revision(), check, outcome, by, system));
    prop::collection::vec(one, 0..6)
}

proptest! {
    /// The order the results are recorded in changes no standing: which
    /// checks passed, failed and are missing, whoever is named for it.
    #[test]
    fn the_order_the_results_are_recorded_in_changes_no_standing(
        (recorded, shuffled) in results().prop_flat_map(|r| (Just(r.clone()), Just(r).prop_shuffle())),
        counted in any::<prop::sample::Index>(),
        moved in any::<bool>(),
    ) {
        let signers = || vec![signer(FORGE, &[TOOLS, E2E]), signer("lapsed", &[TOOLS, E2E])];
        let both = [
            required(ClaimKind::Check, Some(TOOLS), signers()),
            required(ClaimKind::Check, Some(E2E), signers()),
        ];
        let counted: Vec<Digest> = match recorded.is_empty() || !moved {
            true => vec![],
            false => vec![recorded[counted.index(recorded.len())].envelope.digest()],
        };
        let kinds = |results: &[Verdict]| -> Vec<&'static str> {
            let fakes = holding(results);
            fakes.signer.expire(&SignerId::new("lapsed"));
            stand_counting(&fakes, &both, &counted)
                .into_iter()
                .map(|s| match s.standing {
                    Standing::Passed { .. } => "passed",
                    Standing::Failed { .. } => "failed",
                    Standing::Missing { expired: Some(_) } => "missing, one expired",
                    Standing::Missing { expired: None } => "missing",
                })
                .collect()
        };
        prop_assert_eq!(kinds(&recorded), kinds(&shuffled));
    }
}
