//! A claim about one digest by one signer, and the envelope that carries
//! it signed (an-attestation-is-kept-only-beside-its-digest,
//! every-claim-names-its-revision-and-its-build): an in-toto statement
//! in DSSE's shape, the form of every attestation.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::catalogue;
use crate::domain::KeyLine;
use crate::naming;
use crate::once::Once;
use crate::{
    canonical, BuildId, Checksum, ComponentName, Digest, Ecosystem, EcosystemName, Envelope,
    InstallationName, Revision, SeamError, SeamResult, Source, Upstream, Version, Why,
    REPOSITORY_COMPONENT,
};

/// The payload type of an envelope holding an in-toto statement.
pub const IN_TOTO: &str = "application/vnd.in-toto+json";

/// The type every in-toto statement names itself by.
pub const STATEMENT: &str = "https://in-toto.io/Statement/v1";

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
    /// Checks passed on a build: a kind a policy requires, which a signed
    /// result of a run of checks meets, and no claim is of.
    Verdict,
    /// A test ran.
    Test,
    /// A reviewer approved: a kind a policy requires, and no claim is of.
    Review,
    /// A verifier rebuilt it and the digests matched or did not.
    Rebuild,
    /// A channel moved to it
    /// (a-promotion-is-appended-only-after-its-predecessor-is-the-head).
    Promotion,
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
    /// recorded for it (every-publish-signs-a-link-to-its-landing).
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
    /// Every kind a claim is of, so every one a predicate type reads as: each
    /// but those that a policy requires and no act signs, a verdict, a review
    /// and a check.
    pub const CLAIMED: [ClaimKind; 10] = [
        ClaimKind::Provenance,
        ClaimKind::Test,
        ClaimKind::Rebuild,
        ClaimKind::Promotion,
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
            ClaimKind::Promotion => "promotion",
            ClaimKind::LayoutPolicy => "layout_policy",
            ClaimKind::Report => "report",
            ClaimKind::Link => "link",
            ClaimKind::PolicyChange => "policy_change",
            ClaimKind::Fetch => "fetch",
            ClaimKind::PolicyLanding => "policy_landing",
            ClaimKind::Check => "check",
        }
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
/// claim's kind says, fixed by the units that make each kind: the catalogue's
/// predicate for a kind of the catalogue's, and for one of timber's own its
/// facts, its repository among them, beside which `revision` and `build`
/// stand in the predicate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub subject: Digest,
    pub kind: ClaimKind,
    pub revision: Revision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<BuildId>,
    pub body: Value,
}

/// A claim as the in-toto statement that is signed.
#[derive(Serialize, Deserialize)]
struct Statement {
    #[serde(rename = "_type")]
    statement: String,
    subject: Vec<Subject>,
    #[serde(rename = "predicateType")]
    predicate_type: String,
    predicate: Value,
}

#[derive(Serialize, Deserialize)]
struct Subject {
    /// What in-toto calls a link's subject by, and none for another kind's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<Value>,
    digest: BTreeMap<String, String>,
}

impl Statement {
    /// The in-toto statement that `envelope`'s payload is, none where it is
    /// another, and where it gives a member twice.
    fn of(envelope: &Envelope) -> Option<Statement> {
        let Once(held) = serde_json::from_slice(&envelope.payload).ok()?;
        let held: Statement = serde_json::from_value(held).ok()?;
        (held.statement == STATEMENT).then_some(held)
    }

    /// Each digest that it is about, in its order.
    fn about(&self) -> Vec<Digest> {
        let digests = self.subject.iter().flat_map(|subject| &subject.digest);
        digests
            .filter_map(|(algorithm, hex)| Digest::parse(&format!("{algorithm}:{hex}")).ok())
            .collect()
    }
}

/// The member of a predicate of timber's own that names its revision, left
/// out where the claim names none, as a fetch's does.
const REVISION: &str = "revision";
/// The member of a predicate of timber's own that names its build, left out
/// where the claim names none.
const BUILD: &str = "build";

/// The revision of a claim that names none.
fn no_revision() -> Revision {
    Revision::new("")
}

fn names_none(revision: &Revision) -> bool {
    revision.as_str().is_empty()
}

impl Claim {
    /// Whether timber signs the claim, asked by each signer profile before
    /// it signs: refused in `source`'s name for one of a kind that a policy
    /// requires and no claim is of, a verdict, a review or a check
    /// (timber-signs-under-the-public-catalogue-of-claim-kinds).
    pub fn signable(&self, source: &Source) -> SeamResult<()> {
        if ClaimKind::CLAIMED.contains(&self.kind) {
            return Ok(());
        }
        Err(SeamError::refused(
            source,
            Why::Said,
            Some(format!(
                "no claim is of the kind {}, which a policy requires and timber never signs",
                self.kind
            )),
        ))
    }

    /// The bytes a signer signs: the claim as an in-toto statement whose
    /// subject is the digest and whose predicate type is its kind's
    /// ([`catalogue::type_of`]), so every signer signs the same bytes for the
    /// same claim. The predicate of a catalogued kind is the body whole, and
    /// that of timber's own holds the body's facts with the revision and the
    /// build beside them. A link's subject is named `index`, as in-toto asks a
    /// name of one (a-publishs-link-is-in-totos-link).
    ///
    /// # Panics
    ///
    /// For a kind that no claim is of, which each signer refuses first
    /// ([`Claim::signable`]).
    pub fn payload(&self) -> Vec<u8> {
        let mut predicate = self.body.clone();
        if catalogue::catalogued(self.kind).is_none() {
            let facts = predicate
                .as_object_mut()
                .expect("a claim of timber's own holds its facts by name");
            if !names_none(&self.revision) {
                facts.insert(REVISION.into(), self.revision.as_str().into());
            }
            if let Some(build) = &self.build {
                facts.insert(BUILD.into(), build.as_str().into());
            }
        }
        canonical(&Statement {
            statement: STATEMENT.into(),
            subject: vec![Subject {
                name: (self.kind == ClaimKind::Link).then(|| "index".into()),
                digest: BTreeMap::from([(
                    self.subject.algorithm().to_string(),
                    self.subject.hex().to_string(),
                )]),
            }],
            predicate_type: catalogue::type_of(self.kind).expect("a claim is of a claimed kind"),
            predicate,
        })
    }

    /// The claim an envelope holds, or `None` for an envelope in any other
    /// form, such as another party's, which is carried as made
    /// (timber-signs-only-what-its-own-party-observed) and never read as a
    /// claim of timber's form, for one of another type, and for one holding
    /// any number of signatures but one. One of timber's own kind is none
    /// where it neither names its repository nor says that it has none. One of
    /// a catalogued kind holds the catalogue's whole predicate as its body,
    /// and names the revision and the build that the predicate does.
    ///
    /// Of several subjects, the claim is about the index that a move or a
    /// report names itself, and about the first otherwise. A reader that asks
    /// about one digest asks [`Claim::on`].
    pub fn from_envelope(envelope: &Envelope) -> Option<Claim> {
        Claim::read(envelope, None)
    }

    /// The claim that `envelope` holds, about `on` where that is among its
    /// subjects, and as [`Claim::from_envelope`] reads it where it is not.
    pub fn on(envelope: &Envelope, on: &Digest) -> Option<Claim> {
        Claim::read(envelope, Some(on))
    }

    /// Every digest that the claim `envelope` holds is about, none where it
    /// holds no claim.
    pub fn subjects(envelope: &Envelope) -> Vec<Digest> {
        match Claim::from_envelope(envelope) {
            Some(_) => Statement::of(envelope).map_or_else(Vec::new, |held| held.about()),
            None => Vec::new(),
        }
    }

    fn read(envelope: &Envelope, on: Option<&Digest>) -> Option<Claim> {
        if envelope.payload_type != IN_TOTO || envelope.sole().is_none() {
            return None;
        }
        let statement = Statement::of(envelope)?;
        let subjects = statement.about();
        let kind = catalogue::kind_of(&statement.predicate_type)?;
        let mut body = statement.predicate;
        let (revision, build) = if catalogue::catalogued(kind).is_some() {
            catalogue::made_for(kind, &body)
        } else {
            let facts = body.as_object_mut()?;
            let revision = facts.remove(REVISION).map(serde_json::from_value);
            let build = facts.remove(BUILD).map(serde_json::from_value);
            naming::of_own(&body)?;
            (revision.transpose().ok()?, build.transpose().ok()?)
        };
        let own = match kind {
            ClaimKind::Promotion => body.pointer("/to/index"),
            ClaimKind::Report => body.get("index"),
            _ => None,
        };
        let own = own.and_then(|own| subjects.iter().find(|held| own == held.as_str()));
        let asked = on.filter(|on| subjects.contains(on));
        Some(Claim {
            subject: asked.or(own).or(subjects.first())?.clone(),
            kind,
            revision: revision.unwrap_or_else(no_revision),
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

impl Link {
    /// The claim about the index, of the kind `link`, made for the
    /// landed revision with no build identity, whose body is in-toto's Link:
    /// the revision and each verdict's digest in order as its materials
    /// (every-claim-names-its-revision-and-its-build,
    /// a-publishs-link-is-in-totos-link).
    pub fn claim(&self) -> Claim {
        Claim {
            subject: self.index.clone(),
            kind: ClaimKind::Link,
            revision: self.revision.clone(),
            build: None,
            body: catalogue::link(self),
        }
    }

    /// The link `claim` holds, or `None` for a claim of another kind, one
    /// whose body is not a publish's link, or one naming a build.
    pub fn of(claim: &Claim) -> Option<Link> {
        if claim.kind != ClaimKind::Link || claim.build.is_some() {
            return None;
        }
        Some(Link {
            index: claim.subject.clone(),
            revision: claim.revision.clone(),
            verdicts: catalogue::linked(&claim.body)?,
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
    /// this one, its moment as RFC 3339 text in UTC
    /// (a-recorded-time-is-rfc-3339-in-a-field-named-at).
    pub fn claim(&self, artifact: Digest) -> Claim {
        Claim {
            subject: artifact,
            kind: ClaimKind::Fetch,
            revision: no_revision(),
            build: None,
            body: crate::moment::timed(self, "fetched_at", self.fetched_at),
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

/// What a test claim says, which is signed as in-toto's Test Result
/// (timbers-claims-move-to-the-catalogued-kinds): what the test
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
    /// and for `build` where it has one, whose body is this result as
    /// in-toto's Test Result
    /// (every-claim-names-its-revision-and-its-build).
    pub fn claim(&self, subject: Digest, revision: Revision, build: Option<BuildId>) -> Claim {
        let body = catalogue::test(self, &revision, build.as_ref());
        Claim {
            subject,
            kind: ClaimKind::Test,
            revision,
            build,
            body,
        }
    }

    /// The result `claim` holds, or `None` for a claim of another kind or one
    /// whose body is not a test's, which reads as no test's.
    pub fn of(claim: &Claim) -> Option<TestResult> {
        if claim.kind != ClaimKind::Test {
            return None;
        }
        catalogue::tested(&claim.body)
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
    use crate::{arbitrary, Origin, Signature};

    fn claim(build: Option<&str>) -> Claim {
        Claim {
            subject: Digest::of(b"index"),
            kind: ClaimKind::Report,
            revision: Revision::new("4f2a9c1"),
            build: build.map(BuildId::new),
            body: json!({"repository": null, "installation": "site"}),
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

    /// `claim` with its repository, which every one that is signed names.
    fn named(claim: Claim) -> Claim {
        claim.naming(&Origin::NONE, None)
    }

    /// The facts of a kind of timber's own stand in the predicate by
    /// themselves, its revision, its build and its repository among them.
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
            "https://timber.dev/claim/report/v1"
        );
        assert_eq!(
            statement["predicate"],
            json!({
                "repository": null,
                "installation": "site",
                "revision": "4f2a9c1",
                "build": "b7e1",
            })
        );
        assert_eq!(c.payload(), claim(Some("b7e1")).payload());
    }

    /// A claim of each kind of timber's own, with any facts beside its
    /// repository.
    fn claims() -> impl Strategy<Value = Claim> {
        let own = ClaimKind::CLAIMED
            .into_iter()
            .filter(|kind| catalogue::catalogued(*kind).is_none());
        (
            arbitrary::digest(),
            proptest::sample::select(own.collect::<Vec<_>>()),
            arbitrary::revision(),
            proptest::option::of(arbitrary::build()),
            proptest::collection::btree_map("fact_[a-z]{1,4}", arbitrary::json(), 0..3),
        )
            .prop_map(|(subject, kind, revision, build, facts)| {
                named(Claim {
                    subject,
                    kind,
                    revision,
                    build,
                    body: Value::Object(facts.into_iter().collect()),
                })
            })
    }

    proptest! {
        /// Every claim of timber's own reads back from the envelope its
        /// signer seals it in, whatever its kind, build and facts, under the
        /// predicate type its kind is written as; one of no build writes none
        /// (every-claim-names-its-revision-and-its-build,
        /// timber-signs-under-the-public-catalogue-of-claim-kinds).
        #[test]
        fn every_claim_of_timbers_own_reads_back_from_its_envelope(
            claim in claims(),
            signature in arbitrary::signature(),
        ) {
            let envelope = Envelope::signed(IN_TOTO, claim.payload(), signature);
            prop_assert_eq!(Claim::from_envelope(&envelope), Some(claim.clone()));
            let statement: Value = serde_json::from_slice(&claim.payload()).unwrap();
            let kind = serde_json::to_value(claim.kind).unwrap();
            prop_assert_eq!(
                &statement["predicateType"],
                &json!(format!("https://timber.dev/claim/{}/v1", kind.as_str().unwrap()))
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
        /// reads back from its bytes with the same digest, its signatures in order with their key ids and
        /// material, an empty key id and no material written as nothing;
        /// carried in another record's JSON it reads back the same; and one
        /// holding any number of signatures but one is no claim of
        /// timber's form (timber-signs-only-what-its-own-party-observed,
        /// a-promotion-is-appended-only-after-its-predecessor-is-the-head).
        #[test]
        fn an_envelope_reads_back_byte_for_byte_with_its_digest(
            envelope in arbitrary::envelope(),
        ) {
            let bytes = envelope.written();
            let back = Envelope::read(bytes).unwrap();
            prop_assert_eq!(&back, &envelope);
            prop_assert_eq!(back.digest(), envelope.digest());
            let written: Value = serde_json::from_slice(bytes).unwrap();
            for (signature, written) in envelope.signatures.iter().zip(written["signatures"].as_array().unwrap()) {
                prop_assert_eq!(written.get("keyid").is_none(), signature.keyid.is_empty());
                prop_assert_eq!(written.get("material").is_none(), signature.material.is_none());
            }
            if envelope.signatures.len() != 1 {
                prop_assert_eq!(envelope.sole(), None);
                prop_assert_eq!(Claim::from_envelope(&envelope), None);
            }
            let found: Envelope = envelope.to_string().parse().unwrap();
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
            let named = &made.body["configuration"][0]["annotations"];
            prop_assert_eq!(named.get("suite").is_none(), result.suite.is_none());
            prop_assert_eq!(
                named.get("installation").is_none(),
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
        let made = named(acme().claim(policy.clone(), Revision::new("4f2a9c1")));
        let statement: Value = serde_json::from_slice(&made.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://timber.dev/claim/policy_change/v1"
        );
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": policy.hex()}}])
        );
        assert_eq!(
            statement["predicate"],
            json!({
                "repository": null,
                "revision": "4f2a9c1",
                "roots": [{
                    "name": "acme",
                    "path": ".config/timber/roots/acme.json",
                    "digest": Digest::of(b"acme's root").to_string(),
                }],
            })
        );

        let back = Claim::from_envelope(&sealed(&made, "chuck")).unwrap();
        assert_eq!(back, made);
        assert_eq!(PolicyChange::of(&back), Some(acme()));
        assert_eq!(
            made.payload(),
            named(acme().claim(policy, Revision::new("4f2a9c1"))).payload()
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
        let made = named(record.claim(policy.clone(), Revision::new("4f2a9c1")));
        let statement: Value = serde_json::from_slice(&made.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://timber.dev/claim/policy_landing/v1"
        );
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": policy.hex()}}])
        );
        assert_eq!(
            statement["predicate"],
            json!({
                "repository": null,
                "revision": "4f2a9c1",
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
        let made = named(landed(None).claim(Digest::of(b""), Revision::new("4f2a9c1")));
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
        let made = named(body.claim(artifact.clone()));
        let statement: Value = serde_json::from_slice(&made.payload()).unwrap();
        assert_eq!(
            statement["predicateType"],
            "https://timber.dev/claim/fetch/v1"
        );
        assert_eq!(
            statement["subject"],
            json!([{"digest": {"sha256": artifact.hex()}}])
        );
        assert!(statement["predicate"].get("revision").is_none());
        assert!(statement["predicate"].get("build").is_none());
        assert_eq!(
            statement["predicate"]["checksum"],
            json!({"sha512": "ab".repeat(64)})
        );

        let back = Claim::from_envelope(&sealed(&made, "box")).unwrap();
        assert_eq!(back, made);
        assert_eq!(back.kind, ClaimKind::Fetch);
        assert_eq!(back.subject, artifact);
        assert_eq!(back.build, None);
        assert_eq!(FetchBody::of(&back), Some(body));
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
    }

    /// A verdict, a review and a check are kinds that a policy requires and no
    /// claim is of: no predicate type reads as one, and timber signs none; and
    /// the type of every other kind reads as it alone
    /// (timber-signs-under-the-public-catalogue-of-claim-kinds).
    #[test]
    fn no_claim_is_of_a_kind_that_only_a_policy_names() {
        let source = Source::new(crate::Seam::Signer, "fake");
        for (kind, name) in [
            (ClaimKind::Verdict, "verdict"),
            (ClaimKind::Review, "review"),
            (ClaimKind::Check, "check"),
        ] {
            assert!(!ClaimKind::CLAIMED.contains(&kind));
            assert_eq!(serde_json::to_value(kind).unwrap(), json!(name));
            assert_eq!(catalogue::type_of(kind), None);
            let own = format!("{}{name}/v1", catalogue::OWN);
            assert_eq!(catalogue::kind_of(&own), None);
            let claim = Claim {
                kind,
                ..claim(None)
            };
            assert!(matches!(
                claim.signable(&source),
                Err(SeamError::Refused(_))
            ));
        }
        for kind in ClaimKind::CLAIMED {
            let predicate_type = catalogue::type_of(kind).unwrap();
            assert_eq!(catalogue::kind_of(&predicate_type), Some(kind));
        }
        assert_eq!(claim(None).signable(&source), Ok(()));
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
        let back = Claim::from_envelope(&sealed(&made, "runner")).unwrap();
        assert_eq!(TestResult::of(&back), Some(e2e.clone()));
        assert!(e2e.passed());
        for result in [TestOutcome::Warned, TestOutcome::Failed] {
            assert!(!TestResult {
                result,
                ..e2e.clone()
            }
            .passed());
        }
        crate::round_trip(e2e);
    }

    fn fetched() -> FetchBody {
        FetchBody {
            ecosystem: Ecosystem::new("npm"),
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
            upstream: Upstream::new("https://registry.example.com"),
            address: "https://registry.example.com/left-pad/-/left-pad-1.3.0.tgz".into(),
            checksum: Checksum::Sha512("ab".repeat(64)),
            fetched_at: 1_766_541_480,
        }
    }

    fn promoted() -> crate::Promotion {
        crate::Promotion {
            channel: crate::ChannelName::new("stable"),
            component: ComponentName::new("web"),
            to: crate::Moved {
                version: Version::new("1.4.0"),
                index: Digest::of(b"acme's index"),
            },
            from: None,
            predecessor: None,
            asker: crate::Asker::Person,
            cause: None,
            executor: None,
            policy: crate::Satisfied {
                revision: Revision::new("4f2a9c1"),
                claims: vec![],
            },
            at: 1_766_541_480,
        }
    }

    /// A claim of `kind` with every fact that its kind needs.
    fn whole(kind: ClaimKind) -> Claim {
        let (index, revision) = (Digest::of(b"acme's index"), Revision::new("4f2a9c1"));
        named(match kind {
            ClaimKind::Link => Link {
                index,
                revision,
                verdicts: vec![Digest::of(b"test passed")],
            }
            .claim(),
            ClaimKind::Fetch => fetched().claim(index),
            ClaimKind::Test => TestResult {
                result: TestOutcome::Passed,
                suite: None,
                installation: None,
            }
            .claim(index, revision, None),
            ClaimKind::PolicyChange => acme().claim(index, revision),
            ClaimKind::PolicyLanding => landed(None).claim(index, revision),
            ClaimKind::Promotion => promoted().claim(revision),
            kind => panic!("no reader of {kind} stands here"),
        })
    }

    /// Whether `claim` holds the facts of its kind, and those as it writes
    /// them.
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

    /// A claim with one member more reads as the same facts without it, and
    /// one that lacks a member its kind needs reads as none of its kind
    /// (a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know).
    #[test]
    fn claim_form_member_added_is_passed_over_and_one_missing_is_not() {
        for (kind, within, needed) in [
            (ClaimKind::Link, "", "materials"),
            (ClaimKind::Fetch, "", "checksum"),
            (ClaimKind::Test, "", "result"),
            (ClaimKind::PolicyChange, "", "roots"),
            (ClaimKind::PolicyLanding, "", "roots"),
            (ClaimKind::PolicyLanding, "/roots/0", "digest"),
            (ClaimKind::Promotion, "", "policy"),
            (ClaimKind::Promotion, "", "asker"),
            (ClaimKind::Promotion, "/to", "version"),
        ] {
            let made = whole(kind);
            let facts = read_as_its_kind(&made);
            assert!(facts.is_some(), "{kind}");

            let mut added = made.clone();
            added.body.pointer_mut(within).unwrap()["added_later"] = json!({ "says": "more" });
            assert_eq!(read_as_its_kind(&added), facts, "{kind}{within}");

            let mut missing = made;
            let members = missing.body.pointer_mut(within).unwrap();
            assert!(members.as_object_mut().unwrap().remove(needed).is_some());
            assert_eq!(read_as_its_kind(&missing), None, "{kind}{within}/{needed}");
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
    fn an_envelope_in_another_form_answers_no_claim() {
        let c = claim(None);
        let other_type = sealed(&c, "landing")
            .changed(|held| held.payload_type = "application/vnd.their-own+json".into());
        assert_eq!(Claim::from_envelope(&other_type), None);

        let mut statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        statement["predicateType"] = json!("https://example.org/their-run/v1");
        let holding =
            |payload: Vec<u8>| sealed(&c, "landing").changed(|held| held.payload = payload);
        let other_predicate = holding(serde_json::to_vec(&statement).unwrap());
        assert_eq!(Claim::from_envelope(&other_predicate), None);

        statement["predicateType"] = json!(catalogue::type_of(c.kind));
        statement["subject"] = json!([]);
        let no_subject = holding(serde_json::to_vec(&statement).unwrap());
        assert_eq!(Claim::from_envelope(&no_subject), None);

        let not_json = holding(b"not a statement".to_vec());
        assert_eq!(Claim::from_envelope(&not_json), None);
        assert_eq!(Claim::subjects(&not_json), []);
    }

    /// A reader asks about one digest, and finds it among the subjects.
    #[test]
    fn a_claim_of_two_subjects_is_about_each() {
        let c = claim(None);
        let (first, other) = (Digest::of(b"another file"), Digest::of(b"no subject"));
        let mut statement: Value = serde_json::from_slice(&c.payload()).unwrap();
        let named = |digest: &Digest| json!({"digest": {"sha256": digest.hex()}});
        statement["subject"] = json!([named(&first), named(&c.subject)]);
        let two = sealed(&c, "landing")
            .changed(|held| held.payload = serde_json::to_vec(&statement).unwrap());
        assert_eq!(Claim::on(&two, &c.subject), Some(c.clone()));
        let about = |claim: Option<Claim>| claim.unwrap().subject;
        assert_eq!(about(Claim::on(&two, &first)), first);
        assert_eq!(about(Claim::on(&two, &other)), first, "it is not about it");
        assert_eq!(about(Claim::from_envelope(&two)), first);
        assert_eq!(Claim::subjects(&two), [first, c.subject]);
    }
}
