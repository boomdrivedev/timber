//! An installation's reports as every check reads them: the body of a
//! report claim, and the reports the drive store holds of one
//! installation, read by body and none yet counted
//! (timbers-records-are-events-of-its-store-for-each-drive,
//! nothing-acts-on-a-chain-read-as-last-read).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use timber_seams::{
    moment, utc, ChannelName, Claim, ClaimKind, ComponentName, CredentialName, Digest, Envelope,
    Fingerprint, HeldReport, HeldReports, InstallationName, Read, Revision, Seam, SeamError,
    SeamResult, Source, Version, BOUND,
};

use crate::checking::Chains;

/// The body of a report claim, what the host that ran an apply observed
/// the target answer once it converged: the installation and its
/// component, the channel it follows, the version and index applied, the
/// digest the target reported it runs and the time the target says it
/// converged, and `at`, the moment of the apply that made it, in seconds
/// since the Unix epoch, by which an installation's newest report is
/// ordered. A claim is signed with both times as RFC 3339 text in UTC, and one
/// of before, whose `at` is seconds and whose `converged_at` is as the target
/// wrote it, reads too. `credentials` names the fingerprint of each credential
/// the apply used, by its name, and is left out where the apply used none, so
/// a report with none is as one made before it
/// (each-report-names-a-fingerprint-of-each-credential-it-used).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reported {
    #[serde(alias = "environment")] // boom: allow environment
    pub installation: InstallationName,
    pub component: ComponentName,
    pub channel: ChannelName,
    pub version: Version,
    pub index: Digest,
    pub runs: Digest,
    pub converged_at: String,
    #[serde(deserialize_with = "timber_seams::moment::seconds")]
    pub at: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub credentials: BTreeMap<CredentialName, Fingerprint>,
}

impl Reported {
    /// The report `claim` holds, or `None` for a claim of another kind,
    /// one whose body is not a report's, or one about another digest than
    /// the index it reports.
    pub fn of(claim: &Claim) -> Option<Reported> {
        if claim.kind != ClaimKind::Report {
            return None;
        }
        let reported: Reported = serde_json::from_value(claim.body.clone()).ok()?;
        (reported.index == claim.subject).then_some(reported)
    }

    /// The claim about the index applied, made for `revision`, the
    /// revision the index names, with no build identity, which a report
    /// has none of (every-claim-names-its-revision-and-its-build), its moment
    /// as RFC 3339 text in UTC
    /// (a-recorded-time-is-rfc-3339-in-a-field-named-at).
    pub fn claim(&self, revision: Revision) -> Claim {
        Claim {
            subject: self.index.clone(),
            kind: ClaimKind::Report,
            revision,
            build: None,
            body: moment::timed(self, "at", self.at),
        }
    }
}

/// One report claim as read, not yet counted: the index it is attached
/// to, its envelope, and what it reports.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReportClaim {
    pub index: Digest,
    #[serde(with = "timber_seams::envelope::text")]
    pub envelope: Envelope,
    pub report: Reported,
}

/// The report claims of `installation` of `component` attached to the
/// indexes its channel's chain moved to, in chain order, none yet
/// counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reports {
    pub installation: InstallationName,
    pub component: ComponentName,
    pub attached: Vec<ReportClaim>,
}

/// The reports the drive store holds of `installation` of `component`, read by
/// body, none yet counted, in the order recorded, and how the drive store read
/// them: none where it holds none, read from its source; its own answer
/// where it cannot read them
/// (timbers-records-are-events-of-its-store-for-each-drive,
/// status-reads-what-an-environment-runs-from-its-reports). A report
/// whose envelope holds no report of that installation and component is
/// passed over.
pub fn kept_reports(
    chains: &dyn Chains,
    installation: &InstallationName,
    component: &ComponentName,
) -> SeamResult<(Reports, Read)> {
    let held = match chains.reports(installation, component) {
        Ok(held) => held,
        Err(SeamError::Absent(_)) => HeldReports {
            reports: Vec::new(),
            read: Read::Source,
        },
        Err(not) => return Err(not),
    };
    let attached = held
        .reports
        .into_iter()
        .filter_map(|HeldReport { index, envelope }| {
            let report = Claim::from_envelope(&envelope)
                .as_ref()
                .and_then(Reported::of)
                .filter(|r| r.installation == *installation && r.component == *component)?;
            Some(ReportClaim {
                index,
                envelope,
                report,
            })
        })
        .collect();
    Ok((
        Reports {
            installation: installation.clone(),
            component: component.clone(),
            attached,
        },
        held.read,
    ))
}

/// The reports the policy's move and apply count: the drive store's, read from its
/// source alone, and unreadable naming the drive store with its words where it
/// answers them as last read
/// (nothing-acts-on-a-chain-read-as-last-read).
pub fn acted_reports(
    chains: &dyn Chains,
    installation: &InstallationName,
    component: &ComponentName,
) -> SeamResult<Reports> {
    match kept_reports(chains, installation, component)? {
        (reports, Read::Source) => Ok(reports),
        (_, Read::Kept { at, said }) => Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            format!(
                "the reports of installation {installation} of {component}, which the drive store \
                 answers as last read at {}",
                utc(at)
            ),
            Some(said),
        )),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn index() -> Digest {
        Digest::of(b"index")
    }

    /// A report's body as a host signed it, naming its installation under
    /// `key`.
    fn body(key: &str) -> serde_json::Value {
        let mut body = json!({
            "component": "lib",
            "channel": "stable",
            "version": "1.3.0",
            "index": index(),
            "runs": Digest::of(b"runs"),
            "converged_at": "2026-12-10T09:00:00Z",
            "at": 1_700_000_000,
        });
        body[key] = json!("srv");
        body
    }

    fn report_of(body: serde_json::Value) -> Claim {
        Claim {
            subject: index(),
            kind: ClaimKind::Report,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body,
        }
    }

    // Requirement: A report signed under the key of before reads as made
    #[test]
    fn reported_of_a_body_of_before_names_its_installation() {
        let before = report_of(body("environment")); // boom: allow environment
        let reported = Reported::of(&before).expect("a report of before reads as made");
        assert_eq!(reported.installation, InstallationName::new("srv"));
        assert_eq!(
            Reported::of(&report_of(body("installation"))),
            Some(reported)
        );
    }

    /// A report's moment reads as text in any zone and as seconds, and is
    /// signed as text in UTC; a member added is passed over.
    #[test]
    fn claim_form_reads_a_reports_moment_and_passes_over_a_member() {
        let signed = report_of(body("installation"));
        let reported = Reported::of(&signed).expect("a report of before");
        assert_eq!(reported.at, 1_700_000_000);
        for at in ["2023-11-14T22:13:20Z", "2023-11-15T00:13:20+02:00"] {
            let mut later = body("installation");
            later["at"] = json!(at);
            later["added_later"] = json!({ "says": "more" });
            let read = Reported::of(&report_of(later)).expect("a report of the form that stays");
            assert_eq!(read, reported, "{at}");
            let written = read.claim(Revision::new("4f2a9c1"));
            assert_eq!(written.body["at"], "2023-11-14T22:13:20Z");
            assert_eq!(
                written.payload(),
                reported.claim(Revision::new("4f2a9c1")).payload()
            );
        }
    }

    #[test]
    fn claim_form_reads_no_report_whose_moment_is_no_time() {
        let mut other = body("installation");
        other["at"] = json!("yesterday");
        assert_eq!(Reported::of(&report_of(other)), None);
    }

    #[test]
    fn reported_writes_installation() {
        let reported = Reported::of(&report_of(body("installation"))).unwrap();
        let written = reported.claim(Revision::new("4f2a9c1")).body;
        assert_eq!(written["installation"], "srv", "{written}");
        assert!(written.get("environment").is_none(), "{written}"); // boom: allow environment
    }
}
