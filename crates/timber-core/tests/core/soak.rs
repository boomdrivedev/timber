//! timber's one reading of a soak, over the fakes: a soak counts the
//! versions after it, ends at a failed apply its target gave and at a move
//! back of the channel its installation follows, and says how long it ran
//! (a-soak-counts-the-versions-after-it,
//! a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

use std::collections::BTreeMap;

use crate::world::Keyed;
use timber_core::check::Chained;
use timber_core::soak::{judged, Soak, Soaking};
use timber_core::{Landed, Names, Reported, SignerEntries};
use timber_fakes::{FakeDriveStore, FakePolicy, FakeSigner, Fakes};
use timber_seams::{
    Act, ActRefused, Asker, Branch, Chain, ChannelId, ChannelName, ClaimKind, ComponentName,
    DeclaredPolicy, Digest, DriveStore, Envelope, HeldReports, HeldSignedPolicies,
    InstallationName, InstallationReport, Moved, NamedSigner, Promotion, Publish, Read, Record,
    Revision, Satisfied, Seam, SeamError, SeamResult, Seams, Signer, SignerId, SoakTime, Source,
    StoreSync, Version,
};

/// Monday 2026-11-30, 09:00 UTC.
const MONDAY: u64 = 1_796_029_200;
const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;

/// The signer the policy lets claim a report.
const DEPLOYER: &str = "deployer";

/// A signer the policy lets claim reviews alone.
const DESK: &str = "desk";

fn lib() -> ComponentName {
    ComponentName::new("lib")
}

fn staging() -> InstallationName {
    InstallationName::new("staging")
}

fn beta() -> ChannelId {
    ChannelId::new(Some(lib()), ChannelName::new("beta"))
}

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

/// `deployer`, which may claim a report, and `desk`, which may claim
/// reviews alone, as a required soak names them.
fn reporters() -> Vec<NamedSigner> {
    vec![
        named(DEPLOYER, &[ClaimKind::Report]),
        named(DESK, &[ClaimKind::Review]),
    ]
}

fn index(version: &str) -> Digest {
    Digest::of(format!("{version}'s index").as_bytes())
}

/// `seconds` since the Unix epoch as the RFC 3339 time a target tells.
fn rfc3339(seconds: u64) -> String {
    jiff::Timestamp::from_second(seconds as i64)
        .unwrap()
        .to_string()
}

/// `by`'s report that `staging` runs `version`, its target converged at
/// `converged`, its apply begun five minutes before, recorded through the
/// drive store as an apply records it; the envelope's digest.
fn reported(fakes: &Fakes, version: &str, converged: u64, by: &str) -> Digest {
    reported_as(fakes, version, converged - 300, rfc3339(converged), by)
}

fn reported_as(fakes: &Fakes, version: &str, at: u64, converged_at: String, by: &str) -> Digest {
    let report = Reported {
        installation: staging(),
        component: lib(),
        channel: ChannelName::new("beta"),
        version: Version::new(version),
        index: index(version),
        runs: index(version),
        converged_at,
        at,
        credentials: Default::default(),
    };
    let signer = FakeSigner::new();
    let id = SignerId::new(by);
    signer.hold(&id);
    let envelope = signer
        .sign(&report.claim(Revision::new("4f2a9c1")), &id)
        .unwrap();
    fakes
        .drive_store
        .record(&Record::Report(InstallationReport {
            installation: staging(),
            component: lib(),
            channel: ChannelName::new("beta"),
            index: index(version),
            envelope: envelope.clone(),
        }))
        .unwrap();
    envelope.digest()
}

/// An apply of `staging` refused at `at` by a source of `seam`, recorded.
fn refused(fakes: &Fakes, seam: Seam, at: u64) {
    fakes
        .drive_store
        .record(&Record::Refusal(ActRefused {
            act: Act::Apply,
            branch: None,
            revision: None,
            component: Some(lib()),
            version: None,
            channel: Some(ChannelName::new("beta")),
            installation: Some(staging()),
            index: None,
            source: Source::new(seam, "fake"),
            words: "the apply did not converge".into(),
            at,
        }))
        .unwrap();
}

/// `beta` moved from `from`, or from nothing, to `to` at `at`, appended
/// to its chain after `predecessor`; the envelope.
fn moved(
    fakes: &Fakes,
    from: Option<&str>,
    to: &str,
    at: u64,
    predecessor: Option<&Envelope>,
) -> Envelope {
    let moved = |version: &str| Moved {
        version: Version::new(version),
        index: index(version),
    };
    let promotion = Promotion {
        channel: ChannelName::new("beta"),
        component: lib(),
        to: moved(to),
        from: from.map(moved),
        predecessor: predecessor.map(Envelope::digest),
        asker: Asker::Ci,
        cause: None,
        executor: None,
        policy: Satisfied {
            revision: Revision::new("4f2a9c1"),
            claims: vec![],
        },
        at,
    };
    let signer = FakeSigner::new();
    let main = SignerId::new("main");
    signer.hold(&main);
    let envelope = signer
        .sign(&promotion.claim(Revision::new("4f2a9c1")), &main)
        .unwrap();
    fakes
        .drive_store
        .append(
            &beta(),
            &envelope,
            predecessor.map(Envelope::digest).as_ref(),
        )
        .unwrap();
    envelope
}

/// The soak of `staging` for `soak_time` of `version`, judged as of `at`,
/// by any check but the policy's move.
fn soak(fakes: &Fakes, version: &str, soak_time: &str, at: u64) -> Result<Soak, SeamError> {
    soaked(fakes, version, soak_time, at, false)
}

fn soaked(
    fakes: &Fakes,
    version: &str,
    soak_time: &str,
    at: u64,
    acted: bool,
) -> Result<Soak, SeamError> {
    soaked_over(&fakes.seams(), version, soak_time, at, acted)
}

fn soaked_over(
    seams: &Seams,
    version: &str,
    soak_time: &str,
    at: u64,
    acted: bool,
) -> Result<Soak, SeamError> {
    soaked_by(seams, &reporters(), version, soak_time, at, acted)
}

fn soaked_by(
    seams: &Seams,
    reporters: &[NamedSigner],
    version: &str,
    soak_time: &str,
    at: u64,
    acted: bool,
) -> Result<Soak, SeamError> {
    soaked_through(
        seams,
        (reporters, &entries_at(&head(), &head())),
        version,
        soak_time,
        at,
        acted,
    )
}

/// The landed head's revision, and the one a move counted a report at.
fn head() -> Revision {
    Revision::new("7b0e3d9")
}

fn before() -> Revision {
    Revision::new("4f2a9c1")
}

/// The entries at `head` of a policy whose requirement was read there, the
/// deployer listed under one key before and another at the head.
fn entries_at(head: &Revision, read_at: &Revision) -> SignerEntries {
    SignerEntries::at_head(&deployer_rekeyed(), head, read_at).unwrap()
}

/// The policy that lists the deployer under one key before the head and
/// another at it.
fn deployer_rekeyed() -> FakePolicy {
    let policy = FakePolicy::new();
    let mut listed = reporters();
    policy.signers_at(&before(), &listed);
    listed[0].verified_by = "deployer's new key".into();
    policy.signers_at(&head(), &listed);
    policy
}

/// The soak judged at the head, each report told through `reporters`, read
/// there, by `entries`.
fn soaked_through(
    seams: &Seams,
    (reporters, entries): (&[NamedSigner], &SignerEntries),
    version: &str,
    soak_time: &str,
    at: u64,
    acted: bool,
) -> Result<Soak, SeamError> {
    let (installation, component, follows) = (staging(), lib(), beta());
    let version = Version::new(version);
    let soak_time = SoakTime::parse(soak_time).unwrap();
    judged(
        &Chained(seams.drive_store.as_ref()),
        &seams.signers,
        &timber_core::names::own(seams),
        &Soaking {
            installation: &installation,
            component: &component,
            follows: &follows,
            reporters: Names {
                signers: reporters,
                read_at: &head(),
            },
            entries,
            version: &version,
            soak_time: &soak_time,
            at,
            acted,
        },
    )
}

/// A busy staging, reporting a version each day, soaks each version on the
/// versions after it: as of Wednesday 09:00 the soak of 1.4.1 for 48h
/// holds, met by its own report, and 1.4.2's has run 24h.
#[test]
fn a_busy_staging_soaks_each_version_on_the_ones_after_it() {
    let fakes = Fakes::new();
    let first = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    reported(&fakes, "1.4.2", MONDAY + DAY, DEPLOYER);
    reported(&fakes, "1.4.3", MONDAY + 2 * DAY, DEPLOYER);
    let wednesday = MONDAY + 2 * DAY;
    assert_eq!(
        soak(&fakes, "1.4.1", "48h", wednesday),
        Ok(Soak::Holds { report: first })
    );
    assert_eq!(
        soak(&fakes, "1.4.2", "48h", wednesday),
        Ok(Soak::Wanting { ran: Some(DAY) })
    );
    assert_eq!(
        soak(&fakes, "1.4.1", "48h", wednesday - 1),
        Ok(Soak::Wanting {
            ran: Some(2 * DAY - 1)
        }),
        "a report made after the moment judged was counted"
    );
}

/// A soak time holds from its last second in the units of a second and of
/// a week too, and not a second before.
#[test]
fn length_of_time_in_seconds_or_weeks_holds_from_its_last_second() {
    let fakes = Fakes::new();
    let first = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    for (soak_time, seconds) in [("90s", 90), ("1w", 7 * DAY)] {
        assert_eq!(
            soak(&fakes, "1.4.1", soak_time, MONDAY + seconds - 1),
            Ok(Soak::Wanting {
                ran: Some(seconds - 1)
            }),
            "{soak_time}"
        );
        assert_eq!(
            soak(&fakes, "1.4.1", soak_time, MONDAY + seconds),
            Ok(Soak::Holds {
                report: first.clone()
            }),
            "{soak_time}"
        );
    }
}

/// A version staging never ran, nor any later one, is wanting with no
/// report that started its soak.
#[test]
fn a_version_staging_never_ran_is_wanting_with_no_start() {
    let fakes = Fakes::new();
    reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    assert_eq!(
        soak(&fakes, "1.4.2", "1h", MONDAY + 2 * DAY),
        Ok(Soak::Wanting { ran: None })
    );
}

/// A report by a signer the policy does not let claim a report counts for
/// no soak (a-claim-counts-only-through-a-signer-the-policy-names).
#[test]
fn a_report_its_signer_may_not_make_starts_no_soak() {
    let fakes = Fakes::new();
    reported(&fakes, "1.4.1", MONDAY, DESK);
    assert_eq!(
        soak(&fakes, "1.4.1", "1h", MONDAY + 2 * DAY),
        Ok(Soak::Wanting { ran: None })
    );
}

/// `mac`, which names `production`, reports staging first and starts no
/// soak on it; the soak starts at the first report by `job`, which names
/// `staging`.
#[test]
fn a_soak_starts_at_its_installations_signers_report() {
    let fakes = Fakes::new();
    let naming = |id: &str, installation: &str| NamedSigner {
        installations: Some(vec![format!("lib.{installation}")]),
        ..named(id, &[ClaimKind::Report])
    };
    let reporters = [naming("mac", "production"), naming("job", "staging")];
    let soak = |at: u64| soaked_by(&fakes.seams(), &reporters, "1.4.1", "1h", at, false).unwrap();
    reported(&fakes, "1.4.1", MONDAY, "mac");
    assert_eq!(soak(MONDAY + DAY), Soak::Wanting { ran: None });

    let by_job = reported(&fakes, "1.4.1", MONDAY + DAY, "job");
    assert_eq!(soak(MONDAY + DAY + 600), Soak::Wanting { ran: Some(600) });
    assert_eq!(soak(MONDAY + DAY + HOUR), Soak::Holds { report: by_job });
}

/// A failed apply its target gave ends every soak on staging: 1.4.1's
/// soak runs again from the next report, 1.4.2's.
#[test]
fn a_failed_apply_on_staging_ends_its_soak() {
    let fakes = Fakes::new();
    reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    refused(&fakes, Seam::Target, MONDAY + DAY - HOUR);
    reported(&fakes, "1.4.2", MONDAY + DAY + HOUR, DEPLOYER);
    assert_eq!(
        soak(&fakes, "1.4.1", "48h", MONDAY + 2 * DAY),
        Ok(Soak::Wanting {
            ran: Some(DAY - HOUR)
        })
    );
    assert_eq!(
        soak(&fakes, "1.4.1", "48h", MONDAY + DAY - HOUR - 1),
        Ok(Soak::Wanting {
            ran: Some(DAY - HOUR - 1)
        }),
        "a refusal recorded after the moment judged ended the soak"
    );
}

/// beta moved back from 1.4.2 to 1.4.1 ends every soak on staging, which
/// follows it: 1.4.1's soak runs from staging's report of it after.
#[test]
fn beta_moved_back_ends_each_soak_on_staging() {
    let fakes = Fakes::new();
    let first = moved(&fakes, None, "1.4.1", MONDAY - DAY, None);
    let second = moved(&fakes, Some("1.4.1"), "1.4.2", MONDAY - HOUR, Some(&first));
    reported(&fakes, "1.4.2", MONDAY, DEPLOYER);
    moved(&fakes, Some("1.4.2"), "1.4.1", MONDAY + DAY, Some(&second));
    reported(&fakes, "1.4.1", MONDAY + DAY + HOUR / 2, DEPLOYER);
    assert_eq!(
        soak(&fakes, "1.4.1", "24h", MONDAY + 2 * DAY),
        Ok(Soak::Wanting {
            ran: Some(DAY - HOUR / 2)
        })
    );
}

/// A refusal of an apply the check gave, not the target, ends no soak:
/// the installation ran nothing wrong.
#[test]
fn a_refusal_the_check_gave_ends_no_soak() {
    let fakes = Fakes::new();
    let first = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    refused(&fakes, Seam::Policy, MONDAY + DAY);
    assert_eq!(
        soak(&fakes, "1.4.1", "48h", MONDAY + 2 * DAY),
        Ok(Soak::Holds { report: first })
    );
}

/// staging has run 1.4.1 for twenty hours of forty-eight: the soak is
/// wanting, naming the twenty hours.
#[test]
fn twenty_hours_of_forty_eight_is_wanting_naming_twenty_hours() {
    let fakes = Fakes::new();
    reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    assert_eq!(
        soak(&fakes, "1.4.1", "48h", MONDAY + 20 * HOUR),
        Ok(Soak::Wanting {
            ran: Some(20 * HOUR)
        })
    );
}

/// A report whose `converged_at` does not parse makes the soak unreadable
/// naming the report.
#[test]
fn a_converged_at_that_does_not_parse_is_unreadable_naming_the_report() {
    let fakes = Fakes::new();
    let report = reported_as(&fakes, "1.4.1", MONDAY, "Monday morning".into(), DEPLOYER);
    match soak(&fakes, "1.4.1", "1h", MONDAY + DAY) {
        Err(SeamError::Unreadable(u)) => {
            assert!(u.what.contains(report.as_str()), "{}", u.what);
            assert!(u.what.contains("Monday morning"), "{}", u.what);
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// The policy's move reads the reports from the drive store's source
/// alone: as last read, the soak is unreadable naming the drive store.
#[test]
fn the_policys_move_on_reports_as_last_read_is_unreadable_naming_the_drive_store() {
    let fakes = Fakes::new();
    let first = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    assert_eq!(
        soaked(&fakes, "1.4.1", "1h", MONDAY + DAY, true),
        Ok(Soak::Holds {
            report: first.clone()
        })
    );
    fakes.drive_store.unreachable("the source did not answer");
    match soaked(&fakes, "1.4.1", "1h", MONDAY + DAY, true) {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::DriveStore);
            assert!(u.what.contains("as last read"), "{}", u.what);
        }
        other => panic!("answered {other:?}, not unreadable"),
    }
}

/// What the drive store answers as last read, the rest from its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    /// The chain of each channel.
    Chain,
    /// Its own read, under which it answers the refusals.
    Read,
}

/// The fake drive store, answering `kept` as last read.
struct AsLastRead {
    inner: FakeDriveStore,
    kept: Kept,
}

impl AsLastRead {
    fn kept() -> Read {
        Read::Kept {
            at: MONDAY,
            said: "the source did not answer".into(),
        }
    }
}

impl DriveStore for AsLastRead {
    fn append(
        &self,
        channel: &ChannelId,
        promotion: &Envelope,
        predecessor: Option<&Digest>,
    ) -> SeamResult<Digest> {
        self.inner.append(channel, promotion, predecessor)
    }
    fn chain(&self, channel: &ChannelId) -> SeamResult<Chain> {
        let chain = match self.inner.chain(channel) {
            Err(SeamError::Absent(_)) if self.kept == Kept::Chain => Chain {
                claims: vec![],
                read: Read::Source,
            },
            answer => answer?,
        };
        Ok(match self.kept {
            Kept::Chain => Chain {
                read: Self::kept(),
                ..chain
            },
            Kept::Read => chain,
        })
    }
    fn record(&self, record: &Record) -> SeamResult<()> {
        self.inner.record(record)
    }
    fn published(&self, component: Option<&ComponentName>) -> SeamResult<Vec<Publish>> {
        self.inner.published(component)
    }
    fn reports(
        &self,
        installation: &InstallationName,
        component: &ComponentName,
    ) -> SeamResult<HeldReports> {
        self.inner.reports(installation, component)
    }
    fn refusals(&self) -> SeamResult<Vec<ActRefused>> {
        self.inner.refusals()
    }
    fn policies(&self) -> SeamResult<Vec<DeclaredPolicy>> {
        self.inner.policies()
    }
    fn signed_policies(&self) -> SeamResult<HeldSignedPolicies> {
        self.inner.signed_policies()
    }
    fn sync(&self) -> SeamResult<StoreSync> {
        self.inner.sync()
    }
    fn tree(&self) -> SeamResult<timber_seams::domain::Tree> {
        self.inner.tree()
    }

    fn roots(&self, sizes: &[u64]) -> SeamResult<Vec<Option<timber_seams::domain::Root>>> {
        self.inner.roots(sizes)
    }

    fn place(&self, envelope: &Digest) -> SeamResult<timber_seams::Placed> {
        self.inner.place(envelope)
    }
    fn read(&self) -> SeamResult<Read> {
        match self.kept {
            Kept::Read => Ok(Self::kept()),
            Kept::Chain => self.inner.read(),
        }
    }
}

/// The fakes' seams, their drive store answering `kept` as last read.
fn as_last_read(fakes: &Fakes, kept: Kept) -> Seams {
    let mut seams = fakes.seams();
    seams.drive_store = Box::new(AsLastRead {
        inner: fakes.drive_store.clone(),
        kept,
    });
    seams
}

/// Where the drive store answers the chain of `beta`, which staging
/// follows, as last read, or its own read, under which it answers the
/// refusals, the policy's move answers the soak unreadable naming the
/// drive store and what it answered so, since a copy behind may lack a
/// move back or a failed apply; any other check judges it as before
/// (nothing-acts-on-a-chain-read-as-last-read).
#[test]
fn the_policys_move_on_a_chain_or_refusals_as_last_read_is_unreadable_naming_them() {
    let fakes = Fakes::new();
    moved(&fakes, None, "1.4.1", MONDAY - DAY, None);
    let first = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    for (kept, what) in [
        (Kept::Chain, format!("the chain of {}", beta())),
        (Kept::Read, "the refusals".to_string()),
    ] {
        let seams = as_last_read(&fakes, kept);
        match soaked_over(&seams, "1.4.1", "1h", MONDAY + DAY, true) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source.seam, Seam::DriveStore, "{kept:?}");
                assert!(u.what.starts_with(&what), "{kept:?}: {}", u.what);
                assert!(u.what.contains("as last read"), "{kept:?}: {}", u.what);
                assert_eq!(u.said.as_deref(), Some("the source did not answer"));
            }
            other => panic!("{kept:?} answered {other:?}, not unreadable"),
        }
        assert_eq!(
            soaked_over(&seams, "1.4.1", "1h", MONDAY + DAY, false),
            Ok(Soak::Holds {
                report: first.clone()
            }),
            "{kept:?}"
        );
    }
}

// Requirement: An apply counts a claim its move counted through the entry
// at the move's revision

/// The seams of `fakes`, whose signer's signature of `report` verifies
/// under the deployer's older key alone.
fn under_the_older_key(fakes: &Fakes, report: &Digest) -> Seams {
    Seams {
        signers: vec![Box::new(Keyed {
            inner: fakes.signer.clone(),
            under: BTreeMap::from([(report.clone(), reporters()[0].verified_by.clone())]),
        })],
        ..fakes.seams()
    }
}

/// The deployer as a requirement read at the head names it, under its new
/// key.
fn at_the_head() -> Vec<NamedSigner> {
    timber_seams::Policy::signers(&deployer_rekeyed(), &head()).unwrap()
}

/// The head lists the deployer under a new key, and a move counted the
/// report that the older one signed: the report is told by the entry at the
/// move's revision, and the soak holds, met by it.
#[test]
fn a_report_a_move_counted_is_told_by_the_moves_revision() {
    let fakes = Fakes::new();
    let report = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    let main = Branch::new("main");
    fakes.landing.land(&main, &before());
    let landed = Landed::check(&fakes.landing, &main, &before()).unwrap();
    let mut entries = entries_at(&head(), &head());
    entries
        .counted_by(&deployer_rekeyed(), &landed, std::slice::from_ref(&report))
        .unwrap();
    let seams = under_the_older_key(&fakes, &report);
    let through = (&at_the_head()[..], &entries);
    assert_eq!(
        soaked_through(&seams, through, "1.4.1", "24h", MONDAY + DAY, false),
        Ok(Soak::Holds { report })
    );
}

/// No move counted the report, so it is told by the head's entry, under
/// whose key it was not signed, and starts no soak.
#[test]
fn a_report_no_move_counted_is_told_by_the_head() {
    let fakes = Fakes::new();
    let report = reported(&fakes, "1.4.1", MONDAY, DEPLOYER);
    let entries = entries_at(&head(), &head());
    let seams = under_the_older_key(&fakes, &report);
    let through = (&at_the_head()[..], &entries);
    assert_eq!(
        soaked_through(&seams, through, "1.4.1", "24h", MONDAY + DAY, false),
        Ok(Soak::Wanting { ran: None })
    );
}
