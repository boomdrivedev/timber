//! A claim about one digest by one signer, and the envelope that carries
//! it signed (an-attestation-is-kept-only-beside-its-digest,
//! every-claim-names-its-revision-and-its-build): an in-toto statement
//! in DSSE's shape, the form of every attestation.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{canonical, BuildId, Digest, Revision};

/// The payload type of an envelope holding an in-toto statement.
pub const IN_TOTO: &str = "application/vnd.in-toto+json";

/// The type every in-toto statement names itself by.
pub const STATEMENT: &str = "https://in-toto.io/Statement/v1";

/// What the predicate type of every claim timber's form writes begins
/// with; the kind and `/v1` follow.
pub const PREDICATES: &str = "https://agentplot.github.io/timber/claim/";

text! {
    /// A signer, by the identity it signs as, and by which a policy
    /// names it.
    SignerId
}

text! {
    /// A member of an account, by the member id the root's certificate
    /// authority names in a member's certificate
    /// (a-yes-that-moves-a-channel-is-the-members-signed-ask).
    MemberId
}

text! {
    /// A check, by the name the landing gives it
    /// (a-claim-counts-only-through-a-signer-the-policy-names).
    Check
}

/// What a claim says of its digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimKind {
    /// A build produced it from a revision.
    Provenance,
    /// Checks passed on a build.
    Verdict,
    /// A test ran.
    Test,
    /// A reviewer approved.
    Review,
    /// A verifier rebuilt it and the digests matched or did not.
    Rebuild,
    /// A version carried every claim each version requires, as the gate
    /// signed it before timber signed none: read as made, and signed by
    /// no act (timber-signs-under-the-public-catalogue-of-claim-kinds,
    /// verify-answers-a-claim-signed-under-timbers-old-type).
    Acceptance,
    /// A channel moved to it
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    Promotion,
    /// Another party's claim, carried as made, and where it was found
    /// (timber-signs-only-what-its-own-party-observed).
    Carried,
    /// The publisher's policy for layouts, about a version's index: the
    /// claims a layout must require, as the publishing repository
    /// declared them at the revision the claim names
    /// (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
    LayoutPolicy,
    /// An environment runs a version's index, as the host that ran the
    /// apply observed it after the target converged.
    Report,
    /// The publisher's link to a version's landing, about its index: the
    /// landed revision and the digest of each verdict the landing
    /// recorded for it (every-publish-signs-a-link-to-its-landing), in
    /// timber's own form until the catalogued kinds move
    /// (every-claim-takes-the-catalogued-kind-that-carries-it).
    Link,
}

impl ClaimKind {
    const ALL: [ClaimKind; 11] = [
        ClaimKind::Provenance,
        ClaimKind::Verdict,
        ClaimKind::Test,
        ClaimKind::Review,
        ClaimKind::Rebuild,
        ClaimKind::Acceptance,
        ClaimKind::Promotion,
        ClaimKind::Carried,
        ClaimKind::LayoutPolicy,
        ClaimKind::Report,
        ClaimKind::Link,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ClaimKind::Provenance => "provenance",
            ClaimKind::Verdict => "verdict",
            ClaimKind::Test => "test",
            ClaimKind::Review => "review",
            ClaimKind::Rebuild => "rebuild",
            ClaimKind::Acceptance => "acceptance",
            ClaimKind::Promotion => "promotion",
            ClaimKind::Carried => "carried",
            ClaimKind::LayoutPolicy => "layout_policy",
            ClaimKind::Report => "report",
            ClaimKind::Link => "link",
        }
    }

    /// The in-toto predicate type a claim of this kind is written under.
    pub fn predicate_type(self) -> String {
        format!("{PREDICATES}{}/v1", self.name())
    }

    fn of_predicate_type(text: &str) -> Option<ClaimKind> {
        let name = text.strip_prefix(PREDICATES)?.strip_suffix("/v1")?;
        ClaimKind::ALL.into_iter().find(|k| k.name() == name)
    }
}

impl fmt::Display for ClaimKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A statement about exactly one digest, of one kind, made for one
/// revision and for the build identity where it has one
/// (every-claim-names-its-revision-and-its-build). `body` is what the
/// claim's kind says, fixed by the units that make each kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub subject: Digest,
    pub kind: ClaimKind,
    pub revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<BuildId>,
    pub body: Value,
}

#[derive(Serialize, Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
    predicate: Predicate,
}

#[derive(Serialize, Deserialize)]
struct Subject {
    digest: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct Predicate {
    revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build: Option<BuildId>,
    body: Value,
}

impl Claim {
    /// The bytes a signer signs: the claim as an in-toto statement whose
    /// subject is the digest, whose predicate type is the kind, and whose
    /// predicate is the revision, the build and the body, so every signer
    /// signs the same bytes for the same claim.
    pub fn payload(&self) -> Vec<u8> {
        canonical(&Statement {
            statement: STATEMENT.into(),
            subject: vec![Subject {
                digest: BTreeMap::from([(
                    self.subject.algorithm().to_string(),
                    self.subject.hex().to_string(),
                )]),
            }],
            predicate_type: self.kind.predicate_type(),
            predicate: Predicate {
                revision: self.revision.clone(),
                build: self.build.clone(),
                body: self.body.clone(),
            },
        })
    }

    /// The claim an envelope holds, or `None` for an envelope in any other
    /// form, such as another party's, which is carried as made
    /// (timber-signs-only-what-its-own-party-observed) and never read as a
    /// claim of timber's form, and for one holding any number of
    /// signatures but one.
    pub fn from_envelope(envelope: &Envelope) -> Option<Claim> {
        if envelope.payload_type != IN_TOTO || envelope.sole().is_none() {
            return None;
        }
        let statement: Statement = serde_json::from_slice(&envelope.payload).ok()?;
        if statement.statement != STATEMENT {
            return None;
        }
        let [subject] = <[Subject; 1]>::try_from(statement.subject).ok()?;
        let [(algorithm, hex)] =
            <[(String, String); 1]>::try_from(subject.digest.into_iter().collect::<Vec<_>>())
                .ok()?;
        Some(Claim {
            subject: Digest::parse(&format!("{algorithm}:{hex}")).ok()?,
            kind: ClaimKind::of_predicate_type(&statement.predicate_type)?,
            revision: statement.predicate.revision,
            build: statement.predicate.build,
            body: statement.predicate.body,
        })
    }
}

/// A publish's link to its landing: the version's index it is about, the
/// landed revision it is made for, and the digest of each signed verdict
/// the landing recorded for that revision, every one in the order the
/// landing answers them, none where it recorded none
/// (every-publish-signs-a-link-to-its-landing). It names no build: it is
/// the hop from a version to its landing, and each provenance names its
/// build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub index: Digest,
    pub revision: Revision,
    pub verdicts: Vec<Digest>,
}

/// A link's body: `{ "landing": { "verdicts": [...] } }`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkBody {
    landing: LinkLanding,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkLanding {
    verdicts: Vec<Digest>,
}

impl Link {
    /// The claim about the index, of the kind `link`, made for the
    /// landed revision with no build identity, whose body names each
    /// verdict's digest in order
    /// (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self) -> Claim {
        Claim {
            subject: self.index.clone(),
            kind: ClaimKind::Link,
            revision: self.revision.clone(),
            build: None,
            body: serde_json::to_value(LinkBody {
                landing: LinkLanding {
                    verdicts: self.verdicts.clone(),
                },
            })
            .expect("a link is plain data"),
        }
    }

    /// The link `claim` holds, or `None` for a claim of another kind,
    /// one whose body is not a link's, or one naming a build.
    pub fn of(claim: &Claim) -> Option<Link> {
        if claim.kind != ClaimKind::Link || claim.build.is_some() {
            return None;
        }
        let body: LinkBody = serde_json::from_value(claim.body.clone()).ok()?;
        Some(Link {
            index: claim.subject.clone(),
            revision: claim.revision.clone(),
            verdicts: body.landing.verdicts,
        })
    }
}

/// A payload signed, in DSSE's shape: the payload's type, the payload,
/// and the signatures over them
/// (an-attestation-is-kept-only-beside-its-digest,
/// timber-signs-only-what-its-own-party-observed). A claim of timber's
/// form holds exactly one signature, its one signer's; an envelope
/// carried from another party holds every signature it was made with, in
/// the order made, each with its key id as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub payload_type: String,
    pub payload: Vec<u8>,
    pub signatures: Vec<Signature>,
}

/// One signer's signature, as its signer profile makes and reads it: the
/// identity it was found under, the key id as its maker wrote it, empty
/// when the maker named none, the signature's bytes, and the material its
/// profile verifies it by where the policy's listing alone does not hold
/// it (10, 142).
///
/// A workflow identity's signature carries its certificate and the log's
/// entry in `material`, as Sigstore's bundle writes its verification
/// material. The core reads none of it: only the profile that made it
/// does. A signature that carries none writes no `material`, so a host
/// key's or a key service's envelope keeps the bytes and the digest it
/// had before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature {
    pub signer: SignerId,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub keyid: String,
    pub sig: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Value>,
}

impl Envelope {
    /// `payload` of `payload_type` under `signature` alone: the form of
    /// every claim timber signs.
    pub fn signed(
        payload_type: impl Into<String>,
        payload: Vec<u8>,
        signature: Signature,
    ) -> Envelope {
        Envelope {
            payload_type: payload_type.into(),
            payload,
            signatures: vec![signature],
        }
    }

    /// The one signature of an envelope that holds exactly one.
    pub fn sole(&self) -> Option<&Signature> {
        match self.signatures.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The envelope's own digest, by which a promotion names the one it
    /// follows
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head):
    /// the digest of its canonical JSON.
    pub fn digest(&self) -> Digest {
        Digest::of(&canonical(self))
    }
}

/// A signer as a policy names it: its identity, what verifies it (a text
/// its signer profile reads, a public key or a key's name), the kinds of
/// claim, and for a verdict the checks, it may claim
/// (a-claim-counts-only-through-a-signer-the-policy-names), and, for a
/// member, the root the member is certified under (143).
///
/// A listing with no root writes no `root`, so a key's or a workflow
/// identity's listing keeps the bytes it had before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedSigner {
    pub id: SignerId,
    pub verified_by: String,
    pub kinds: Vec<ClaimKind>,
    pub checks: Vec<Check>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<Root>,
}

/// A trusted root a policy names, by the name the policy gives it and its
/// bytes as the repository holds them, Sigstore's trusted root JSON
/// naming a certificate authority and a log
/// (another-systems-root-counts-only-where-the-policy-names-it). The
/// core reads none of it: the signer profile that verifies under it does,
/// so no profile reads a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Root {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::round_trip;

    fn claim(build: Option<&str>) -> Claim {
        Claim {
            subject: Digest::of(b"index"),
            kind: ClaimKind::Provenance,
            revision: Revision::new("4f2a9c1"),
            build: build.map(BuildId::new),
            body: json!({"outputs": ["site"]}),
        }
    }

    fn signature(signer: &str, keyid: &str, sig: &[u8]) -> Signature {
        Signature {
            signer: SignerId::new(signer),
            keyid: keyid.into(),
            sig: sig.to_vec(),
            material: None,
        }
    }

    fn sealed(claim: &Claim, signer: &str) -> Envelope {
        Envelope::signed(IN_TOTO, claim.payload(), signature(signer, "", &[1, 2, 3]))
    }

    #[test]
    fn a_claim_reads_back_from_its_envelope() {
        let c = claim(Some("b7e1"));
        assert_eq!(Claim::from_envelope(&sealed(&c, "host")), Some(c));
    }

    #[test]
    fn a_claim_with_no_build_identity_reads_back_with_none() {
        let c = claim(None);
        let back = Claim::from_envelope(&sealed(&c, "host")).unwrap();
        assert_eq!(back.build, None);
        assert_eq!(back, c);
        let statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        assert!(statement["predicate"].get("build").is_none(), "{statement}");
        assert_eq!(
            serde_json::from_str::<Claim>(&serde_json::to_string(&c).unwrap())
                .unwrap()
                .build,
            None
        );
    }

    #[test]
    fn the_payload_is_an_in_toto_statement_about_the_digest() {
        let c = claim(Some("b7e1"));
        let statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        assert_eq!(statement["_type"], STATEMENT);
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": c.subject.hex()}}])
        );
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/provenance/v1"
        );
        assert_eq!(statement["predicate"]["revision"], "4f2a9c1");
        assert_eq!(statement["predicate"]["build"], "b7e1");
        assert_eq!(c.payload(), claim(Some("b7e1")).payload());
    }

    #[test]
    fn every_kind_reads_back_from_its_predicate_type() {
        assert!(ClaimKind::ALL.contains(&ClaimKind::Link));
        for kind in ClaimKind::ALL {
            let c = Claim {
                kind,
                ..claim(None)
            };
            assert_eq!(
                Claim::from_envelope(&sealed(&c, "host")).unwrap().kind,
                kind
            );
        }
    }

    #[test]
    fn a_layout_policy_about_an_index_reads_back_with_its_revision_and_body() {
        let required = json!({"claims": [{
            "kind": "promotion",
            "check": null,
            "signers": [{
                "id": "main",
                "verified_by": "main's key",
                "kinds": ["promotion"],
                "checks": [],
            }],
        }]});
        let c = Claim {
            subject: Digest::of(b"index"),
            kind: ClaimKind::LayoutPolicy,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: required.clone(),
        };
        let statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/layout_policy/v1"
        );
        let back = Claim::from_envelope(&sealed(&c, "host")).unwrap();
        assert_eq!(back.kind, ClaimKind::LayoutPolicy);
        assert_eq!(back.subject, Digest::of(b"index"));
        assert_eq!(back.revision, Revision::new("4f2a9c1"));
        assert_eq!(back.build, None);
        assert_eq!(back.body, required);
        assert_eq!(
            serde_json::to_value(ClaimKind::LayoutPolicy).unwrap(),
            "layout_policy"
        );
    }

    #[test]
    fn a_report_about_an_index_is_written_under_timbers_own_report_type() {
        let c = Claim {
            subject: Digest::of(b"index"),
            kind: ClaimKind::Report,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({"environment": "first", "component": "web"}),
        };
        let statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/report/v1"
        );
        assert_eq!(Claim::from_envelope(&sealed(&c, "deployer")), Some(c));
        assert_eq!(serde_json::to_value(ClaimKind::Report).unwrap(), "report");
        assert_eq!(
            serde_json::from_value::<ClaimKind>(json!("report")).unwrap(),
            ClaimKind::Report
        );
        round_trip(ClaimKind::Report);
    }

    #[test]
    fn a_link_reads_back_naming_its_revision_and_each_verdict_in_order() {
        let verdicts = vec![Digest::of(b"test passed"), Digest::of(b"lint failed")];
        let link = Link {
            index: Digest::of(b"index"),
            revision: Revision::new("4f2a9c1"),
            verdicts: verdicts.clone(),
        };
        let c = link.claim();
        let statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/link/v1"
        );
        assert!(statement["predicate"].get("build").is_none(), "{statement}");
        assert_eq!(
            statement["predicate"]["body"],
            json!({"landing": {"verdicts": [verdicts[0].as_str(), verdicts[1].as_str()]}})
        );
        let back = Claim::from_envelope(&sealed(&c, "main")).unwrap();
        assert_eq!(back.kind, ClaimKind::Link);
        assert_eq!(back.subject, Digest::of(b"index"));
        assert_eq!(back.revision, Revision::new("4f2a9c1"));
        assert_eq!(back.build, None);
        assert_eq!(Link::of(&back), Some(link.clone()));
        assert_eq!(Link::of(&back).unwrap().verdicts, verdicts);
        assert_eq!(serde_json::to_value(ClaimKind::Link).unwrap(), "link");

        let reordered = Link {
            verdicts: vec![verdicts[1].clone(), verdicts[0].clone()],
            ..link.clone()
        };
        assert_ne!(reordered.claim().payload(), c.payload());

        assert_eq!(
            Link::of(&Claim {
                kind: ClaimKind::LayoutPolicy,
                ..c.clone()
            }),
            None
        );
        assert_eq!(
            Link::of(&Claim {
                body: json!({"outputs": ["site"]}),
                ..c.clone()
            }),
            None
        );
        assert_eq!(
            Link::of(&Claim {
                build: Some(BuildId::new("b7e1")),
                ..c
            }),
            None
        );
    }

    #[test]
    fn a_link_of_a_landing_with_no_verdict_names_none() {
        let link = Link {
            index: Digest::of(b"index"),
            revision: Revision::new("4f2a9c1"),
            verdicts: vec![],
        };
        let c = link.claim();
        assert_eq!(c.body, json!({"landing": {"verdicts": []}}));
        let back = Link::of(&Claim::from_envelope(&sealed(&c, "main")).unwrap()).unwrap();
        assert_eq!(back.revision, Revision::new("4f2a9c1"));
        assert_eq!(back.verdicts, Vec::<Digest>::new());
        assert_eq!(back, link);
    }

    #[test]
    fn the_same_envelope_gives_the_same_digest() {
        let e = sealed(&claim(None), "main");
        let held_elsewhere: Envelope = serde_json::from_slice(&canonical(&e)).unwrap();
        assert_eq!(e.digest(), held_elsewhere.digest());
        assert_eq!(e.digest(), e.clone().digest());
        assert_ne!(e.digest(), sealed(&claim(Some("b7e1")), "main").digest());
        assert_ne!(e.digest(), sealed(&claim(None), "other").digest());
    }

    #[test]
    fn a_claim_holding_another_partys_envelope_reads_it_back_byte_for_byte() {
        let theirs = Envelope::signed(
            "application/vnd.their-own+json",
            vec![0xff, 0x00, b'{', 0x80, b'"'],
            signature("landing", "", &[9, 8, 7, 0]),
        );
        let carrier = Claim {
            kind: ClaimKind::Carried,
            body: json!({"found": "the landing's record", "envelope": theirs}),
            ..claim(Some("b7e1"))
        };
        let back = Claim::from_envelope(&sealed(&carrier, "host")).unwrap();
        let found: Envelope = serde_json::from_value(back.body["envelope"].clone()).unwrap();
        assert_eq!(found, theirs);
        assert_eq!(found.payload, theirs.payload);
        assert_eq!(found.signatures, theirs.signatures);
        assert_eq!(found.digest(), theirs.digest());
    }

    #[test]
    fn an_envelope_in_another_form_answers_no_claim() {
        let c = claim(None);
        let other_type = Envelope {
            payload_type: "application/vnd.their-own+json".into(),
            ..sealed(&c, "landing")
        };
        assert_eq!(Claim::from_envelope(&other_type), None);

        let mut statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        statement["predicateType"] = json!("https://example.org/their-run/v1");
        let other_predicate = Envelope {
            payload: serde_json::to_vec(&statement).unwrap(),
            ..sealed(&c, "landing")
        };
        assert_eq!(Claim::from_envelope(&other_predicate), None);

        statement["predicateType"] = json!(ClaimKind::Verdict.predicate_type());
        statement["subject"] = json!([{"digest": {"sha256": c.subject.hex()}}, {"digest": {"sha256": c.subject.hex()}}]);
        let two_subjects = Envelope {
            payload: serde_json::to_vec(&statement).unwrap(),
            ..sealed(&c, "landing")
        };
        assert_eq!(Claim::from_envelope(&two_subjects), None);

        let not_json = Envelope {
            payload: b"not a statement".to_vec(),
            ..sealed(&c, "landing")
        };
        assert_eq!(Claim::from_envelope(&not_json), None);
    }

    #[test]
    fn every_type_round_trips_through_json() {
        round_trip(SignerId::new("main"));
        round_trip(Check::new("test"));
        for kind in ClaimKind::ALL {
            round_trip(kind);
        }
        assert!(ClaimKind::ALL.contains(&ClaimKind::Link));
        round_trip(Link {
            index: Digest::of(b"index"),
            revision: Revision::new("4f2a9c1"),
            verdicts: vec![Digest::of(b"verdict")],
        });
        round_trip(claim(None));
        round_trip(claim(Some("b7e1")));
        round_trip(sealed(&claim(None), "host"));
        round_trip(signature("host", "", &[0, 255]));
        round_trip(signature("host", "SHA256:4kq0", &[0, 255]));
        round_trip(NamedSigner {
            id: SignerId::new("landing"),
            verified_by: "a key's name".into(),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![Check::new("test"), Check::new("lint")],
            root: None,
        });
    }

    fn member_listing() -> NamedSigner {
        NamedSigner {
            id: SignerId::new("chuck"),
            verified_by: "mbr_7Q2@acme".into(),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root: Some(Root {
                name: "acme".into(),
                bytes: b"{\"mediaType\": \"application/vnd.dev.sigstore.trustedroot+json;version=0.1\"}\n"
                    .to_vec(),
            }),
        }
    }

    #[test]
    fn a_members_listing_reads_back_carrying_its_root_byte_for_byte() {
        let listing = member_listing();
        let json = serde_json::to_string(&listing).unwrap();
        let back: NamedSigner = serde_json::from_str(&json).unwrap();
        assert_eq!(back, listing);
        assert_eq!(
            back.root
                .as_ref()
                .map(|r| (r.name.as_str(), r.bytes.as_slice())),
            listing
                .root
                .as_ref()
                .map(|r| (r.name.as_str(), r.bytes.as_slice()))
        );
    }

    #[test]
    fn a_keys_listing_writes_no_root_and_keeps_its_bytes() {
        let key = NamedSigner {
            id: SignerId::new("desk"),
            verified_by: "ssh-ed25519 AAAAC3Nza desk".into(),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root: None,
        };
        let written = serde_json::to_value(&key).unwrap();
        assert!(written.get("root").is_none(), "{written}");
        assert_eq!(
            written,
            json!({
                "id": "desk",
                "verified_by": "ssh-ed25519 AAAAC3Nza desk",
                "kinds": ["promotion"],
                "checks": [],
            })
        );
        let before: NamedSigner = serde_json::from_value(written).unwrap();
        assert_eq!(before, key);
    }

    #[test]
    fn an_envelope_of_two_signatures_round_trips_in_order_with_its_key_ids() {
        let theirs = Envelope {
            payload_type: IN_TOTO.into(),
            payload: b"{\"_type\":\"theirs\"}".to_vec(),
            signatures: vec![
                signature("forge", "SHA256:f0rge", &[9, 8]),
                signature("box", "SHA256:b0x", &[7, 6, 0]),
            ],
        };
        let json = serde_json::to_value(&theirs).unwrap();
        assert_eq!(json["signatures"][0]["keyid"], "SHA256:f0rge", "{json}");
        assert_eq!(json["signatures"][1]["keyid"], "SHA256:b0x", "{json}");
        let back: Envelope = serde_json::from_value(json).unwrap();
        assert_eq!(back, theirs);
        assert_eq!(
            back.signatures
                .iter()
                .map(|s| (s.signer.as_str(), s.keyid.as_str()))
                .collect::<Vec<_>>(),
            [("forge", "SHA256:f0rge"), ("box", "SHA256:b0x")]
        );
        assert_eq!(back.sole(), None);
        round_trip(theirs);
    }

    #[test]
    fn a_key_id_left_empty_is_not_written() {
        let json = serde_json::to_value(sealed(&claim(None), "host")).unwrap();
        let [written] =
            <[Value; 1]>::try_from(json["signatures"].as_array().unwrap().clone()).unwrap();
        assert!(written.get("keyid").is_none(), "{written}");
        let back: Signature = serde_json::from_value(written).unwrap();
        assert_eq!(back.keyid, "");
    }

    #[test]
    fn a_workflow_identitys_signature_reads_back_with_its_material() {
        let material = json!({
            "certificate": {"rawBytes": "MIIC…"},
            "tlogEntries": [{"logIndex": "25", "inclusionProof": {"checkpoint": {"envelope": "log\n25\n"}}}],
        });
        let signed = Envelope::signed(
            IN_TOTO,
            claim(None).payload(),
            Signature {
                material: Some(material.clone()),
                ..signature("main", "", &[1, 2, 3])
            },
        );
        let back: Envelope = serde_json::from_slice(&canonical(&signed)).unwrap();
        assert_eq!(back, signed);
        assert_eq!(back.sole().unwrap().material, Some(material));
        assert_eq!(back.digest(), signed.digest());
        round_trip(signed);
    }

    #[test]
    fn a_signature_with_no_material_is_written_as_before() {
        let e = Envelope::signed("t", b"p".to_vec(), signature("host", "", &[1, 2]));
        assert_eq!(
            String::from_utf8(canonical(&e)).unwrap(),
            r#"{"payload_type":"t","payload":[112],"signatures":[{"signer":"host","sig":[1,2]}]}"#
        );
        let written = serde_json::to_value(e.sole().unwrap()).unwrap();
        assert!(written.get("material").is_none(), "{written}");
        let back: Signature = serde_json::from_value(written).unwrap();
        assert_eq!(back.material, None);
    }

    #[test]
    fn timbers_form_with_two_signatures_or_none_is_no_claim() {
        let c = claim(Some("b7e1"));
        let one = sealed(&c, "host");
        assert_eq!(one.sole(), Some(&signature("host", "", &[1, 2, 3])));
        assert_eq!(Claim::from_envelope(&one), Some(c.clone()));

        let two = Envelope {
            signatures: vec![
                signature("host", "", &[1, 2, 3]),
                signature("main", "", &[4]),
            ],
            ..one.clone()
        };
        assert_eq!(two.sole(), None);
        assert_eq!(Claim::from_envelope(&two), None);

        let none = Envelope {
            signatures: vec![],
            ..one
        };
        assert_eq!(none.sole(), None);
        assert_eq!(Claim::from_envelope(&none), None);
    }
}
