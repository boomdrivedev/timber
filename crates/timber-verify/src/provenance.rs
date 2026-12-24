//! The provenance claim a publish attaches to each artifact: what this
//! host observed of the build an output came from, and the landing's
//! verdicts naming that build, carried as the landing made them and where
//! they were found (timber-signs-only-what-its-own-party-observed,
//! every-claim-names-its-revision-and-its-build).

use serde::{Deserialize, Serialize};
use timber_seams::{
    BuildId, Check, Claim, ClaimKind, Digest, Ecosystem, EcosystemName, Envelope, Outcome,
    OutputName, Revision, Seam, SignerId, Verdict, Version,
};

/// The body of a provenance claim: the output, what its projection made
/// of it, the build's outcome, and every verdict of the landing naming
/// the output's build identity
/// (timber-signs-only-what-its-own-party-observed,
/// every-claim-names-its-revision-and-its-build).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub output: OutputName,
    pub ecosystem: Ecosystem,
    pub name: EcosystemName,
    pub version: Version,
    pub outcome: Outcome,
    pub carried: Vec<Carried>,
}

/// Another party's verdict, carried inside this host's claim: where it
/// was found, the landing's reading of it, and its envelope byte for
/// byte, never decoded and never signed again
/// (timber-signs-only-what-its-own-party-observed).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carried {
    pub found: Found,
    pub check: Check,
    pub build: BuildId,
    pub outcome: Outcome,
    pub signer: SignerId,
    pub envelope: Envelope,
}

/// Where a carried verdict was found: the seam that answered it, the
/// revision it was asked for, and where the landing says it found it, in
/// the landing's own words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub seam: Seam,
    pub revision: Revision,
    pub at: String,
}

impl Carried {
    /// `verdict` as the landing answered it for `revision`.
    pub fn from_landing(verdict: &Verdict, revision: &Revision) -> Self {
        Carried {
            found: Found {
                seam: Seam::Landing,
                revision: revision.clone(),
                at: verdict.found.clone(),
            },
            check: verdict.check.clone(),
            build: verdict.build.clone(),
            outcome: verdict.outcome,
            signer: verdict.signer.clone(),
            envelope: verdict.envelope.clone(),
        }
    }
}

impl Provenance {
    /// The claim about `subject`, the artifact's digest, made for
    /// `revision` and for `build`, the build identity the output came
    /// from (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, subject: Digest, revision: Revision, build: BuildId) -> Claim {
        Claim {
            subject,
            kind: ClaimKind::Provenance,
            revision,
            build: Some(build),
            body: serde_json::to_value(self).expect("a provenance is plain data"),
        }
    }

    /// The provenance `claim` holds, or `None` for a claim of another
    /// kind or one whose body is not a provenance's.
    pub fn of(claim: &Claim) -> Option<Provenance> {
        if claim.kind != ClaimKind::Provenance {
            return None;
        }
        serde_json::from_value(claim.body.clone()).ok()
    }
}

/// The name of the entry of SLSA's `resolvedDependencies` by which a
/// provenance names the policy its publish was judged by.
const POLICY: &str = "policy";

/// The policy file each entry `policy` of `claim`'s
/// `buildDefinition.resolvedDependencies` names, by its SHA-256 digest, in
/// the entries' order; none for an entry that gives no such digest, which
/// names a policy that nothing can be held to. A body of another form names
/// none (each-check-of-a-move-works-out-the-acceptance).
pub fn policies(claim: &Claim) -> Vec<Option<Digest>> {
    claim.body["buildDefinition"]["resolvedDependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["name"] == POLICY)
        .map(|entry| {
            let hex = entry["digest"]["sha256"].as_str()?;
            Digest::parse(&format!("sha256:{hex}")).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use timber_seams::{Signature, IN_TOTO};

    use super::*;

    /// Each entry `policy` is read by its SHA-256 digest, one with none or
    /// one that is no digest said as none, and every other entry passed
    /// over; a provenance of timber's own form names none.
    #[test]
    fn policies_reads_each_entry_that_names_a_policy() {
        let file = Digest::of(b"[acceptance]");
        let of = |body: serde_json::Value| {
            policies(&Claim {
                subject: Digest::of(b"an artifact"),
                kind: ClaimKind::Provenance,
                revision: Revision::new("4f2a9c1"),
                build: None,
                body,
            })
        };
        let named = of(serde_json::json!({
            "buildDefinition": { "resolvedDependencies": [
                { "name": "source", "digest": { "gitCommit": "4f2a9c1" } },
                { "name": "policy", "digest": { "sha256": file.hex() } },
                { "name": "policy", "digest": { "sha1": "00" } },
                { "name": "policy", "digest": { "sha256": "not hex" } },
            ] }
        }));
        assert_eq!(named, [Some(file), None, None]);
        assert_eq!(of(serde_json::json!({ "output": "site" })), []);
        assert_eq!(of(serde_json::json!(null)), []);
    }

    fn outcome(pass: bool) -> Outcome {
        if pass {
            Outcome::Pass
        } else {
            Outcome::Fail
        }
    }

    /// A signature of another party's, its key's id and its bytes any.
    fn signature() -> impl Strategy<Value = Signature> {
        (
            "[a-z]{1,8}",
            "[A-Za-z0-9:]{0,12}",
            prop::collection::vec(any::<u8>(), 0..16),
        )
            .prop_map(|(signer, keyid, sig)| Signature {
                signer: SignerId::new(signer),
                keyid,
                sig,
                material: None,
            })
    }

    /// A landing's verdict in an envelope of its own form: any payload
    /// type, any payload bytes, any signatures.
    fn verdict() -> impl Strategy<Value = Verdict> {
        (
            ("[a-z]{1,6}", "[a-z0-9]{1,8}", any::<bool>(), "[a-z]{1,8}"),
            "[ -~]{0,16}",
            prop::collection::vec(any::<u8>(), 0..32),
            prop::collection::vec(signature(), 0..3),
            "[ -~]{0,24}",
        )
            .prop_map(
                |((check, build, pass, signer), payload_type, payload, signatures, found)| {
                    Verdict {
                        check: Check::new(check),
                        build: BuildId::new(build),
                        outcome: outcome(pass),
                        signer: SignerId::new(signer),
                        envelope: Envelope {
                            payload_type,
                            payload,
                            signatures,
                        },
                        found,
                    }
                },
            )
    }

    proptest! {
        /// A provenance claim is a record a verify and a layout read, and
        /// every verdict it carries is another party's envelope, carried
        /// byte for byte and never signed again
        /// (timber-signs-only-what-its-own-party-observed,
        /// every-claim-names-its-revision-and-its-build). For every output,
        /// outcome, revision, build and list of verdicts of any form, the
        /// claim names its subject, revision and build, reads back whole
        /// from its envelope, and carries each verdict's envelope at the
        /// same digest with where the landing found it; a claim of another
        /// kind holds no provenance.
        #[test]
        fn a_provenance_reads_back_from_its_envelope_carrying_each_verdict_byte_for_byte(
            verdicts in prop::collection::vec(verdict(), 0..3),
            output in "[a-z][a-z-]{0,8}",
            pass in any::<bool>(),
            revision in "[0-9a-f]{7,40}",
            build in "[a-z0-9]{1,8}",
            subject in prop::collection::vec(any::<u8>(), 0..16),
        ) {
            let revision = Revision::new(revision);
            let provenance = Provenance {
                output: OutputName::new(output.as_str()),
                ecosystem: Ecosystem::new("eco"),
                name: EcosystemName::new(output.as_str()),
                version: Version::new("1.3.0"),
                outcome: outcome(pass),
                carried: verdicts
                    .iter()
                    .map(|v| Carried::from_landing(v, &revision))
                    .collect(),
            };
            let (subject, build) = (Digest::of(&subject), BuildId::new(build));
            let claim = provenance.claim(subject.clone(), revision.clone(), build.clone());
            prop_assert_eq!(
                (&claim.subject, claim.kind, &claim.revision, claim.build.as_ref()),
                (&subject, ClaimKind::Provenance, &revision, Some(&build))
            );

            let sealed = Envelope::signed(
                IN_TOTO,
                claim.payload(),
                Signature {
                    signer: SignerId::new("host"),
                    keyid: String::new(),
                    sig: vec![1, 2, 3],
                    material: None,
                },
            );
            let back = Claim::from_envelope(&sealed).expect("a claim of timber's form");
            prop_assert_eq!(&back, &claim);
            let read = Provenance::of(&back).expect("a provenance");
            prop_assert_eq!(&read, &provenance);
            for (carried, verdict) in read.carried.iter().zip(&verdicts) {
                prop_assert_eq!(&carried.envelope, &verdict.envelope);
                prop_assert_eq!(carried.envelope.digest(), verdict.envelope.digest());
                prop_assert_eq!(
                    &carried.found,
                    &Found {
                        seam: Seam::Landing,
                        revision: revision.clone(),
                        at: verdict.found.clone(),
                    }
                );
            }
            let other = Claim {
                kind: ClaimKind::Acceptance,
                ..back
            };
            prop_assert_eq!(Provenance::of(&other), None);
        }
    }
}
