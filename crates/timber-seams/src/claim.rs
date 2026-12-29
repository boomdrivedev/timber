//! A claim about one digest by one signer, and the envelope that carries
//! it signed (an-attestation-is-kept-only-beside-its-digest,
//! every-claim-names-its-revision-and-its-build): an in-toto statement
//! in DSSE's shape, the form of every attestation.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::catalogue::{self, Layout};
use crate::domain::KeyLine;
use crate::naming::{self, NamedRepository};
use crate::{
    canonical, BuildId, Checksum, ComponentName, Digest, Ecosystem, EcosystemName,
    InstallationName, Revision, SeamError, SeamResult, Source, Upstream, Version, Why,
    REPOSITORY_COMPONENT,
};

/// The payload type of an envelope holding an in-toto statement.
pub const IN_TOTO: &str = "application/vnd.in-toto+json";

/// The type every in-toto statement names itself by.
pub const STATEMENT: &str = "https://in-toto.io/Statement/v1";

/// What the predicate type of every claim that timber writes begins with;
/// the kind and `/v1` follow. It is the form of before: a claim reads
/// under the type that stays too ([`catalogue`]).
pub const PREDICATES: &str = "https://agentplot.github.io/timber/claim/";

text! {
    /// A signer, by the identity it signs as, and by which a policy
    /// names it.
    SignerId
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
    /// An installation runs a version's index, as the host that ran the
    /// apply observed it after the target converged.
    Report,
    /// The publisher's link to a version's landing, about its index: the
    /// landed revision and the digest of each verdict the landing
    /// recorded for it (every-publish-signs-a-link-to-its-landing), in
    /// timber's own form until the catalogued kinds move
    /// (every-claim-takes-the-catalogued-kind-that-carries-it).
    Link,
    /// A member's signature over a landed revision's policy, about the
    /// policy file's digest: a change of who signs a person's move counts
    /// once an approver of the counted policy signs it, in timber's own
    /// form since the public catalogue holds no kind for it
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it,
    /// timber-signs-under-the-public-catalogue-of-claim-kinds).
    PolicyChange,
    /// The host fetched a public package from an upstream and kept it,
    /// about the kept artifact's digest: where and when it came from, in
    /// timber's own form since the public catalogue holds no kind for it
    /// (timber-reads-public-packages-through-a-pull-through-cache,
    /// timber-signs-under-the-public-catalogue-of-claim-kinds).
    Fetch,
    /// The timber workflow's record that a policy landed, about the policy
    /// file's digest, which the workflow alone signs and no member: in
    /// timber's own form since the public catalogue holds no kind for it
    /// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it,
    /// timber-signs-under-the-public-catalogue-of-claim-kinds).
    PolicyLanding,
    /// A check that a channel requires of a version, which a signed result
    /// at the version's revision meets: a kind a policy requires, that no
    /// claim is of, no predicate type reads as and timber signs none of
    /// (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    Check,
}

impl ClaimKind {
    /// Every kind a claim is of, so every one a predicate type reads as:
    /// each but [`ClaimKind::Check`], which is required and never claimed.
    pub const CLAIMED: [ClaimKind; 14] = [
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
        ClaimKind::PolicyChange,
        ClaimKind::Fetch,
        ClaimKind::PolicyLanding,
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
            ClaimKind::PolicyChange => "policy_change",
            ClaimKind::Fetch => "fetch",
            ClaimKind::PolicyLanding => "policy_landing",
            ClaimKind::Check => "check",
        }
    }

    /// The in-toto predicate type a claim of this kind is written under.
    /// It is read under the type that stays too ([`catalogue`]).
    pub fn predicate_type(self) -> String {
        format!("{PREDICATES}{}/v1", self.name())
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

/// A statement without its predicate, whose type says how to read it.
#[derive(Deserialize)]
struct Typed {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
}

/// A statement's predicate alone, read as `P`.
#[derive(Deserialize)]
struct Holding<P> {
    predicate: P,
}

#[derive(Serialize, Deserialize)]
struct Subject {
    digest: BTreeMap<String, String>,
}

/// A claim's predicate: its revision, written as none where the claim
/// names none, as a fetch's does, so every claim that names one keeps
/// its bytes; its build where it has one; and its body.
#[derive(Serialize, Deserialize)]
struct Predicate {
    #[serde(default = "no_revision", skip_serializing_if = "names_none")]
    revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build: Option<BuildId>,
    body: Value,
}

/// The revision of a claim that names none.
fn no_revision() -> Revision {
    Revision::new("")
}

fn names_none(revision: &Revision) -> bool {
    revision.as_str().is_empty()
}

impl Claim {
    /// Whether timber signs the claim, asked by each signer profile before
    /// it signs: refused in `source`'s name for one of the kind `check`,
    /// which a policy requires and no claim is of
    /// (timber-signs-under-the-public-catalogue-of-claim-kinds).
    pub fn signable(&self, source: &Source) -> SeamResult<()> {
        if self.kind != ClaimKind::Check {
            return Ok(());
        }
        Err(SeamError::refused(
            source,
            Why::Said,
            Some(
                "no claim is of the kind check: a channel requires a check, and a signed result at the version's revision meets it"
                    .into(),
            ),
        ))
    }

    /// The predicate type that the claim is signed under: the second version
    /// of its type at `timber.dev` for a kind of timber's own whose body
    /// names its repository, or says that it has none, and else the type of
    /// before.
    pub fn predicate_type(&self) -> String {
        if naming::is_own(self.kind) && self.body.get(naming::REPOSITORY).is_some() {
            return catalogue::named_type(self.kind);
        }
        self.kind.predicate_type()
    }

    /// The bytes a signer signs: the claim as an in-toto statement whose
    /// subject is the digest, whose predicate type is
    /// [`Claim::predicate_type`], and whose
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
            predicate_type: self.predicate_type(),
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
    /// signatures but one. A claim reads under the type that stays and
    /// under timber's type of before alike
    /// (verify-answers-a-claim-signed-under-timbers-old-type). One under the
    /// second version of a type of timber's own is none where it names no
    /// repository and doesn't say that it has none. One of a
    /// catalogued kind holds the catalogue's whole predicate as its body,
    /// and names the revision and the build that the predicate does.
    pub fn from_envelope(envelope: &Envelope) -> Option<Claim> {
        if envelope.payload_type != IN_TOTO || envelope.sole().is_none() {
            return None;
        }
        let statement: Typed = serde_json::from_slice(&envelope.payload).ok()?;
        if statement.statement != STATEMENT {
            return None;
        }
        let [subject] = <[Subject; 1]>::try_from(statement.subject).ok()?;
        let [(algorithm, hex)] =
            <[(String, String); 1]>::try_from(subject.digest.into_iter().collect::<Vec<_>>())
                .ok()?;
        let (kind, layout) = catalogue::kind_of(&statement.predicate_type)?;
        let Predicate {
            revision,
            build,
            body,
        } = match layout {
            Layout::Own { named } => {
                let mut predicate = serde_json::from_slice::<Holding<Predicate>>(&envelope.payload)
                    .ok()?
                    .predicate;
                if named {
                    // The second version holds the names, or is no claim.
                    naming::of_own(&predicate.body).filter(NamedRepository::said)?;
                } else if let Some(body) = predicate.body.as_object_mut() {
                    // The first knows no such member, so it is passed over.
                    body.remove(naming::REPOSITORY);
                }
                predicate
            }
            Layout::Catalogued => {
                let body = serde_json::from_slice::<Holding<Value>>(&envelope.payload)
                    .ok()?
                    .predicate;
                let (revision, build) = catalogue::made_for(kind, &body);
                Predicate {
                    revision: revision.unwrap_or_else(no_revision),
                    build,
                    body,
                }
            }
        };
        Some(Claim {
            subject: Digest::parse(&format!("{algorithm}:{hex}")).ok()?,
            kind,
            revision,
            build,
            body,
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
struct LinkBody {
    landing: LinkLanding,
}

#[derive(Serialize, Deserialize)]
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

    /// The link `claim` holds, in timber's layout or in in-toto's, or
    /// `None` for a claim of another kind, one whose body is not a
    /// publish's link, or one naming a build.
    pub fn of(claim: &Claim) -> Option<Link> {
        if claim.kind != ClaimKind::Link || claim.build.is_some() {
            return None;
        }
        let verdicts = if claim.body.get("materials").is_some() {
            catalogue::linked(&claim.body)?
        } else {
            let body: LinkBody = serde_json::from_value(claim.body.clone()).ok()?;
            body.landing.verdicts
        };
        Some(Link {
            index: claim.subject.clone(),
            revision: claim.revision.clone(),
            verdicts,
        })
    }
}

/// A fetch's body: the public package fetched, by its ecosystem, name
/// and version; the upstream as the host binds it; the address its bytes
/// were read from; the checksum the upstream gave for them; and the
/// moment of the fetch, the asker's clock in seconds since the Unix epoch
/// (timber-reads-public-packages-through-a-pull-through-cache). Its claim
/// is about the kept artifact's digest and names no revision and no build
/// identity: nothing was built, and no landing made it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchBody {
    pub ecosystem: Ecosystem,
    pub name: EcosystemName,
    pub version: Version,
    pub upstream: Upstream,
    pub address: String,
    pub checksum: Checksum,
    #[serde(deserialize_with = "crate::moment::seconds")]
    pub fetched_at: u64,
}

impl FetchBody {
    /// The claim about `artifact`, the kept artifact's digest, of the kind
    /// `fetch`, naming no revision and no build identity, whose body is
    /// this one.
    pub fn claim(&self, artifact: Digest) -> Claim {
        Claim {
            subject: artifact,
            kind: ClaimKind::Fetch,
            revision: no_revision(),
            build: None,
            body: serde_json::to_value(self).expect("a fetch is plain data"),
        }
    }

    /// The body `claim` holds, or `None` for a claim of another kind, one
    /// whose body is not a fetch's, or one naming a revision or a build.
    pub fn of(claim: &Claim) -> Option<FetchBody> {
        if claim.kind != ClaimKind::Fetch || claim.build.is_some() || !names_none(&claim.revision) {
            return None;
        }
        serde_json::from_value(claim.body.clone()).ok()
    }
}

/// What a test came to, in in-toto Test Result's words: `PASSED`,
/// `WARNED` or `FAILED`, as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TestOutcome {
    Passed,
    Warned,
    Failed,
}

/// A test claim's body, in timber's own form with in-toto Test Result's
/// words for its result, until timber's claims move to the catalogued
/// kinds (timbers-claims-move-to-the-catalogued-kinds): what the test
/// came to, the suite it ran where it names one, and the installation it
/// ran on where it names one, each left out where none
/// (stable-moves-once-every-requirement-of-its-policy-holds). A test
/// passed only at `PASSED`: a suite that warned is one a person reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestResult {
    pub result: TestOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite: Option<crate::Suite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installation: Option<crate::InstallationName>,
}

impl TestResult {
    /// The claim about `subject`, of the kind `test`, made for `revision`
    /// and for `build` where it has one, whose body is this result
    /// (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, subject: Digest, revision: Revision, build: Option<BuildId>) -> Claim {
        Claim {
            subject,
            kind: ClaimKind::Test,
            revision,
            build,
            body: serde_json::to_value(self).expect("a test's result is plain data"),
        }
    }

    /// The result `claim` holds, in timber's layout or in in-toto's, or
    /// `None` for a claim of another kind or one whose body is not a
    /// test's, which reads as no test's.
    pub fn of(claim: &Claim) -> Option<TestResult> {
        if claim.kind != ClaimKind::Test {
            return None;
        }
        if catalogue::is_test_result(&claim.body) {
            return catalogue::tested(&claim.body);
        }
        serde_json::from_value(claim.body.clone()).ok()
    }

    /// Whether the test passed: at `PASSED` alone.
    pub fn passed(&self) -> bool {
        self.result == TestOutcome::Passed
    }
}

/// A root file a policy names: the name the policy gives the root, the
/// path of its file in the revision's tree, and the digest of that file's
/// bytes (another-systems-root-counts-only-where-the-policy-names-it).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RootFile {
    pub name: String,
    pub path: String,
    pub digest: Digest,
}

/// The digests a signature over a policy is about: the policy file's,
/// and each root file's with its name and path, in order by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyDigests {
    pub policy: Digest,
    pub roots: Vec<RootFile>,
}

impl fmt::Display for PolicyDigests {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the policy {}", self.policy)?;
        if self.roots.is_empty() {
            return f.write_str(" and no root");
        }
        for root in &self.roots {
            write!(
                f,
                ", the root {} at {} {}",
                root.name, root.path, root.digest
            )?;
        }
        Ok(())
    }
}

/// The body of a member's signature over a policy: each root file the
/// policy names, in order by name. Its claim is about the policy file's
/// digest at a landed revision and names no moment and no channel, so one
/// policy at one revision gives one payload, and one signature counts for
/// each channel whose counted approvers include its signer
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyChange {
    pub roots: Vec<RootFile>,
}

impl PolicyChange {
    /// The claim about `policy`, the policy file's digest at `revision`,
    /// of the kind `policy_change`, with no build identity, whose body
    /// names each root file (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, policy: Digest, revision: Revision) -> Claim {
        Claim {
            subject: policy,
            kind: ClaimKind::PolicyChange,
            revision,
            build: None,
            body: serde_json::to_value(self).expect("a policy change is plain data"),
        }
    }

    /// The body `claim` holds, or `None` for a claim of another kind, one
    /// whose body is not a policy change's, or one naming a build.
    pub fn of(claim: &Claim) -> Option<PolicyChange> {
        if claim.kind != ClaimKind::PolicyChange || claim.build.is_some() {
            return None;
        }
        serde_json::from_value(claim.body.clone()).ok()
    }
}

/// The body of the record of a policy's landing: each root file the
/// policy names, in order by name, and the digest of the envelope of the
/// record before it, left out of the repository's first record. Its claim
/// is about the policy file's digest at the landed revision, the digest of
/// no bytes where the revision holds no policy file, and the timber
/// workflow signs it
/// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyLanding {
    pub roots: Vec<RootFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predecessor: Option<Digest>,
}

impl PolicyLanding {
    /// The claim about `policy`, the policy file's digest at `revision`,
    /// of the kind `policy_landing`, with no build identity, whose body
    /// names each root file and the record before it
    /// (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, policy: Digest, revision: Revision) -> Claim {
        Claim {
            subject: policy,
            kind: ClaimKind::PolicyLanding,
            revision,
            build: None,
            body: serde_json::to_value(self).expect("a policy's landing is plain data"),
        }
    }

    /// The body `claim` holds, or `None` for a claim of another kind, a
    /// member's `policy_change` among them, one whose body is not a policy
    /// landing's, or one naming a build.
    pub fn of(claim: &Claim) -> Option<PolicyLanding> {
        if claim.kind != ClaimKind::PolicyLanding || claim.build.is_some() {
            return None;
        }
        serde_json::from_value(claim.body.clone()).ok()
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
/// (a-claim-counts-only-through-a-signer-the-policy-names), for a
/// member, the root they are listed under with the trust domain it pins
/// (a-policy-pins-its-trust-domain-by-its-first-entry), and for a signer
/// that may claim a report, the installations its reports count for
/// (a-report-signer-that-names-installations-counts-only-for-them).
///
/// A signer of every machine of a pinned trust domain carries the
/// machines it names, and the core's listing of one machine's key carries
/// that machine too
/// (a-policy-signer-names-every-machine-of-its-domain-for-reports).
///
/// A listing with no root writes no `root`, one with no installations no
/// `installations`, and one with no machines no `machines`, so each keeps
/// the bytes it had before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedSigner {
    pub id: SignerId,
    pub verified_by: String,
    pub kinds: Vec<ClaimKind>,
    pub checks: Vec<Check>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<Root>,
    /// The installations its reports count for, each as the policy writes
    /// it, `<name>` or `<component>.<name>`; none, every installation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installations: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machines: Option<Machines>,
}

/// Every machine of a pinned domain, as a policy's signer names them for
/// reports alone: the `[roots]` table's name and the digest of the domain
/// it pins (a-policy-pins-its-trust-domain-by-its-first-entry); with
/// `machine`, one machine's key, as the core lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Machines {
    pub root: String,
    pub domain: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<ListedMachine>,
}

/// One machine of the domain and one of its standing keys: the machine's
/// name, its id, the leaf of its first key event (`principal`), and the
/// key's public half as the ledger holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListedMachine {
    pub name: String,
    pub id: Digest,
    pub key: KeyLine,
}

impl NamedSigner {
    /// Whether it is every machine of the domain that its root pins, as the
    /// policy lists them, and not one machine's key as the ledger lists it
    /// (a-policy-signer-names-every-machine-of-its-domain-for-reports).
    pub fn names_every_machine(&self) -> bool {
        self.machines
            .as_ref()
            .is_some_and(|machines| machines.machine.is_none())
    }

    /// Whether the policy lets it claim a report of `installation` of
    /// `component`: its kinds hold `report`, and it names no installations
    /// or names this one, as `<component>.<name>`, or as `<name>` where the
    /// policy declares no component
    /// (a-report-signer-that-names-installations-counts-only-for-them).
    pub fn may_report(&self, component: &ComponentName, installation: &InstallationName) -> bool {
        if !self.kinds.contains(&ClaimKind::Report) {
            return false;
        }
        let Some(named) = &self.installations else {
            return true;
        };
        let whole = format!("{component}.{installation}");
        named.iter().any(|entry| {
            *entry == whole
                || (component.as_str() == REPOSITORY_COMPONENT && entry == installation.as_str())
        })
    }

    /// The id of the principal a member's listing names, the text of the
    /// listing before `@` and its root's name, so `sha256:7c2f…@acme`
    /// under `acme` is `sha256:7c2f…`; none for a signer listed under no
    /// root, a key's or a workflow identity's, and for a listing whose
    /// text is no digest's.
    pub fn principal(&self) -> Option<Digest> {
        let root = self.root.as_ref()?;
        let listed = self
            .verified_by
            .strip_suffix(root.name.as_str())?
            .strip_suffix('@')?;
        Digest::parse(listed).ok()
    }
}

/// The root a policy lists a member under: the name of its `[roots]` table
/// and the digest of the trust domain it pins, the leaf of its first entry
/// (a-policy-pins-its-trust-domain-by-its-first-entry), so the profile that
/// tells the member's signature reads no file for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Root {
    pub name: String,
    pub domain: Digest,
}

/// The member a signature was made by, as the signer seam tells one: the
/// id of the principal who holds the key, the key as the ledger holds it,
/// and whether a touch made the signature, as a passkey's or a security
/// key's is and a plain key's is not (who-signed-is-read-from-the-key,
/// a-person-signs-each-act-with-the-key-itself).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub principal: Digest,
    pub key: KeyLine,
    pub touch: bool,
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::arbitrary;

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

    fn claims() -> impl Strategy<Value = Claim> {
        (
            arbitrary::digest(),
            arbitrary::kind(),
            arbitrary::revision(),
            proptest::option::of(arbitrary::build()),
            arbitrary::json(),
        )
            .prop_map(|(subject, kind, revision, build, body)| Claim {
                subject,
                kind,
                revision,
                build,
                body,
            })
    }

    proptest! {
        /// Every claim reads back from the envelope its signer seals it
        /// in, whatever its kind, build and body, under the predicate type
        /// its kind is written as; a claim of no build writes none, so a
        /// claim made before builds keeps its bytes
        /// (every-claim-names-its-revision-and-its-build,
        /// timber-signs-under-the-public-catalogue-of-claim-kinds).
        #[test]
        fn every_claim_reads_back_from_its_envelope(
            claim in claims(),
            signature in arbitrary::signature(),
        ) {
            let envelope = Envelope::signed(IN_TOTO, claim.payload(), signature);
            prop_assert_eq!(Claim::from_envelope(&envelope), Some(claim.clone()));
            let statement: Value = serde_json::from_slice(&claim.payload()).unwrap();
            let kind = serde_json::to_value(claim.kind).unwrap();
            prop_assert_eq!(
                &statement["predicateType"],
                &json!(format!("{PREDICATES}{}/v1", kind.as_str().unwrap()))
            );
            prop_assert_eq!(statement["predicate"].get("build").is_none(), claim.build.is_none());
            crate::round_trip(claim);
        }

        /// A publish's link reads back from its claim naming its index,
        /// its revision and each verdict in order, and no claim of another
        /// kind or naming a build reads as one
        /// (every-publish-signs-a-link-to-its-landing).
        #[test]
        fn a_link_reads_back_from_its_claim_and_from_no_other(
            index in arbitrary::digest(),
            revision in arbitrary::revision(),
            verdicts in prop::collection::vec(arbitrary::digest(), 0..4),
            other in arbitrary::kind(),
            build in arbitrary::build(),
        ) {
            let link = Link { index, revision, verdicts };
            let made = link.claim();
            prop_assert_eq!(made.build.clone(), None);
            let back = Claim::from_envelope(&sealed(&made, "main")).unwrap();
            prop_assert_eq!(Link::of(&back), Some(link.clone()));
            let named = Claim { build: Some(build), ..back.clone() };
            prop_assert_eq!(Link::of(&named), None);
            if other != ClaimKind::Link {
                prop_assert_eq!(Link::of(&Claim { kind: other, ..back }), None);
            }
            crate::round_trip(link);
        }

        /// An envelope, timber's own or another party's carried as made,
        /// reads back from its canonical JSON byte for byte with the same
        /// digest, its signatures in order with their key ids and
        /// material, an empty key id and no material written as nothing;
        /// carried in a claim's body it reads back the same; and one
        /// holding any number of signatures but one is no claim of
        /// timber's form (timber-signs-only-what-its-own-party-observed,
        /// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
        #[test]
        fn an_envelope_reads_back_byte_for_byte_with_its_digest(
            envelope in arbitrary::envelope(),
            found in arbitrary::words(),
        ) {
            let bytes = canonical(&envelope);
            let back: Envelope = serde_json::from_slice(&bytes).unwrap();
            prop_assert_eq!(&back, &envelope);
            prop_assert_eq!(back.digest(), envelope.digest());
            let written: Value = serde_json::from_slice(&bytes).unwrap();
            for (signature, written) in envelope.signatures.iter().zip(written["signatures"].as_array().unwrap()) {
                prop_assert_eq!(written.get("keyid").is_none(), signature.keyid.is_empty());
                prop_assert_eq!(written.get("material").is_none(), signature.material.is_none());
            }
            if envelope.signatures.len() != 1 {
                prop_assert_eq!(envelope.sole(), None);
                prop_assert_eq!(Claim::from_envelope(&envelope), None);
            }
            let carrier = Claim {
                kind: ClaimKind::Carried,
                body: json!({"found": found, "envelope": envelope}),
                ..claim(Some("b7e1"))
            };
            let carried = Claim::from_envelope(&sealed(&carrier, "host")).unwrap();
            let found: Envelope = serde_json::from_value(carried.body["envelope"].clone()).unwrap();
            prop_assert_eq!(found.digest(), envelope.digest());
            prop_assert_eq!(found, envelope);
        }

        /// Every test's body reads back from its claim's envelope as made,
        /// naming its suite and installation only where it has them, and
        /// passed at `PASSED` alone; read from a claim of another kind it
        /// is none (timbers-claims-move-to-the-catalogued-kinds).
        #[test]
        fn every_tests_body_reads_back_from_its_claim(
            result in arbitrary::test_result(),
            subject in arbitrary::digest(),
            revision in arbitrary::revision(),
            build in proptest::option::of(arbitrary::build()),
            other in arbitrary::kind(),
        ) {
            let made = result.claim(subject, revision, build);
            prop_assert_eq!(made.kind, ClaimKind::Test);
            prop_assert_eq!(made.body.get("suite").is_none(), result.suite.is_none());
            prop_assert_eq!(
                made.body.get("installation").is_none(),
                result.installation.is_none()
            );
            let back = Claim::from_envelope(&sealed(&made, "runner")).unwrap();
            prop_assert_eq!(TestResult::of(&back), Some(result.clone()));
            prop_assert_eq!(result.passed(), result.result == TestOutcome::Passed);
            if other != ClaimKind::Test {
                prop_assert_eq!(TestResult::of(&Claim { kind: other, ..back }), None);
            }
            crate::round_trip(result);
        }

        /// A listing reads back with its root byte for byte, and one with
        /// no root, a key's or a workflow identity's, writes no `root`, so
        /// it keeps the bytes it had before members were listed (143); one
        /// with no machines writes no `machines`.
        #[test]
        fn a_listing_reads_back_and_one_with_no_root_writes_none(
            listing in arbitrary::named_signer(),
        ) {
            let written = serde_json::to_value(&listing).unwrap();
            prop_assert_eq!(written.get("root").is_none(), listing.root.is_none());
            prop_assert_eq!(written.get("machines").is_none(), listing.machines.is_none());
            crate::round_trip(listing);
        }
    }

    /// A signer of every machine of the root `local`, in a policy for a
    /// layout, and the core's listing of the machine `mac-1`'s key, each
    /// read back as the value written, its root, digest, machine's name,
    /// id and key among them.
    #[test]
    fn a_signer_of_every_machine_reads_back_as_written() {
        let domain = Digest::of(b"first entry");
        let every = NamedSigner {
            id: SignerId::new("machines"),
            verified_by: "local".into(),
            kinds: vec![ClaimKind::Report],
            checks: vec![],
            root: None,
            machines: Some(Machines {
                root: "local".into(),
                domain: domain.clone(),
                machine: None,
            }),
            installations: None,
        };
        let listing = NamedSigner {
            verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMac1".into(),
            machines: Some(Machines {
                machine: Some(ListedMachine {
                    name: "mac-1".into(),
                    id: Digest::of(b"mac-1's first key event"),
                    key: KeyLine::new("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMac1"),
                }),
                ..every.machines.clone().unwrap()
            }),
            ..every.clone()
        };
        let layout = crate::Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![every.clone()],
        };
        let written = serde_json::to_value(&listing).unwrap();
        assert_eq!(written["machines"]["root"], "local");
        assert_eq!(written["machines"]["domain"], json!(domain));
        assert_eq!(written["machines"]["machine"]["name"], "mac-1");
        assert_eq!(
            serde_json::to_value(&every).unwrap()["machines"].get("machine"),
            None
        );
        crate::round_trip(every);
        crate::round_trip(listing);
        crate::round_trip(layout);
    }

    /// A signer listed by a host key writes no `machines`, and its bytes
    /// are those it wrote before a signer could name every machine.
    #[test]
    fn a_keys_listing_writes_no_machines() {
        let listing = NamedSigner {
            id: SignerId::new("host"),
            verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHost".into(),
            kinds: vec![ClaimKind::Report, ClaimKind::Provenance],
            checks: vec![Check::new("cli:test")],
            root: None,
            machines: None,
            installations: None,
        };
        assert_eq!(
            String::from_utf8(canonical(&listing)).unwrap(),
            r#"{"id":"host","verified_by":"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHost","kinds":["report","provenance"],"checks":["cli:test"]}"#
        );
    }

    fn acme() -> PolicyChange {
        PolicyChange {
            roots: vec![RootFile {
                name: "acme".into(),
                path: ".config/timber/roots/acme.json".into(),
                digest: Digest::of(b"acme's root"),
            }],
        }
    }

    /// A member's signature over a policy is written under timber's
    /// predicate type for `policy_change`, about the policy file's digest
    /// at its revision, naming each root file, and reads back the same
    /// claim; read as a promotion it is none
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    #[test]
    fn a_signed_policy_is_written_and_read_back_as_its_own_kind() {
        let policy = Digest::of(b"[signers.chuck]");
        let made = acme().claim(policy.clone(), Revision::new("4f2a9c1"));
        let statement: Value = serde_json::from_slice(&made.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/policy_change/v1"
        );
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": policy.hex()}}])
        );
        assert_eq!(statement["predicate"]["revision"], "4f2a9c1");
        assert_eq!(
            statement["predicate"]["body"],
            json!({"roots": [{
                "name": "acme",
                "path": ".config/timber/roots/acme.json",
                "digest": Digest::of(b"acme's root").to_string(),
            }]})
        );
        assert!(statement["predicate"].get("build").is_none());

        let back = Claim::from_envelope(&sealed(&made, "chuck")).unwrap();
        assert_eq!(back, made);
        assert_eq!(PolicyChange::of(&back), Some(acme()));
        assert_eq!(
            made.payload(),
            acme().claim(policy, Revision::new("4f2a9c1")).payload()
        );
        assert_eq!(crate::Promotion::of(&back), None, "no promotion");
        assert_eq!(
            PolicyChange::of(&Claim {
                kind: ClaimKind::Promotion,
                ..back.clone()
            }),
            None
        );
        assert_eq!(
            PolicyChange::of(&Claim {
                build: Some(BuildId::new("b7e1")),
                ..back
            }),
            None
        );
        crate::round_trip(acme());
    }

    fn landed(predecessor: Option<Digest>) -> PolicyLanding {
        PolicyLanding {
            roots: acme().roots,
            predecessor,
        }
    }

    /// The record of a policy's landing is written under timber's
    /// predicate type for `policy_landing`, about the policy file's digest
    /// at its revision, naming each root file and the record before it, and
    /// reads back the same claim
    /// (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
    #[test]
    fn a_policy_landing_is_written_and_read_back_as_its_own_kind() {
        let policy = Digest::of(b"[signers.chuck]");
        let record = landed(Some(Digest::of(b"the record before")));
        let made = record.claim(policy.clone(), Revision::new("4f2a9c1"));
        let statement: Value = serde_json::from_slice(&made.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/policy_landing/v1"
        );
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": policy.hex()}}])
        );
        assert_eq!(statement["predicate"]["revision"], "4f2a9c1");
        assert!(statement["predicate"].get("build").is_none());
        assert_eq!(
            statement["predicate"]["body"],
            json!({
                "roots": [{
                    "name": "acme",
                    "path": ".config/timber/roots/acme.json",
                    "digest": Digest::of(b"acme's root").to_string(),
                }],
                "predecessor": Digest::of(b"the record before").to_string(),
            })
        );
        let back = Claim::from_envelope(&sealed(&made, "timber")).unwrap();
        assert_eq!(back, made);
        assert_eq!(PolicyLanding::of(&back), Some(record.clone()));
        assert_eq!(
            PolicyLanding::of(&Claim {
                build: Some(BuildId::new("b7e1")),
                ..back
            }),
            None
        );
        crate::round_trip(record);
    }

    /// The repository's first record names no predecessor: its body holds
    /// none, and it reads back naming none.
    #[test]
    fn a_first_policy_landing_writes_no_predecessor() {
        let made = landed(None).claim(Digest::of(b""), Revision::new("4f2a9c1"));
        assert!(made.body.get("predecessor").is_none(), "{}", made.body);
        let back = Claim::from_envelope(&sealed(&made, "timber")).unwrap();
        assert_eq!(PolicyLanding::of(&back), Some(landed(None)));
    }

    /// The workflow's witness of a landing and a member's signature over a
    /// policy count for different things, so neither reads as the other,
    /// though their bodies are alike.
    #[test]
    fn a_policy_landing_reads_as_no_members_signature_nor_one_as_it() {
        let (policy, revision) = (Digest::of(b"[signers.chuck]"), Revision::new("4f2a9c1"));
        let landing = landed(None).claim(policy.clone(), revision.clone());
        assert_eq!(PolicyChange::of(&landing), None);
        let signed = acme().claim(policy, revision);
        assert_eq!(PolicyLanding::of(&signed), None);
    }

    /// A fetch's claim is written under timber's predicate type for
    /// `fetch`, about the kept artifact's digest, naming no revision and
    /// no build identity, and reads back from its signed envelope as the
    /// same claim with its body as made
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    #[test]
    fn a_fetch_claim_round_trips_through_its_envelope() {
        let artifact = Digest::of(b"left-pad-1.3.0.tgz");
        let body = FetchBody {
            ecosystem: Ecosystem::new("npm"),
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
            upstream: Upstream::new("https://registry.npmjs.org"),
            address: "https://registry.npmjs.org/left-pad/-/left-pad-1.3.0.tgz".into(),
            checksum: Checksum::Sha512("ab".repeat(64)),
            fetched_at: 1_765_700_000,
        };
        let made = body.claim(artifact.clone());
        let statement: Value = serde_json::from_slice(&made.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://agentplot.github.io/timber/claim/fetch/v1"
        );
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": artifact.hex()}}])
        );
        assert!(statement["predicate"].get("revision").is_none());
        assert!(statement["predicate"].get("build").is_none());
        assert_eq!(
            statement["predicate"]["body"]["checksum"],
            json!({"sha512": "ab".repeat(64)})
        );

        let back = Claim::from_envelope(&sealed(&made, "box")).unwrap();
        assert_eq!(back, made);
        assert_eq!(back.kind, ClaimKind::Fetch);
        assert_eq!(back.subject, artifact);
        assert_eq!(back.build, None);
        assert_eq!(FetchBody::of(&back), Some(body.clone()));
        assert_eq!(
            FetchBody::of(&Claim {
                revision: Revision::new("4f2a9c1"),
                ..back.clone()
            }),
            None
        );
        assert_eq!(
            FetchBody::of(&Claim {
                kind: ClaimKind::Provenance,
                ..back
            }),
            None
        );
        crate::round_trip(body);
    }

    /// No predicate type reads as `check`, neither one the public catalogue
    /// names nor one in timber's own form, whose every other kind reads as
    /// itself; and a claim of the kind is one timber signs none of
    /// (timber-signs-under-the-public-catalogue-of-claim-kinds).
    #[test]
    fn no_predicate_type_reads_as_a_check() {
        let catalogue = [
            "https://slsa.dev/provenance/v1",
            "https://slsa.dev/verification_summary/v1",
            "https://in-toto.io/attestation/test-result/v0.1",
            "https://in-toto.io/attestation/vulns/v0.1",
            "https://in-toto.io/attestation/release/v0.1",
            "https://in-toto.io/attestation/link/v0.3",
            "https://in-toto.io/attestation/scai/attribute-report/v0.3",
            "https://in-toto.io/attestation/runtime-trace/v0.1",
            "https://spdx.dev/Document/v2.3",
            "https://cyclonedx.org/bom",
        ];
        let read = |predicate_type: &str| catalogue::kind_of(predicate_type).map(|(kind, _)| kind);
        for predicate_type in catalogue {
            assert_ne!(read(predicate_type), Some(ClaimKind::Check));
        }
        for kind in ClaimKind::CLAIMED {
            assert_ne!(kind, ClaimKind::Check);
            assert_eq!(read(&kind.predicate_type()), Some(kind));
        }
        assert_eq!(ClaimKind::Check.name(), "check");
        assert_eq!(
            serde_json::to_value(ClaimKind::Check).unwrap(),
            json!("check")
        );
        let own = ClaimKind::Check.predicate_type();
        assert_eq!(read(&own), None);
        assert_eq!(read(&format!("{}check/v1", catalogue::OWN)), None);

        let source = Source::new(crate::Seam::Signer, "fake");
        let check = Claim {
            kind: ClaimKind::Check,
            ..claim(None)
        };
        assert_eq!(Claim::from_envelope(&sealed(&check, "forge")), None);
        assert!(matches!(
            check.signable(&source),
            Err(SeamError::Refused(_))
        ));
        assert_eq!(claim(None).signable(&source), Ok(()));
    }

    fn tested(body: Value) -> Claim {
        Claim {
            kind: ClaimKind::Test,
            body,
            ..claim(Some("b7e1"))
        }
    }

    /// A passed test naming the suite `e2e` and the installation
    /// `staging` reads back the same and passed, in in-toto Test Result's
    /// words (timbers-claims-move-to-the-catalogued-kinds).
    #[test]
    fn a_passed_test_reads_back_and_passed() {
        let e2e = TestResult {
            result: TestOutcome::Passed,
            suite: Some(crate::Suite::new("e2e")),
            installation: Some(crate::InstallationName::new("staging")),
        };
        let made = e2e.claim(Digest::of(b"index"), Revision::new("4f2a9c1"), None);
        assert_eq!(
            made.body,
            json!({ "result": "PASSED", "suite": "e2e", "installation": "staging" })
        );
        let back = Claim::from_envelope(&sealed(&made, "runner")).unwrap();
        assert_eq!(TestResult::of(&back), Some(e2e.clone()));
        assert!(TestResult::of(&back).unwrap().passed());
        crate::round_trip(e2e);
    }

    /// A test that warned or failed did not pass.
    #[test]
    fn a_test_that_warned_or_failed_did_not_pass() {
        for (word, outcome) in [
            ("WARNED", TestOutcome::Warned),
            ("FAILED", TestOutcome::Failed),
        ] {
            let read = TestResult::of(&tested(json!({ "result": word }))).unwrap();
            assert_eq!(read.result, outcome);
            assert_eq!((read.suite, read.installation), (None, None));
            assert!(!TestResult::of(&tested(json!({ "result": word })))
                .unwrap()
                .passed());
        }
    }

    /// A test claim's body of another form reads as no test's, so the
    /// test did not pass.
    #[test]
    fn a_body_of_another_form_reads_as_no_tests() {
        for body in [
            json!({ "says": "ok" }),
            json!({}),
            json!({ "result": "passed" }),
        ] {
            assert_eq!(TestResult::of(&tested(body.clone())), None, "{body}");
        }
    }

    /// An envelope as timber signed it before the forms that stay, by the
    /// name of its file, which never changes.
    fn signed_before(name: &str) -> Claim {
        let held = match name {
            "provenance" => include_str!("../tests/signed_before/provenance.json"),
            "provenance_notes" => include_str!("../tests/signed_before/provenance_notes.json"),
            "verdict" => include_str!("../tests/signed_before/verdict.json"),
            "test" => include_str!("../tests/signed_before/test.json"),
            "review" => include_str!("../tests/signed_before/review.json"),
            "rebuild" => include_str!("../tests/signed_before/rebuild.json"),
            "acceptance" => include_str!("../tests/signed_before/acceptance.json"),
            "promotion" => include_str!("../tests/signed_before/promotion.json"),
            "carried" => include_str!("../tests/signed_before/carried.json"),
            "layout_policy" => include_str!("../tests/signed_before/layout_policy.json"),
            "report" => include_str!("../tests/signed_before/report.json"),
            "link" => include_str!("../tests/signed_before/link.json"),
            "policy_change" => include_str!("../tests/signed_before/policy_change.json"),
            "fetch" => include_str!("../tests/signed_before/fetch.json"),
            "policy_landing" => include_str!("../tests/signed_before/policy_landing.json"),
            other => panic!("no envelope of {other}"),
        };
        let envelope: Envelope = serde_json::from_str(held).unwrap();
        Claim::from_envelope(&envelope).unwrap_or_else(|| panic!("{name} is no claim"))
    }

    const LANDED: &str = "4f2a9c1d5e6b7a8f9012345678901234567890ab";
    const BUILT: &str = "b7e1c0d2";

    /// Another party's verdict of `check`, as the envelopes signed before
    /// carry it.
    fn their_verdict(check: &str, passed: bool) -> Envelope {
        Envelope {
            payload_type: IN_TOTO.into(),
            payload: format!(r#"{{"their":"{check}","run":{passed}}}"#).into_bytes(),
            signatures: vec![signature(
                "runner",
                "SHA256:runner",
                &(0..64).collect::<Vec<u8>>(),
            )],
        }
    }

    /// Each kind signed before reads as its kind, about its digest, at its
    /// revision and of its build
    /// (verify-answers-a-claim-signed-under-timbers-old-type).
    #[test]
    fn claim_form_before_each_kind_names_its_digest_revision_and_build() {
        let (artifact, index, policy) = (
            Digest::of(b"acme's artifact"),
            Digest::of(b"acme's index"),
            Digest::of(b"acme's policy"),
        );
        let held = [
            ("provenance", ClaimKind::Provenance, &artifact, true),
            ("provenance_notes", ClaimKind::Provenance, &artifact, false),
            ("verdict", ClaimKind::Verdict, &artifact, true),
            ("test", ClaimKind::Test, &index, true),
            ("review", ClaimKind::Review, &index, false),
            ("rebuild", ClaimKind::Rebuild, &artifact, true),
            ("acceptance", ClaimKind::Acceptance, &index, false),
            ("promotion", ClaimKind::Promotion, &index, false),
            ("carried", ClaimKind::Carried, &artifact, true),
            ("layout_policy", ClaimKind::LayoutPolicy, &index, false),
            ("report", ClaimKind::Report, &index, false),
            ("link", ClaimKind::Link, &index, false),
            ("policy_change", ClaimKind::PolicyChange, &policy, false),
            ("fetch", ClaimKind::Fetch, &artifact, false),
            ("policy_landing", ClaimKind::PolicyLanding, &policy, false),
        ];
        for kind in ClaimKind::CLAIMED {
            assert!(held.iter().any(|(_, k, ..)| *k == kind), "{kind}");
        }
        for (name, kind, subject, built) in held {
            let claim = signed_before(name);
            assert_eq!((claim.kind, &claim.subject), (kind, subject), "{name}");
            let revision = if kind == ClaimKind::Fetch { "" } else { LANDED };
            assert_eq!(claim.revision.as_str(), revision, "{name}");
            let build = built.then(|| BuildId::new(BUILT));
            assert_eq!(claim.build, build, "{name}");
        }
    }

    /// The facts of each kind that has a type here, as they were signed.
    #[test]
    fn claim_form_before_each_body_reads_with_every_fact() {
        let index = Digest::of(b"acme's index");
        let landed = Revision::new(LANDED);
        assert_eq!(
            TestResult::of(&signed_before("test")),
            Some(TestResult {
                result: TestOutcome::Passed,
                suite: Some(crate::Suite::new("e2e")),
                installation: Some(InstallationName::new("staging")),
            })
        );
        assert_eq!(
            Link::of(&signed_before("link")),
            Some(Link {
                index: index.clone(),
                revision: landed.clone(),
                verdicts: vec![
                    their_verdict("test", true).digest(),
                    their_verdict("e2e", false).digest(),
                ],
            })
        );
        assert_eq!(
            crate::Promotion::of(&signed_before("promotion")),
            Some(crate::Promotion {
                channel: crate::ChannelName::new("stable"),
                component: ComponentName::new("web"),
                to: crate::Moved {
                    version: Version::new("1.4.0"),
                    index: index.clone(),
                },
                from: Some(crate::Moved {
                    version: Version::new("1.3.0"),
                    index: Digest::of(b"acme's index before"),
                }),
                predecessor: Some(Digest::of(b"acme's promotion before")),
                asked_by: None,
                asker: Some(crate::Asker::Ci),
                cause: Some(crate::Cause::Publish {
                    revision: landed.clone(),
                    index: index.clone(),
                }),
                executor: None,
                policy: crate::Satisfied {
                    revision: landed,
                    claims: vec![Digest::of(b"acme's provenance")],
                },
                at: 1_766_541_480,
            })
        );
        assert_eq!(
            FetchBody::of(&signed_before("fetch")),
            Some(FetchBody {
                ecosystem: Ecosystem::new("npm"),
                name: EcosystemName::new("left-pad"),
                version: Version::new("1.3.0"),
                upstream: Upstream::new("https://registry.example.com"),
                address: "https://registry.example.com/left-pad/-/left-pad-1.3.0.tgz".into(),
                checksum: Checksum::Sha512("ab".repeat(64)),
                fetched_at: 1_766_541_480,
            })
        );
        assert_eq!(
            PolicyChange::of(&signed_before("policy_change")),
            Some(acme())
        );
        assert_eq!(
            PolicyLanding::of(&signed_before("policy_landing")),
            Some(landed_after(b"acme's record before"))
        );
    }

    fn landed_after(before: &[u8]) -> PolicyLanding {
        landed(Some(Digest::of(before)))
    }

    /// The facts of each other kind, whose reader is of another crate or
    /// that has none, stand in its body as they were signed.
    #[test]
    fn claim_form_before_each_other_body_holds_every_fact() {
        let index = Digest::of(b"acme's index");
        let carried = |check: &str, passed: bool| {
            json!({
                "found": {
                    "seam": "landing",
                    "revision": LANDED,
                    "at": format!("origin refs/runs/box:c0ffee/linux-x64/{check}.json"),
                },
                "check": check,
                "build": BUILT,
                "outcome": if passed { "pass" } else { "fail" },
                "signer": "runner",
                "envelope": their_verdict(check, passed),
            })
        };
        for (name, body) in [
            (
                "provenance",
                json!({
                    "output": "web:package",
                    "ecosystem": "npm",
                    "name": "@acme/web",
                    "version": "1.4.0",
                    "outcome": "pass",
                    "carried": [carried("test", true), carried("e2e", false)],
                }),
            ),
            (
                "provenance_notes",
                json!({ "notes": {
                    "component": "web",
                    "version": "1.4.0",
                    "last": "web-v1.3.0",
                    "commits": [LANDED, "77b0e3d5e6b7a8f9012345678901234567890abc"],
                }}),
            ),
            ("verdict", json!({ "check": "test", "outcome": "pass" })),
            ("review", json!({})),
            ("rebuild", json!({ "matched": true })),
            ("acceptance", json!({})),
            (
                "carried",
                json!({
                    "found": "origin refs/runs/box:c0ffee",
                    "envelope": their_verdict("test", true),
                }),
            ),
            (
                "layout_policy",
                json!({ "claims": [{
                    "kind": "provenance",
                    "check": null,
                    "signers": [{
                        "id": "host",
                        "verified_by": "ssh-ed25519 AAAAC3NzaAcme",
                        "kinds": ["provenance"],
                        "checks": [],
                    }],
                }]}),
            ),
            (
                "report",
                json!({
                    "installation": "production",
                    "component": "web",
                    "channel": "stable",
                    "version": "1.4.0",
                    "index": index,
                    "runs": Digest::of(b"acme's artifact"),
                    "converged_at": "2025-12-24T01:59:30Z",
                    "at": 1_766_541_600,
                }),
            ),
        ] {
            assert_eq!(signed_before(name).body, body, "{name}");
        }
    }

    /// Whether `claim` holds a body of its kind, and the body it holds as
    /// it writes it.
    fn read_as_its_kind(claim: &Claim) -> Option<Value> {
        fn written<T: Serialize>(body: Option<T>) -> Option<Value> {
            body.map(|b| serde_json::to_value(b).unwrap())
        }
        match claim.kind {
            ClaimKind::Link => written(Link::of(claim)),
            ClaimKind::Fetch => written(FetchBody::of(claim)),
            ClaimKind::Test => written(TestResult::of(claim)),
            ClaimKind::PolicyChange => written(PolicyChange::of(claim)),
            ClaimKind::PolicyLanding => written(PolicyLanding::of(claim)),
            ClaimKind::Promotion => written(crate::Promotion::of(claim)),
            kind => panic!("no reader of {kind} stands here"),
        }
    }

    /// A body with one member more reads as the same body without it, and
    /// one that lacks a member its kind needs reads as no body of its kind
    /// (a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know).
    #[test]
    fn claim_form_member_added_is_passed_over_and_one_missing_is_not() {
        for (name, within, needed) in [
            ("link", "", "landing"),
            ("link", "/landing", "verdicts"),
            ("fetch", "", "checksum"),
            ("test", "", "result"),
            ("policy_change", "", "roots"),
            ("policy_landing", "", "roots"),
            ("policy_landing", "/roots/0", "digest"),
            ("promotion", "", "policy"),
            ("promotion", "/to", "version"),
        ] {
            let before = signed_before(name);
            let as_signed = read_as_its_kind(&before);
            assert!(as_signed.is_some(), "{name}");

            let mut added = before.clone();
            added.body.pointer_mut(within).unwrap()["added_later"] = json!({ "says": "more" });
            assert_eq!(read_as_its_kind(&added), as_signed, "{name}{within}");

            let mut missing = before;
            let members = missing.body.pointer_mut(within).unwrap();
            assert!(members.as_object_mut().unwrap().remove(needed).is_some());
            assert_eq!(read_as_its_kind(&missing), None, "{name}{within}/{needed}");
        }
    }

    #[test]
    fn a_members_principal_is_its_listing_before_its_root() {
        let principal = Digest::of(b"chuck's first key event");
        let member = NamedSigner {
            id: SignerId::new("chuck"),
            verified_by: format!("{principal}@acme"),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root: Some(Root {
                name: "acme".into(),
                domain: Digest::of(b"acme's first entry"),
            }),
            installations: None,
            machines: None,
        };
        assert_eq!(member.principal(), Some(principal));
        let written = serde_json::to_value(&member).unwrap();
        assert_eq!(
            written["root"],
            json!({ "name": "acme", "domain": Digest::of(b"acme's first entry") })
        );
        crate::round_trip(member.clone());
        let of_no_digest = NamedSigner {
            verified_by: "hello@acme".into(),
            ..member.clone()
        };
        assert_eq!(of_no_digest.principal(), None);
        let host = NamedSigner {
            id: SignerId::new("host"),
            verified_by: "ssh-ed25519 AAAAC3Nza".into(),
            root: None,
            ..member
        };
        assert_eq!(host.principal(), None);
    }

    /// `job`, listed by a key, with `kinds` and `installations`.
    fn listed(kinds: &[ClaimKind], installations: Option<&[&str]>) -> NamedSigner {
        NamedSigner {
            id: SignerId::new("job"),
            verified_by: "ssh-ed25519 AAAAC3Nza".into(),
            kinds: kinds.to_vec(),
            checks: vec![],
            root: None,
            installations: installations.map(|i| i.iter().map(ToString::to_string).collect()),
            machines: None,
        }
    }

    #[test]
    fn a_report_signers_installations_are_written_and_read_back() {
        let named = listed(&[ClaimKind::Report], Some(&["control-plane.staging"]));
        let written = serde_json::to_value(&named).unwrap();
        assert_eq!(written["installations"], json!(["control-plane.staging"]));
        assert_eq!(
            serde_json::from_value::<NamedSigner>(written).unwrap(),
            named
        );

        let none = listed(&[ClaimKind::Report], None);
        let before =
            r#"{"id":"job","verified_by":"ssh-ed25519 AAAAC3Nza","kinds":["report"],"checks":[]}"#;
        assert_eq!(serde_json::to_string(&none).unwrap(), before);
        assert_eq!(serde_json::from_str::<NamedSigner>(before).unwrap(), none);
    }

    #[test]
    fn a_report_signers_installations_are_all_it_may_report() {
        let may = |signer: &NamedSigner, component: &str, installation: &str| {
            signer.may_report(
                &ComponentName::new(component),
                &InstallationName::new(installation),
            )
        };
        let every = listed(&[ClaimKind::Report], None);
        assert!(may(&every, "web", "staging"));
        assert!(may(&every, REPOSITORY_COMPONENT, "staging"));

        let web = listed(&[ClaimKind::Report], Some(&["web.staging"]));
        assert!(may(&web, "web", "staging"));
        assert!(!may(&web, "web", "production"));
        assert!(!may(&web, "api", "staging"));

        // An entry with no component is of a file that declares none.
        let bare = listed(&[ClaimKind::Report], Some(&["staging"]));
        assert!(may(&bare, REPOSITORY_COMPONENT, "staging"));
        assert!(!may(&bare, REPOSITORY_COMPONENT, "production"));
        assert!(!may(&bare, "web", "staging"));

        assert!(!may(
            &listed(&[ClaimKind::Report], Some(&[])),
            "web",
            "staging"
        ));
        assert!(!may(
            &listed(&[ClaimKind::Provenance], None),
            "web",
            "staging"
        ));
        assert!(!may(
            &listed(&[ClaimKind::Provenance], Some(&["web.staging"])),
            "web",
            "staging"
        ));
    }

    #[test]
    fn a_signature_with_no_material_is_written_as_before() {
        let e = Envelope::signed("t", b"p".to_vec(), signature("host", "", &[1, 2]));
        assert_eq!(
            String::from_utf8(canonical(&e)).unwrap(),
            r#"{"payload_type":"t","payload":[112],"signatures":[{"signer":"host","sig":[1,2]}]}"#
        );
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
}
