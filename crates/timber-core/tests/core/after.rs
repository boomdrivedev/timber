//! An installation's newest report read from the reports the drive store holds,
//! over the fakes: one property over every record of reports, and the
//! drive store's reports as last read never acted on
//! (a-pushed-machines-report-is-a-claim-beside-its-version); and a channel
//! that waits for checks alone moved by the policy's move
//! (stable-moves-once-every-requirement-of-its-policy-holds). The newest
//! report across a rollback is the conformance suite's scenario.

use std::cell::Cell;
use std::rc::Rc;

use proptest::prelude::*;
use timber_core::{newest, Newest, Reported};
use timber_fakes::{FakeSigner, Fakes};
use timber_seams::{
    ChannelName, Claim, ClaimKind, ComponentName, Digest, DriveStore, Envelope, InstallationName,
    InstallationReport, Made, NamedSigner, Record, Revision, Seam, SeamError, SeamResult, SignedAs,
    Signer, SignerId, Source, Version, Why,
};

/// The signer the policy lets claim a report.
const DEPLOYER: &str = "deployer";

/// A signer the policy lets claim reviews alone.
const DESK: &str = "desk";

/// A signer the policy lets claim a report, listed by a key only a key
/// service could tell its signature by.
const KMS: &str = "kms-deployer";

/// The key the policy lists [`KMS`] by.
const KEY: &str = "arn:aws:kms:us-east-1:111122223333:key/0b7c1f9e";

/// 2026-01-01T00:00:00Z.
const AT: u64 = 1_767_225_600;

const HOUR: u64 = 3_600;

/// A store's own words, carried verbatim
/// (absent-refused-and-unreadable-are-three-answers).
const WORDS: &str = "referrers of the index: 503 Service Unavailable\n\t\u{fc} ";

fn named(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

fn lib() -> ComponentName {
    ComponentName::new("lib")
}

fn srv() -> InstallationName {
    InstallationName::new("srv")
}

/// The index of `version` of `lib`.
fn index(version: &str) -> Digest {
    Digest::of(format!("{version}'s index").as_bytes())
}

/// Who signed a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// The signer the policy may let claim a report.
    Deployer,
    /// A signer the policy lets claim reviews alone.
    Desk,
    /// A signer the fake signer cannot tell, whose key only a key service
    /// could read.
    Kms,
}

/// One report an apply made and the drive store recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Applied {
    by: By,
    /// Of `srv`, else of `eu`.
    srv: bool,
    /// Of `lib`, else of `web`.
    lib: bool,
    /// On 0.2.0's index, else 0.1.0's.
    second: bool,
    /// The hours after [`AT`] the apply came at.
    hours: u64,
    /// The day the machine's clock said it converged on, which orders
    /// nothing.
    converged: u8,
}

fn made() -> impl Strategy<Value = Applied> {
    (
        prop_oneof![Just(By::Deployer), Just(By::Desk), Just(By::Kms)],
        prop::bool::weighted(0.8),
        prop::bool::weighted(0.8),
        any::<bool>(),
        0u64..4,
        1u8..10,
    )
        .prop_map(|(by, srv, lib, second, hours, converged)| Applied {
            by,
            srv,
            lib,
            second,
            hours,
            converged,
        })
}

/// `made`'s report, signed as its signer signs, recorded through the
/// drive store as an apply records it; the report and its envelope's digest.
fn kept(fakes: &Fakes, made: &Applied) -> Newest {
    let version = if made.second { "0.2.0" } else { "0.1.0" };
    let report = Reported {
        installation: InstallationName::new(if made.srv { "srv" } else { "eu" }),
        component: ComponentName::new(if made.lib { "lib" } else { "web" }),
        channel: ChannelName::new("stable"),
        version: Version::new(version),
        index: index(version),
        runs: index(version),
        converged_at: format!("2026-11-0{}T09:00:00Z", made.converged),
        at: AT + made.hours * HOUR,
        credentials: Default::default(),
    };
    let signer = match made.by {
        By::Deployer => DEPLOYER,
        By::Desk => DESK,
        By::Kms => KMS,
    };
    recorded(fakes, report, signer)
}

/// `report` signed as `signer` signs, [`KMS`] by its key service, and
/// recorded through the drive store as an apply records it; the report and
/// its envelope's digest.
fn recorded(fakes: &Fakes, report: Reported, signer: &str) -> Newest {
    let theirs = FakeSigner::new();
    let id = SignerId::new(signer);
    theirs.hold(&id);
    let mut envelope = theirs
        .sign(&report.claim(Revision::new("4f2a9c1")), &id)
        .unwrap();
    if signer == KMS {
        envelope = envelope.changed(|held| {
            for signature in &mut held.signatures {
                signature.keyid = KEY.into();
                signature.sig = b"a P-256 signature".to_vec();
            }
        });
    }
    fakes
        .drive_store
        .record(&Record::Report(InstallationReport {
            installation: report.installation.clone(),
            component: report.component.clone(),
            channel: report.channel.clone(),
            index: report.index.clone(),
            envelope: envelope.clone(),
        }))
        .unwrap();
    Newest {
        claim: envelope.digest(),
        report,
    }
}

/// A key service the binding reaches no further than: it answers
/// unreadable, naming [`KEY`], for an envelope signed under it, counting
/// each, and refuses any other.
struct KeyService {
    asked: Rc<Cell<usize>>,
}

impl Signer for KeyService {
    fn sign(&self, _: &Claim, identity: &SignerId) -> SeamResult<Envelope> {
        Err(SeamError::absent(
            &Source::new(Seam::Signer, "kms"),
            format!("the identity {identity}"),
        ))
    }

    fn verify(
        &self,
        attestation: &Envelope,
        signers: &[NamedSigner],
        _signed_as: SignedAs,
    ) -> SeamResult<Made> {
        let source = Source::new(Seam::Signer, "kms");
        if attestation.signatures.iter().any(|s| s.keyid == KEY) {
            self.asked.set(self.asked.get() + 1);
            return Err(SeamError::unreadable(
                &source,
                format!("the public half of {KEY}"),
                Some("status reaches no key service".into()),
            ));
        }
        Err(SeamError::refused(
            &source,
            Why::NoNamedSigner {
                checked: signers.iter().map(|n| n.id.clone()).collect(),
            },
            None,
        ))
    }

    fn reads(&self, listing: &NamedSigner) -> bool {
        listing.verified_by.starts_with("arn:") && listing.verified_by.contains(":kms:")
    }
}

proptest! {
    /// Whatever reports the drive store holds, an installation's newest is told
    /// from its own reports alone, of its installation and component, the
    /// latest by the moment its apply names, never by the machine's clock,
    /// the later recorded where two name one moment; each told in that
    /// order until one counts through a signer the policy lets claim a
    /// report, and none older told. One whose signer cannot be told before
    /// one counts is unreadable naming it and its key, since it may be the
    /// newest; none counting is absent naming the installation, saying so
    /// where the policy lets no signer claim a report; and the store is
    /// asked nothing
    /// (a-claim-counts-only-through-a-signer-the-policy-names,
    /// a-listed-signer-that-cannot-be-read-is-unreadable,
    /// status-reads-what-an-environment-runs-from-its-reports).
    #[test]
    fn the_newest_report_is_the_latest_apply_a_reporter_made_told_newest_first(
        reports in prop::collection::vec(made(), 0..5),
        deployer_reports in any::<bool>(),
        kms_reports in any::<bool>(),
    ) {
        let fakes = Fakes::new();
        let mut held: Vec<(Applied, Newest)> = Vec::new();
        for made in &reports {
            let newest = kept(&fakes, made);
            if !held.iter().any(|(m, _)| m == made) {
                held.push((*made, newest));
            }
        }
        let mut reporters = Vec::new();
        if deployer_reports {
            reporters.push(named(DEPLOYER, &[ClaimKind::Report]));
        }
        if kms_reports {
            reporters.push(NamedSigner {
                verified_by: KEY.into(),
                ..named(KMS, &[ClaimKind::Report])
            });
        }
        reporters.push(named(DESK, &[ClaimKind::Review]));
        let asked = Rc::new(Cell::new(0));
        let mut seams = fakes.seams();
        seams.signers.push(Box::new(KeyService { asked: asked.clone() }));

        let answer = newest(&seams, &srv(), &lib(), &reporters, None).map(|counted| counted.newest);

        let mut own: Vec<(usize, &(Applied, Newest))> = held
            .iter()
            .enumerate()
            .filter(|(_, (m, _))| m.srv && m.lib)
            .collect();
        own.sort_by_key(|(n, (m, _))| std::cmp::Reverse((m.hours, *n)));
        let first = own
            .iter()
            .map(|(_, held)| held)
            .find(|(m, _)| m.by == By::Kms || (m.by == By::Deployer && deployer_reports));
        match first {
            Some((m, untold)) if m.by == By::Kms => {
                let Err(SeamError::Unreadable(u)) = &answer else {
                    panic!("a newer report no signer could tell answered {answer:?}")
                };
                prop_assert_eq!(&u.source, &Source::new(Seam::Signer, "kms"));
                prop_assert!(u.what.contains(untold.claim.as_str()), "{}", u.what);
                prop_assert!(u.what.contains("installation srv of lib"), "{}", u.what);
                prop_assert!(u.what.contains(KEY), "{}", u.what);
                prop_assert_eq!(asked.get(), 1);
            }
            Some((_, counted)) => {
                prop_assert_eq!(&answer, &Ok(counted.clone()));
                prop_assert_eq!(asked.get(), 0, "a report older than the newest was told");
            }
            None => {
                let Err(SeamError::Absent(a)) = &answer else {
                    panic!("no counted report answered {answer:?}")
                };
                prop_assert!(a.what.contains("installation srv of lib"), "{}", a.what);
                // desk, listed beside them, may claim no report.
                prop_assert_eq!(
                    a.what.contains("the policy lets no signer claim a report"),
                    !deployer_reports && !kms_reports,
                    "{}", a.what
                );
                prop_assert_eq!(asked.get(), 0);
            }
        }
        prop_assert!(fakes.store.calls().is_empty(), "the store was asked");

        if !own.iter().any(|(_, (m, _))| m.by == By::Kms) {
            let none = newest(&seams, &srv(), &lib(), &[], None);
            let Err(SeamError::Absent(a)) = &none else {
                panic!("a policy letting no signer report answered {none:?}")
            };
            prop_assert!(a.what.contains("the policy lets no signer claim a report"), "{}", a.what);
        }
    }
}

#[test]
fn reports_the_drive_store_answers_as_last_read_are_unreadable_naming_the_store_in_its_words() {
    let fakes = Fakes::new();
    kept(
        &fakes,
        &Applied {
            by: By::Deployer,
            srv: true,
            lib: true,
            second: false,
            hours: 0,
            converged: 1,
        },
    );
    let reporters = [named(DEPLOYER, &[ClaimKind::Report])];
    assert!(newest(&fakes.seams(), &srv(), &lib(), &reporters, None).is_ok());
    fakes.drive_store.unreachable(WORDS);
    match newest(&fakes.seams(), &srv(), &lib(), &reporters, None) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert!(u.what.contains("as last read"), "{}", u.what);
            assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: Each reader counts an installation's reports through its
// own signers; No newest report is absent or unreadable, never a guess

/// `id`, which may claim a report of each of `installations` alone.
fn naming(id: &str, installations: &[&str]) -> NamedSigner {
    NamedSigner {
        installations: Some(installations.iter().map(ToString::to_string).collect()),
        ..named(id, &[ClaimKind::Report])
    }
}

/// `signer`'s report that `installation` of `component` runs `version`,
/// from an apply `hours` after [`AT`], recorded.
fn running(
    fakes: &Fakes,
    signer: &str,
    (component, installation): (&str, &str),
    version: &str,
    hours: u64,
) -> Newest {
    let report = Reported {
        installation: InstallationName::new(installation),
        component: ComponentName::new(component),
        channel: ChannelName::new("stable"),
        version: Version::new(version),
        index: index(version),
        runs: index(version),
        converged_at: "2026-11-01T09:00:00Z".into(),
        at: AT + hours * HOUR,
        credentials: Default::default(),
    };
    recorded(fakes, report, signer)
}

/// The newest report of `installation` of `component` through `reporters`,
/// with the signer that counted it.
pub(crate) fn newest_by(
    seams: &timber_seams::Seams,
    (component, installation): (&str, &str),
    reporters: &[NamedSigner],
) -> SeamResult<(Newest, String)> {
    newest(
        seams,
        &InstallationName::new(installation),
        &ComponentName::new(component),
        reporters,
        None,
    )
    .map(|counted| (counted.newest, counted.signer.to_string()))
}

#[test]
fn newest_through_the_installations_signers_passes_over_a_later_report_by_anothers() {
    let fakes = Fakes::new();
    let by_job = running(&fakes, "job", ("lib", "srv"), "0.1.0", 0);
    let by_mac = running(&fakes, "mac", ("lib", "srv"), "0.2.0", 1);
    let (job, mac) = (naming("job", &["lib.srv"]), naming("mac", &["lib.eu"]));
    let seams = fakes.seams();
    assert_eq!(
        newest_by(&seams, ("lib", "srv"), &[job.clone(), mac]),
        Ok((by_job, "job".into()))
    );
    // One that names no installation counts for each.
    assert_eq!(
        newest_by(
            &seams,
            ("lib", "srv"),
            &[job, named("mac", &[ClaimKind::Report])]
        ),
        Ok((by_mac, "mac".into()))
    );
}

#[test]
fn newest_through_the_installations_signers_tells_two_components_apart() {
    let fakes = Fakes::new();
    let of_web = running(&fakes, "job", ("web", "srv"), "0.1.0", 0);
    running(&fakes, "job", ("lib", "srv"), "0.2.0", 1);
    let reporters = [naming("job", &["web.srv"])];
    let seams = fakes.seams();
    assert_eq!(
        newest_by(&seams, ("web", "srv"), &reporters),
        Ok((of_web, "job".into()))
    );
    assert!(matches!(
        newest_by(&seams, ("lib", "srv"), &reporters),
        Err(SeamError::Absent(_))
    ));
}

#[test]
fn newest_through_the_installations_signers_says_where_none_may_report_it() {
    let fakes = Fakes::new();
    running(&fakes, "job", ("lib", "srv"), "0.1.0", 0);
    let seams = fakes.seams();
    let absent = |reporters: &[NamedSigner]| match newest_by(&seams, ("lib", "srv"), reporters) {
        Err(SeamError::Absent(a)) => a.what,
        other => panic!("answered {other:?}, not absent"),
    };
    let what = "a counted report of installation srv of lib";
    assert_eq!(
        absent(&[naming("job", &["lib.eu"])]),
        format!("{what}: the policy lets no signer claim a report of it")
    );
    for none_may in [vec![], vec![named(DESK, &[ClaimKind::Review])]] {
        assert_eq!(
            absent(&none_may),
            format!("{what}: the policy lets no signer claim a report")
        );
    }
    // One that may report it, and did not.
    assert_eq!(absent(&[naming("mac", &["lib.srv"])]), what);
}

#[test]
fn newest_through_the_installations_signers_asks_no_listing_of_anothers() {
    let fakes = Fakes::new();
    let of_srv = running(&fakes, "job", ("lib", "srv"), "0.1.0", 0);
    running(&fakes, "mac", ("lib", "eu"), "0.1.0", 0);
    let mac = NamedSigner {
        verified_by: "hello".into(),
        ..naming("mac", &["lib.eu"])
    };
    fakes.signer.not_read("hello");
    let reporters = [naming("job", &["lib.srv"]), mac];
    let seams = fakes.seams();
    assert_eq!(
        newest_by(&seams, ("lib", "srv"), &reporters),
        Ok((of_srv, "job".into()))
    );
    match newest_by(&seams, ("lib", "eu"), &reporters) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains("the listing hello"), "{}", u.what);
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

// Requirement: A check finds the version's index by its record first

#[test]
fn a_move_on_reports_judges_the_reported_index_in_its_recorded_store() {
    use crate::follow::{
        after, bound, followed_over, gate, move_to, moved_to, only, report, to, two_recorded_as,
        Two, AT, DEPLOYER as REPORTER, HOUR,
    };
    let Two { world, second, .. } = two_recorded_as("first");
    after(&world, "second", &["srv"], bound(vec![], &[gate()], &[]));
    move_to(&world, to("0.1.0"), AT);
    move_to(&world, to("0.2.0"), AT + HOUR);
    report(&world, REPORTER, "srv", ("0.2.0", &second), AT + 2 * HOUR);
    let bound_store = timber_fakes::FakeStore::named("second");
    let mut seams = world.fakes.seams();
    seams.store = Box::new(bound_store.clone());
    let before = world.fakes.store.calls().len();
    let answer = only(followed_over(&world, &seams, AT + 2 * HOUR), "second");
    assert_eq!(moved_to(&answer), (Version::new("0.2.0"), second.clone()));
    assert!(
        world.fakes.store.calls()[before..].iter().any(|c| {
            c.op == timber_fakes::StoreOp::Read && c.given["digest"] == serde_json::json!(second)
        }),
        "the reported index was not read in first"
    );
    assert!(
        !bound_store
            .calls()
            .iter()
            .any(|c| c.op == timber_fakes::StoreOp::Read),
        "the bound store was asked of the index: {:?}",
        bound_store.calls()
    );
}

// Requirement: A channel that waits for checks alone moves by itself

/// An auto `stable` bound to `beta` and requiring two checks, and nothing
/// else, moved by the policy's move with no person's act.
mod on_checks {
    use crate::follow::on_requirements::{cause_of, grown, moved_on, stable_on, the_one, Held};
    use crate::follow::{chain_of, counts, followed, moved_to, of, written_since, AT, HOUR};
    use crate::world::{required_check, World, E2E, FORGE, TOOLS};
    use timber_core::{After, Promoted};
    use timber_seams::{Cause, Digest, Envelope, Outcome, Seam, SeamError, SeamResult, Why};

    use super::WORDS;

    /// `stable` at the first of four versions, `beta` having moved to each
    /// since: the world, the versions, oldest first, and `beta`'s
    /// promotion to each.
    fn four_on_beta() -> (World, Vec<Held>, Vec<Envelope>) {
        let (world, held) = grown(2);
        stable_on(&world, [TOOLS, E2E].map(required_check).to_vec(), true);
        moved_on(&world, "stable", &held[0], AT - 24 * HOUR);
        let promotions = held
            .iter()
            .zip(0..)
            .map(|(version, n)| moved_on(&world, "beta", version, AT + n * HOUR))
            .collect();
        (world, held, promotions)
    }

    /// Both checks passed at `version`'s revision, `cli:test-e2e` first; the
    /// two results in the policy's order.
    fn passes(world: &World, version: &Held) -> [Digest; 2] {
        let e2e = world.checked(&version.revision, E2E, Outcome::Pass, FORGE);
        let tools = world.checked(&version.revision, TOOLS, Outcome::Pass, FORGE);
        [tools, e2e]
    }

    /// `stable`'s answer to `timber follow` with no version.
    fn stable_followed(world: &World) -> SeamResult<After> {
        the_one(followed(world, AT + 24 * HOUR), "stable")
    }

    /// The newest version lacks one check, so `stable` moves to the one
    /// before it, its cause `beta`'s promotion to that version and then
    /// each result that met a check, in the policy's order.
    #[test]
    fn stable_moves_on_checks_alone_to_the_newest_version_meeting_each() {
        let (world, held, promotions) = four_on_beta();
        passes(&world, &held[1]);
        let [tools, e2e] = passes(&world, &held[2]);
        world.checked(&held[3].revision, TOOLS, Outcome::Pass, FORGE);
        let answer = stable_followed(&world);
        assert_eq!(moved_to(&answer).1, held[2].index);
        assert_eq!(
            cause_of(&world, "stable"),
            Some(Cause::Requirements(vec![
                promotions[2].digest(),
                tools.clone(),
                e2e.clone()
            ]))
        );
        let made = chain_of(&world, &of("stable")).pop().unwrap();
        assert_eq!(made.asker, timber_seams::Asker::Ci);
        assert_eq!(made.policy.claims[..2], [tools, e2e]);
    }

    /// A version that failed a check is passed over for the one before it.
    #[test]
    fn stable_moves_on_checks_alone_past_a_version_that_failed() {
        let (world, held, _) = four_on_beta();
        passes(&world, &held[1]);
        passes(&world, &held[2]);
        world.checked(&held[2].revision, E2E, Outcome::Fail, FORGE);
        assert_eq!(moved_to(&stable_followed(&world)).1, held[1].index);
    }

    /// A version that the policy withdraws is passed over for the one before
    /// it, and is the answer once `stable` is at that one.
    #[test]
    fn stable_moves_past_a_withdrawn_version_to_the_one_before_it() {
        let (world, held, _) = four_on_beta();
        for version in &held {
            passes(&world, version);
        }
        let next = world.next("fix: the newest version is withdrawn");
        let newest = held[3].version.as_str();
        let declared = crate::withdrawn::withdrawing(newest);
        world.fakes.policy.declares_at_revision(&next, declared);
        assert_eq!(moved_to(&stable_followed(&world)).1, held[2].index);
        let Err(SeamError::Refused(not)) = stable_followed(&world) else {
            panic!("stable moved on, or waits")
        };
        assert!(
            matches!(&not.why, Why::Withdrawn { version, .. } if version.as_str() == newest),
            "{not:?}"
        );
    }

    /// A person moved `beta` on to a bolt's version of a higher number:
    /// `stable` moves to `main`'s newest version that meets both checks, then
    /// waits on `main`'s newest. Once both pass there, which is where the
    /// bolt's version was made too, it moves to that one, and never to the
    /// bolt's.
    #[test]
    fn stable_never_moves_on_checks_alone_to_a_bolts_version() {
        let (world, held, _) = four_on_beta();
        let mut bolts = held[3].clone();
        bolts.version = "9.0.0-bolt.x.1".into();
        moved_on(&world, "beta", &bolts, AT + 5 * HOUR);
        passes(&world, &held[2]);
        let answer = stable_followed(&world);
        assert_eq!(moved_to(&answer).1, held[2].index);
        match stable_followed(&world) {
            Ok(After::Waits { waits, .. }) => assert_eq!(waits.version.as_str(), held[3].version),
            other => panic!("stable did not wait on main's newest version: {other:?}"),
        }

        passes(&world, &held[3]);
        let (version, index) = moved_to(&stable_followed(&world));
        assert_eq!(version.as_str(), held[3].version);
        assert_eq!(index, held[3].index);
        let moves = chain_of(&world, &of("stable")).len();
        match stable_followed(&world) {
            Ok(After::Promoted(Promoted::There { .. })) => {}
            other => panic!("the policy went on to a bolt's version: {other:?}"),
        }
        assert_eq!(chain_of(&world, &of("stable")).len(), moves);
    }

    /// Where no version meets both, `stable` waits on the newest, naming
    /// each check it lacks; once they pass, the next run moves it.
    #[test]
    fn stable_waits_then_moves_on_checks_alone_once_they_pass() {
        let (world, held, _) = four_on_beta();
        let before = counts(&world);
        let Ok(After::Waits { waits, .. }) = stable_followed(&world) else {
            panic!("stable did not wait")
        };
        assert_eq!(waits.index, held[3].index);
        assert_eq!(waits.checks.len(), 2, "{waits}");
        assert_eq!(written_since(&world, before), (0, 0));
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
        passes(&world, &held[3]);
        assert_eq!(moved_to(&stable_followed(&world)).1, held[3].index);
        assert!(matches!(
            stable_followed(&world),
            Ok(After::Promoted(Promoted::There { .. }))
        ));
    }

    /// The landing answering the results as last fetched leaves `stable`
    /// unreadable with its words, whatever the copy holds: nothing is
    /// signed, appended or recorded.
    #[test]
    fn stable_never_moves_on_checks_alone_read_as_last_fetched() {
        let (world, held, _) = four_on_beta();
        for version in &held {
            passes(&world, version);
        }
        world.fakes.landing.unreachable(WORDS);
        let before = counts(&world);
        match stable_followed(&world) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source.seam, Seam::Landing);
                assert!(u.what.contains(held[3].revision.as_str()), "{}", u.what);
                assert_eq!(u.said.unwrap().as_bytes(), WORDS.as_bytes());
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
        assert_eq!(written_since(&world, before), (0, 0));
        assert!(world.fakes.drive_store.refusals_recorded().is_empty());
        assert_eq!(chain_of(&world, &of("stable")).len(), 1);
    }
}
