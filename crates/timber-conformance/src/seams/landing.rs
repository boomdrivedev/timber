//! The landing's group: whether a branch landed a revision, the verdicts
//! the landing recorded for it, the results recorded at it, and what it
//! answers to an ask for checks there. The rig stages what a landing
//! records of each verdict, and the landing makes the rest: the signed
//! claim is the landing's to make and timber's only to carry, so the suite
//! makes none (timber-signs-only-what-its-own-party-observed). A landing
//! that names the revision whose gate judged it is held to that name, and
//! one that reads a remote is held to answering as last fetched where it does
//! not answer.

use timber_seams::{
    AskState, AskedCheck, Branch, BuildId, Check, Landing, Outcome, Read, Revision, Seam,
    SeamError, SignerId, Verdict, Why, IN_TOTO,
};

use crate::seams::unreadable;
use crate::{not_applicable, ok, Rig, Scenario};

pub const GROUP: &str = "landing";

/// What a landing records of one verdict: its check, the build identity
/// it was reached on, its outcome and its signer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub check: Check,
    pub build: BuildId,
    pub outcome: Outcome,
    pub signer: SignerId,
}

/// A landing, made new for each scenario.
pub trait LandingRig: Rig {
    fn landing(&self) -> &dyn Landing;

    /// The branch the landing lands on.
    fn branch(&self) -> Branch;

    /// Whether the landing records verdicts; a plain branch records
    /// none.
    fn records_verdicts(&self) -> bool;

    /// Whether the landing reads a remote, and so keeps a copy of it to
    /// answer from where the remote does not; a landing with no remote
    /// bound reads the repository, which is the landing itself.
    fn reads_a_remote(&self) -> bool;

    /// A new revision the branch has landed, the landing recording
    /// `verdicts` for it as it records any verdict. The suite hands it
    /// verdicts only where the rig records them.
    fn landed(&self, verdicts: &[Recorded]) -> Revision;

    /// `results` recorded at `revision`, one the branch has landed, as the
    /// landing records a check's run at a landed revision. The suite asks
    /// it only where the rig records verdicts.
    fn checked(&self, revision: &Revision, results: &[Recorded]);

    /// Whether the landing runs a check when asked; one that runs none
    /// refuses every ask.
    fn runs_checks(&self) -> bool;

    /// `answer` staged as what the landing says of an ask for its checks at
    /// `revision`. The suite asks it only where the rig runs checks.
    fn answers(&self, revision: &Revision, answer: &[AskedCheck]);

    /// The landing made unable to take an ask, and the words it then
    /// answers with. The suite asks it only where the rig runs checks.
    fn cannot_be_asked(&self) -> String;

    /// A new revision the branch has landed and the judging revision its
    /// landing names, the one whose gate judged it, on its first-parent
    /// line; or why the rig's landing names none, as a plain branch's does
    /// (the-policy-is-read-from-a-landed-revision).
    fn judged(&self) -> Result<(Revision, Revision), &'static str>;

    /// A revision the branch has not landed.
    fn not_landed(&self) -> Revision;

    /// The landing made unreachable, and the words it answers with: a
    /// landing never read answers every operation unreadable with them,
    /// and one read before answers from its copy as last fetched, saying
    /// so with them.
    fn unreachable(&self) -> String;

    /// The moment by the profile's clock, in seconds since the Unix
    /// epoch: the host's, where the profile keeps no clock of its own. A
    /// fake keeps its own, so a unit test reads no real clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn now(&self) -> u64 {
        super::host_now()
    }
}

pub fn scenarios() -> Vec<Scenario<dyn LandingRig>> {
    vec![
        Scenario {
            name: "landed and not landed",
            plays: None,
            cites: &[77],
            run: landed_and_not_landed,
        },
        Scenario {
            name: "verdicts as the landing recorded them",
            plays: None,
            cites: &[78],
            run: verdicts_as_the_landing_recorded_them,
        },
        Scenario {
            name: "a revision with no verdict",
            plays: None,
            cites: &[78],
            run: a_revision_with_no_verdict,
        },
        Scenario {
            name: "a landing that cannot be reached",
            plays: None,
            cites: &[58, 59, 78],
            run: a_landing_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "two signers, each by its own name",
            plays: None,
            cites: &[104],
            run: two_signers_each_by_its_own_name,
        },
        Scenario {
            name: "a landing read as last fetched",
            plays: None,
            cites: &[59, 61, 77, 78],
            run: a_landing_read_as_last_fetched,
        },
        Scenario {
            name: "results recorded at a revision",
            plays: None,
            cites: &[78, 104],
            run: results_recorded_at_a_revision,
        },
        Scenario {
            name: "results at a revision that cannot be read",
            plays: None,
            cites: &[58, 59, 78],
            run: results_at_a_revision_that_cannot_be_read,
        },
        Scenario {
            name: "results at a revision as last fetched",
            plays: None,
            cites: &[58, 59, 78],
            run: results_at_a_revision_as_last_fetched,
        },
        Scenario {
            name: "the judging revision as the landing named it",
            plays: None,
            cites: &[77],
            run: the_judging_revision_as_the_landing_named_it,
        },
        Scenario {
            name: "checks asked for at a revision",
            plays: None,
            cites: &[58, 59],
            run: checks_asked_for_at_a_revision,
        },
    ]
}

/// A verdict of `check` on the build `site@4f2a9c1`, by the signer
/// `landing`.
fn recorded(check: &str, outcome: Outcome) -> Recorded {
    Recorded {
        check: Check::new(check),
        build: BuildId::new("site@4f2a9c1"),
        outcome,
        signer: SignerId::new("landing"),
    }
}

/// Whether `verdict` carries the four `recorded` names.
fn carries(verdict: &Verdict, recorded: &Recorded) -> bool {
    verdict.check == recorded.check
        && verdict.build == recorded.build
        && verdict.outcome == recorded.outcome
        && verdict.signer == recorded.signer
}

fn landed_and_not_landed(rig: &dyn LandingRig) {
    let landing = rig.landing();
    let branch = rig.branch();
    let (landed, not) = (rig.landed(&[]), rig.not_landed());
    assert!(
        ok(
            landing.landed(&branch, &landed),
            "landed of a landed revision"
        )
        .landed,
        "{branch} has not landed {landed}, which it landed"
    );
    assert!(
        !ok(
            landing.landed(&branch, &not),
            "landed of a revision not landed"
        )
        .landed,
        "{branch} has landed {not}, which it did not"
    );
}

fn verdicts_as_the_landing_recorded_them(rig: &dyn LandingRig) {
    if !rig.records_verdicts() {
        not_applicable("the landing records no verdicts");
    }
    let recorded = [
        recorded("test", Outcome::Pass),
        recorded("lint", Outcome::Fail),
    ];
    let at = rig.landed(&recorded);
    let read = ok(rig.landing().verdicts_of(&at), "verdicts-of").verdicts;
    assert_eq!(
        read.len(),
        recorded.len(),
        "the landing recorded {recorded:?} and answered {read:?}"
    );
    for want in &recorded {
        let held = read.iter().filter(|v| carries(v, want)).count();
        assert_eq!(
            held, 1,
            "the verdicts read hold {want:?} {held} times, not once: {read:?}"
        );
    }
    // The body of the payload is the landing's, and the suite asks
    // nothing of it.
    for verdict in &read {
        let signed = &verdict.envelope;
        assert_eq!(
            signed.payload_type, IN_TOTO,
            "the verdict of {} is signed in another form: {verdict:?}",
            verdict.check
        );
        assert!(
            !signed.payload.is_empty(),
            "the verdict of {} carries no payload: {verdict:?}",
            verdict.check
        );
        assert!(
            !signed.signatures.is_empty()
                && signed.signatures.iter().all(|s| s.signer == verdict.signer),
            "the signature on the verdict of {} names another signer than the verdict's",
            verdict.check
        );
    }
}

fn a_revision_with_no_verdict(rig: &dyn LandingRig) {
    let at = rig.landed(&[]);
    assert_eq!(
        ok(
            rig.landing().verdicts_of(&at),
            "verdicts-of a revision with none"
        )
        .verdicts,
        [],
        "a revision with no verdict answered some"
    );
}

fn a_landing_that_cannot_be_reached(rig: &dyn LandingRig) {
    let branch = rig.branch();
    let revision = rig.landed(&[]);
    let words = rig.unreachable();
    let landing = rig.landing();
    unreadable(
        landing.verdicts_of(&revision),
        Seam::Landing,
        &words,
        "verdicts-of",
    );
    unreadable(
        landing.landed(&branch, &revision),
        Seam::Landing,
        &words,
        "landed",
    );
}

/// A landing names each verdict's signer by the name it gives that
/// signer, the one name the policy names it by, and never by a second.
fn two_signers_each_by_its_own_name(rig: &dyn LandingRig) {
    if !rig.records_verdicts() {
        not_applicable("the landing records no verdicts");
    }
    let by = |signer: &str| Recorded {
        check: Check::new("test"),
        build: BuildId::new("site@4f2a9c1"),
        outcome: Outcome::Pass,
        signer: SignerId::new(signer),
    };
    let recorded = [by("box"), by("forge")];
    let at = rig.landed(&recorded);
    let read = ok(rig.landing().verdicts_of(&at), "verdicts-of").verdicts;
    assert_eq!(
        read.len(),
        recorded.len(),
        "the landing recorded {recorded:?} and answered {read:?}"
    );
    for want in &recorded {
        let named: Vec<&Verdict> = read.iter().filter(|v| v.signer == want.signer).collect();
        assert_eq!(
            named.len(),
            1,
            "{} recorded one verdict, and {} name it: {read:?}",
            want.signer,
            named.len()
        );
        let verdict = named[0];
        assert!(
            carries(verdict, want),
            "the verdict named {} is not the one it recorded: {verdict:?}",
            want.signer
        );
        let signatures = &verdict.envelope.signatures;
        assert!(
            !signatures.is_empty() && signatures.iter().all(|s| s.signer == want.signer),
            "the envelope of the verdict {} recorded holds a signature by another: {verdict:?}",
            want.signer
        );
    }
}

/// That `read` is from the copy as last fetched, at a time no earlier
/// than `since`, with `words` unchanged.
fn as_fetched(read: &Read, since: u64, words: &str, asked: &str) {
    match read {
        Read::Kept { at, said } => {
            assert!(
                *at >= since,
                "{asked} was fetched at {at}, before it was first read at {since}"
            );
            assert_eq!(
                said, words,
                "{asked} did not carry the remote's words unchanged"
            );
        }
        Read::Source => panic!("{asked} said it was read from the landing, which was unreachable"),
    }
}

/// A landing read once and then made unreachable answers from its copy
/// as last fetched, as it answered then, saying when and with the
/// remote's words; a revision landed after the copy was fetched is not
/// landed from it, never landed and never refused
/// (absent-refused-and-unreadable-are-three-answers).
fn a_landing_read_as_last_fetched(rig: &dyn LandingRig) {
    if !rig.reads_a_remote() {
        not_applicable("the landing reads no remote: the repository is the landing itself");
    }
    let branch = rig.branch();
    let recorded = if rig.records_verdicts() {
        vec![recorded("test", Outcome::Pass)]
    } else {
        vec![]
    };
    let first = rig.landed(&recorded);
    let since = rig.now();
    let landed = ok(rig.landing().landed(&branch, &first), "landed");
    let verdicts = ok(rig.landing().verdicts_of(&first), "verdicts-of");
    assert!(
        landed.landed,
        "{branch} has not landed {first}, which it landed"
    );
    assert_eq!(
        (&landed.read, &verdicts.read),
        (&Read::Source, &Read::Source),
        "a landing whose remote answers said it read a copy"
    );
    let later = rig.landed(&[]);
    let words = rig.unreachable();

    let landing = rig.landing();
    let again = ok(
        landing.landed(&branch, &first),
        "landed of a landed revision, the landing unreachable",
    );
    assert!(
        again.landed,
        "{branch} had landed {first} when last fetched, and was answered not landed"
    );
    as_fetched(&again.read, since, &words, "landed");
    let read_again = ok(
        landing.verdicts_of(&first),
        "verdicts-of a landed revision, the landing unreachable",
    );
    assert_eq!(
        read_again.verdicts, verdicts.verdicts,
        "verdicts-of answered otherwise from the copy"
    );
    as_fetched(&read_again.read, since, &words, "verdicts-of");

    let after = ok(
        landing.landed(&branch, &later),
        "landed of a revision landed after the copy",
    );
    assert!(
        !after.landed,
        "{later}, landed after the copy was fetched, was answered landed from it"
    );
    as_fetched(
        &after.read,
        since,
        &words,
        "landed of a revision landed after the copy",
    );
}

/// A result of `check` on the build `site@4f2a9c1`, by `signer`.
fn result(check: &str, outcome: Outcome, signer: &str) -> Recorded {
    Recorded {
        signer: SignerId::new(signer),
        ..recorded(check, outcome)
    }
}

/// That `read` holds each of `results` once, and nothing else.
fn holds_each_once(read: &[Verdict], results: &[Recorded]) {
    assert_eq!(
        read.len(),
        results.len(),
        "the landing recorded {results:?} at the revision and answered {read:?}"
    );
    for want in results {
        let held = read.iter().filter(|v| carries(v, want)).count();
        assert_eq!(
            held, 1,
            "the results read hold {want:?} {held} times, not once: {read:?}"
        );
    }
}

/// A landing answers no result at a revision where none is recorded, and
/// each one recorded there by its own signer, apart from the verdicts of
/// the merge that landed it, which stay as they were
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
fn results_recorded_at_a_revision(rig: &dyn LandingRig) {
    let bare = rig.landed(&[]);
    assert_eq!(
        ok(
            rig.landing().checks_at(&bare),
            "checks-at a revision with none"
        )
        .verdicts,
        [],
        "a revision with no result answered some"
    );
    if !rig.records_verdicts() {
        not_applicable("the landing records no verdicts");
    }
    let merge = [recorded("lint", Outcome::Pass)];
    let at = rig.landed(&merge);
    let results = [
        result("tools", Outcome::Pass, "forge"),
        result("e2e", Outcome::Fail, "forge"),
        result("tools", Outcome::Pass, "box"),
    ];
    rig.checked(&at, &results);
    let read = ok(rig.landing().checks_at(&at), "checks-at");
    holds_each_once(&read.verdicts, &results);
    for verdict in &read.verdicts {
        let signatures = &verdict.envelope.signatures;
        assert!(
            !signatures.is_empty() && signatures.iter().all(|s| s.signer == verdict.signer),
            "the signature on the result of {} names another signer than the result's",
            verdict.check
        );
    }
    let verdicts = ok(rig.landing().verdicts_of(&at), "verdicts-of").verdicts;
    holds_each_once(&verdicts, &merge);
}

/// A landing never read and made unreachable answers the results
/// unreadable with its words, never an empty set.
fn results_at_a_revision_that_cannot_be_read(rig: &dyn LandingRig) {
    let revision = rig.landed(&[]);
    let words = rig.unreachable();
    unreadable(
        rig.landing().checks_at(&revision),
        Seam::Landing,
        &words,
        "checks-at",
    );
}

/// A landing read once and then made unreachable answers the results as it
/// answered them then, saying when it fetched them and with the remote's
/// words.
fn results_at_a_revision_as_last_fetched(rig: &dyn LandingRig) {
    if !rig.reads_a_remote() {
        not_applicable("the landing reads no remote: the repository is the landing itself");
    }
    let at = rig.landed(&[]);
    if rig.records_verdicts() {
        rig.checked(&at, &[result("tools", Outcome::Pass, "forge")]);
    }
    let since = rig.now();
    let landed = ok(rig.landing().landed(&rig.branch(), &at), "landed");
    assert!(landed.landed, "{at}, which landed, was answered not landed");
    let first = ok(rig.landing().checks_at(&at), "checks-at");
    assert_eq!(
        first.read,
        Read::Source,
        "a landing whose remote answers said it read a copy"
    );
    let words = rig.unreachable();
    let again = ok(
        rig.landing().checks_at(&at),
        "checks-at, the landing unreachable",
    );
    assert_eq!(
        again.verdicts, first.verdicts,
        "checks-at answered otherwise from the copy"
    );
    as_fetched(&again.read, since, &words, "checks-at");
}

/// An ask for two checks at a landed revision is answered with each once,
/// in the order asked, as the landing says each stands, or, by a landing
/// that runs no check, refused naming the revision and each; and one that
/// cannot be made is unreadable with its words and never refused. No ask
/// changes the results at the revision
/// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version,
/// absent-refused-and-unreadable-are-three-answers).
fn checks_asked_for_at_a_revision(rig: &dyn LandingRig) {
    let (branch, at) = (rig.branch(), rig.landed(&[]));
    let checks = [
        Check::new("shop:load-test"),
        Check::new("shop:accessibility"),
    ];
    let landing = rig.landing();
    let ask = || landing.ask_checks(&branch, &at, &checks);
    let results = || ok(landing.checks_at(&at), "checks-at").verdicts;
    let before = results();
    if !rig.runs_checks() {
        match ask() {
            Err(SeamError::Refused(refused)) => match refused.why {
                Why::NotAsked {
                    revision,
                    checks: named,
                    ..
                } => assert_eq!(
                    (revision, named.as_slice()),
                    (at.clone(), checks.as_slice()),
                    "the refusal does not name what was asked for"
                ),
                why => panic!("an ask was refused for another reason: {why:?}"),
            },
            other => panic!("a landing that runs no check answered an ask {other:?}"),
        }
        assert_eq!(results(), before, "a refused ask changed the results");
        return;
    }
    let states = [
        AskState::Running,
        AskState::Waiting {
            why: Some("no machine may run it now".into()),
        },
    ];
    let answer: Vec<AskedCheck> = checks
        .iter()
        .cloned()
        .zip(states)
        .map(|(check, state)| AskedCheck { check, state })
        .collect();
    rig.answers(&at, &answer);
    let answered = ok(ask(), "an ask for checks");
    assert_eq!(
        answered.checks, answer,
        "the checks asked for were answered otherwise"
    );
    assert_eq!(answered.by.seam, Seam::Landing, "{:?}", answered.by);
    assert_eq!(results(), before, "an ask changed the results");
    let words = rig.cannot_be_asked();
    unreadable(ask(), Seam::Landing, &words, "an ask for checks");
}

/// A landing that names its judging revision answers it with its yes, from
/// itself and, where it reads a remote, as last fetched; a no names none
/// (the-policy-is-read-from-a-landed-revision).
fn the_judging_revision_as_the_landing_named_it(rig: &dyn LandingRig) {
    let (landed, judging) = match rig.judged() {
        Ok(named) => named,
        Err(why) => not_applicable(why),
    };
    let branch = rig.branch();
    let not = rig.not_landed();
    let named = |asked: &str| {
        let yes = ok(rig.landing().landed(&branch, &landed), asked);
        assert_eq!(
            (yes.landed, yes.judging.as_ref()),
            (true, Some(&judging)),
            "{asked}: {landed}, which {branch} landed naming {judging}"
        );
        let no = ok(rig.landing().landed(&branch, &not), asked);
        assert_eq!(
            (no.landed, no.judging),
            (false, None),
            "{asked}: {not}, which {branch} did not land"
        );
    };
    named("landed");
    if rig.reads_a_remote() {
        rig.unreachable();
        named("landed, the landing unreachable");
    }
}
