//! An installation's newest report read from the reports the drive store holds,
//! over the fakes: one property over every record of reports, and the
//! drive store's reports as last read never acted on
//! (a-pushed-machines-report-is-a-claim-beside-its-version). The newest
//! report across a rollback is the conformance suite's scenario.

use std::cell::Cell;
use std::rc::Rc;

use proptest::prelude::*;
use timber_core::{newest, Newest, Reported};
use timber_fakes::{FakeSigner, Fakes};
use timber_seams::{
    ChannelName, Claim, ClaimKind, ComponentName, Digest, DriveStore, Envelope, InstallationName,
    InstallationReport, Made, NamedSigner, Record, Revision, Seam, SeamError, SeamResult, Signer,
    SignerId, Source, Version, Why,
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
        for signature in &mut envelope.signatures {
            signature.keyid = KEY.into();
            signature.sig = b"a P-256 signature".to_vec();
        }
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

    fn verify(&self, attestation: &Envelope, signers: &[NamedSigner]) -> SeamResult<Made> {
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

        let answer = newest(&seams, &srv(), &lib(), &reporters).map(|counted| counted.newest);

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
            let none = newest(&seams, &srv(), &lib(), &[]);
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
    assert!(newest(&fakes.seams(), &srv(), &lib(), &reporters).is_ok());
    fakes.drive_store.unreachable(WORDS);
    match newest(&fakes.seams(), &srv(), &lib(), &reporters) {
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
fn newest_by(
    seams: &timber_seams::Seams,
    (component, installation): (&str, &str),
    reporters: &[NamedSigner],
) -> SeamResult<(Newest, String)> {
    newest(
        seams,
        &InstallationName::new(installation),
        &ComponentName::new(component),
        reporters,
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
