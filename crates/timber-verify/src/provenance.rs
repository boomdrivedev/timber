//! The provenance claim a publish attaches to each artifact: what this
//! host observed of the build an output came from, and the landing's
//! verdicts naming that build, carried as the landing made them and where
//! they were found (timber-signs-only-what-its-own-party-observed,
//! every-claim-names-its-revision-and-its-build).

use base64::prelude::{Engine, BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use timber_seams::catalogue::{self, NOTES_BUILD, OUTPUT_BUILD, PUBLISHER};
use timber_seams::{
    BuildId, Check, Claim, ClaimKind, ComponentName, Digest, Ecosystem, EcosystemName, Envelope,
    Executor, Outcome, OutputName, Revision, Seam, SignerId, TestOutcome, Verdict, Version,
};

/// The media type that a carried verdict's entry names its envelope by.
const ENVELOPE: &str = "application/vnd.dsse.envelope.v1+json";

/// What a provenance claim says: the output, what its projection made
/// of it, the build's outcome, what the output's file came from, and every
/// verdict of the landing naming the output's build identity
/// (timber-signs-only-what-its-own-party-observed,
/// every-claim-names-its-revision-and-its-build), and the executor that made
/// the claim (a-channels-policy-says-which-executors-it-trusts). It is signed
/// in SLSA's layout ([`Provenance::claim`]). The repository, the component and
/// the policy stand beside these in the claim's body, at SLSA's paths, which
/// [`Claim::names`], [`Claim::names_component`] and [`policies`] read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    pub output: OutputName,
    pub ecosystem: Ecosystem,
    pub name: EcosystemName,
    pub version: Version,
    pub outcome: Outcome,
    pub made_by: Option<MadeBy>,
    pub executor: Option<Executor>,
    pub carried: Vec<Carried>,
}

/// What an output's file came from: the check that made it, and, where the
/// landing commit names a signed result for that check, that result and the
/// file taken from it
/// (a-policys-move-counts-only-for-a-version-that-landed-on-its-branch).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeBy {
    pub check: Check,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<FromResult>,
}

/// The signed result that a file was taken from, by the digest that a
/// landing commit names it by, its envelope's, and the file's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FromResult {
    pub result: Digest,
    pub file: Digest,
}

/// Another party's verdict, carried inside this host's claim: where it
/// was found, the landing's reading of it, and its envelope byte for
/// byte, never decoded and never signed again
/// (timber-signs-only-what-its-own-party-observed).
#[derive(Clone, Debug, PartialEq, Eq)]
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
#[derive(Clone, Debug, PartialEq, Eq)]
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

    /// It as an entry of a provenance's byproducts, its envelope whole.
    fn byproduct(&self) -> Value {
        let result = match self.outcome {
            Outcome::Pass => TestOutcome::Passed,
            Outcome::Fail => TestOutcome::Failed,
        };
        json!({
            "name": self.check,
            "digest": catalogue::digest_set(&self.envelope.digest()),
            "content": self.envelope.to_string(),
            "mediaType": ENVELOPE,
            "annotations": {
                "build": self.build,
                "result": result,
                "signer": self.signer,
                "revision": self.found.revision,
                "found": self.found.at,
            },
        })
    }
}

/// What the provenance of a version's notes says: the component and the
/// version, the last release tag before it, none for a first version, each
/// commit that the notes were rendered from, and the executor that made the
/// claim (a-versions-notes-are-rendered-by-the-version-rules-tool).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notes {
    pub component: ComponentName,
    pub version: Version,
    pub last: Option<String>,
    pub commits: Vec<Revision>,
    pub executor: Option<Executor>,
}

impl Notes {
    /// The claim about `subject`, the notes' digest, made for `revision` with
    /// no build, in SLSA's layout
    /// (timbers-claims-move-to-the-catalogued-kinds).
    pub fn claim(&self, subject: Digest, revision: Revision) -> Claim {
        let mut internal = json!({ "version": self.version, "commits": self.commits });
        if let Some(last) = &self.last {
            internal["last"] = json!(last);
        }
        let body = json!({
            "buildDefinition": {
                "buildType": NOTES_BUILD,
                "externalParameters": { "component": self.component },
                "internalParameters": internal,
                "resolvedDependencies": [catalogue::source(&revision)],
            },
            "runDetails": { "builder": builder(self.executor.as_ref()) },
        });
        Claim {
            subject,
            kind: ClaimKind::Provenance,
            revision,
            build: None,
            body,
        }
    }
}

/// timber's publish as SLSA's builder, and `executor` as the one that ran it.
fn builder(executor: Option<&Executor>) -> Value {
    let mut builder = json!({ "id": PUBLISHER });
    if let Some(executor) = executor {
        builder["timber_executor"] = json!(executor);
    }
    builder
}

impl Provenance {
    /// The claim about `subject`, the artifact's digest, made for
    /// `revision` and for `build`, the build identity the output came
    /// from (every-claim-names-its-revision-and-its-build), in SLSA's layout
    /// (timbers-claims-move-to-the-catalogued-kinds). The layout has no place
    /// for the build's outcome: timber signs none of a build that did not
    /// pass.
    pub fn claim(&self, subject: Digest, revision: Revision, build: BuildId) -> Claim {
        let mut internal = json!({
            "ecosystem": self.ecosystem,
            "name": self.name,
            "version": self.version,
        });
        if let Some(made_by) = &self.made_by {
            internal["made_by"] = json!(made_by);
        }
        let mut details = json!({
            "builder": builder(self.executor.as_ref()),
            "metadata": { "invocationId": build },
        });
        if !self.carried.is_empty() {
            details["byproducts"] = self.carried.iter().map(Carried::byproduct).collect();
        }
        let body = json!({
            "buildDefinition": {
                "buildType": OUTPUT_BUILD,
                "externalParameters": { "output": self.output },
                "internalParameters": internal,
                "resolvedDependencies": [catalogue::source(&revision)],
            },
            "runDetails": details,
        });
        Claim {
            subject,
            kind: ClaimKind::Provenance,
            revision,
            build: Some(build),
            body,
        }
    }

    /// The provenance `claim` holds, or `None` for a claim of another kind or
    /// one whose body is not a provenance's, such as another builder's that
    /// names no output.
    pub fn of(claim: &Claim) -> Option<Provenance> {
        if claim.kind != ClaimKind::Provenance {
            return None;
        }
        let slsa: Slsa = serde_json::from_value(claim.body.clone()).ok()?;
        slsa.provenance()
    }
}

/// Whether `claim`, a provenance, is of the notes that timber rendered: of
/// timber's build type for them, whether or not it names an invocation's id.
/// Another builder's provenance is never one
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub fn is_of_notes(claim: &Claim) -> bool {
    claim.kind == ClaimKind::Provenance && claim.body["buildDefinition"]["buildType"] == NOTES_BUILD
}

/// What an output's provenance says in SLSA's layout.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Slsa {
    build_definition: Definition,
    run_details: Details,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Definition {
    external_parameters: External,
    internal_parameters: Internal,
}

#[derive(Deserialize)]
struct External {
    output: OutputName,
}

#[derive(Deserialize)]
struct Internal {
    ecosystem: Ecosystem,
    name: EcosystemName,
    version: Version,
    made_by: Option<MadeBy>,
}

#[derive(Deserialize)]
struct Details {
    #[serde(default)]
    builder: Builder,
    #[serde(default)]
    byproducts: Vec<Byproduct>,
}

/// Who ran the build. SLSA asks that a member of a vendor's own be named
/// `<vendor>_<fieldname>`, so the executor has timber's name before its own
/// here (timbers-claims-move-to-the-catalogued-kinds).
#[derive(Default, Deserialize)]
struct Builder {
    timber_executor: Option<Executor>,
}

/// A carried verdict: its check, its envelope's digest and bytes
/// in base64, and what the landing said of it.
#[derive(Deserialize)]
struct Byproduct {
    name: Check,
    digest: Sha256,
    content: String,
    annotations: Annotations,
}

#[derive(Deserialize)]
struct Sha256 {
    sha256: String,
}

#[derive(Deserialize)]
struct Annotations {
    build: BuildId,
    result: TestOutcome,
    signer: SignerId,
    revision: Revision,
    found: String,
}

impl Slsa {
    /// The provenance it is, whose build passed, since timber signs none of
    /// one that did not and the layout has no place for it; none where a
    /// byproduct is no verdict.
    fn provenance(self) -> Option<Provenance> {
        let Definition {
            external_parameters: External { output },
            internal_parameters:
                Internal {
                    ecosystem,
                    name,
                    version,
                    made_by,
                },
        } = self.build_definition;
        Some(Provenance {
            output,
            ecosystem,
            name,
            version,
            outcome: Outcome::Pass,
            made_by,
            executor: self.run_details.builder.timber_executor,
            carried: self
                .run_details
                .byproducts
                .into_iter()
                .map(Byproduct::carried)
                .collect::<Option<_>>()?,
        })
    }
}

impl Byproduct {
    /// The verdict it carries, its envelope as its maker made it; none
    /// where the envelope is not at the digest named, or where the result
    /// is neither passed nor failed.
    fn carried(self) -> Option<Carried> {
        let content = BASE64_STANDARD.decode(&self.content).ok()?;
        let envelope: Envelope = Envelope::read(&content).ok()?;
        let outcome = match self.annotations.result {
            TestOutcome::Passed => Outcome::Pass,
            TestOutcome::Failed => Outcome::Fail,
            TestOutcome::Warned => return None,
        };
        (envelope.digest().hex() == self.digest.sha256).then_some(Carried {
            found: Found {
                seam: Seam::Landing,
                revision: self.annotations.revision,
                at: self.annotations.found,
            },
            check: self.name,
            build: self.annotations.build,
            outcome,
            signer: self.annotations.signer,
            envelope,
        })
    }
}

/// The name of the entry of SLSA's `resolvedDependencies` by which a
/// provenance names the policy its publish was judged by.
const POLICY: &str = "policy";

/// `claim`, a provenance in SLSA's layout, naming `policy`, the digest of the
/// policy file that its publish read its declarations from
/// (each-check-of-a-move-works-out-the-acceptance).
pub fn judged_by(mut claim: Claim, policy: &Digest) -> Claim {
    if let Some(entries) = claim.body["buildDefinition"]["resolvedDependencies"].as_array_mut() {
        entries.push(json!({ "name": POLICY, "digest": catalogue::digest_set(policy) }));
    }
    claim
}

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
    use timber_fakes::form::sealed;
    use timber_seams::{
        Address, Branch, ComponentName, NamedRepository, Origin, Sealed, Signature, IN_TOTO,
    };

    use super::*;

    /// Each entry `policy` is read by its SHA-256 digest, one with none or
    /// one that is no digest said as none, and every other entry passed
    /// over; a body of no build names none.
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

    const COMMIT: &str = "4f2a9c1d5e6b7a8f9012345678901234567890ab";

    /// The claim of `predicate`, written out in full under SLSA's type.
    fn slsa(predicate: &serde_json::Value) -> Claim {
        let statement = serde_json::json!({
            "_type": "https://in-toto.io/Statement/v1",
            "subject": [{ "digest": { "sha256": Digest::of(b"an artifact").hex() } }],
            "predicateType": "https://slsa.dev/provenance/v1",
            "predicate": predicate,
        });
        let envelope = Envelope::signed(
            IN_TOTO,
            serde_json::to_vec(&statement).unwrap(),
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1, 2, 3],
                material: None,
            },
        );
        Claim::from_envelope(&envelope).expect("a provenance's claim")
    }

    /// A verdict that another party signed, whose bytes the predicate below
    /// holds in base64.
    fn theirs(words: &str) -> Envelope {
        Envelope::of(Sealed {
            payload_type: "application/vnd.their-own+json".into(),
            payload: words.as_bytes().to_vec(),
            signatures: vec![Signature {
                signer: SignerId::new("runner"),
                keyid: "SHA256:runner".into(),
                sig: vec![7, 0, 255],
                material: None,
            }],
        })
    }

    const PASSED: &str = r#"{"payload":"b2s=","payloadType":"application/vnd.their-own+json","signatures":[{"keyid":"SHA256:runner","sig":"BwD/","signer":"runner"}]}"#;
    const FAILED: &str = r#"{"payload":"bm8=","payloadType":"application/vnd.their-own+json","signatures":[{"keyid":"SHA256:runner","sig":"BwD/","signer":"runner"}]}"#;

    /// The predicate of an output's build record, whole.
    fn of_an_output() -> serde_json::Value {
        let entry = |check: &str, result: &str, written: &str| {
            serde_json::json!({
                "name": check,
                "digest": { "sha256": Digest::of(written.as_bytes()).hex() },
                "content": BASE64_STANDARD.encode(written),
                "mediaType": "application/vnd.dsse.envelope.v1+json",
                "annotations": {
                    "build": "b7e1",
                    "result": result,
                    "signer": "landing",
                    "revision": COMMIT,
                    "found": format!("origin refs/runs/box:c0ffee/{check}.json"),
                },
            })
        };
        serde_json::json!({
            "buildDefinition": {
                "buildType": "https://timber.dev/build/output/v1",
                "externalParameters": { "output": "web:package" },
                "internalParameters": {
                    "ecosystem": "npm",
                    "name": "@acme/web",
                    "version": "1.4.0",
                },
                "resolvedDependencies": [
                    { "name": "source", "digest": { "gitCommit": COMMIT } },
                ],
            },
            "runDetails": {
                "builder": { "id": "https://timber.dev/publish/v1" },
                "metadata": { "invocationId": "b7e1" },
                "byproducts": [
                    entry("test", "PASSED", PASSED),
                    entry("e2e", "FAILED", FAILED),
                ],
            },
        })
    }

    /// An output's provenance reads from SLSA's layout, with each verdict
    /// it carries, its envelope byte for byte at the digest named.
    #[test]
    fn claim_form_reads_an_outputs_provenance_with_each_verdict() {
        let claim = slsa(&of_an_output());
        assert_eq!(claim.revision, Revision::new(COMMIT));
        assert_eq!(claim.build, Some(BuildId::new("b7e1")));
        assert!(!is_of_notes(&claim));
        let carried = |check: &str, pass: bool, envelope: Envelope| Carried {
            found: Found {
                seam: Seam::Landing,
                revision: Revision::new(COMMIT),
                at: format!("origin refs/runs/box:c0ffee/{check}.json"),
            },
            check: Check::new(check),
            build: BuildId::new("b7e1"),
            outcome: outcome(pass),
            signer: SignerId::new("landing"),
            envelope,
        };
        let read = Provenance::of(&claim).expect("a provenance");
        assert_eq!(
            read,
            Provenance {
                output: OutputName::new("web:package"),
                ecosystem: Ecosystem::new("npm"),
                name: EcosystemName::new("@acme/web"),
                version: Version::new("1.4.0"),
                outcome: Outcome::Pass,
                made_by: None,
                executor: None,
                carried: vec![
                    carried("test", true, theirs("ok")),
                    carried("e2e", false, theirs("no")),
                ],
            }
        );
        for (carried, written) in read.carried.iter().zip([PASSED, FAILED]) {
            assert_eq!(carried.envelope.written(), written.as_bytes());
        }

        // timber signs the same, member for member.
        let signed = read.claim(
            claim.subject.clone(),
            claim.revision.clone(),
            BuildId::new("b7e1"),
        );
        assert_eq!(signed.body, of_an_output());
        assert_eq!(signed, claim);

        // A member that timber does not know changes nothing.
        let mut later = of_an_output();
        later["buildDefinition"]["externalParameters"]["later"] = serde_json::json!(1);
        later["runDetails"]["byproducts"][0]["annotations"]["later"] = serde_json::json!("x");
        assert_eq!(Provenance::of(&slsa(&later)), Some(read));
    }

    fn of_the_notes(last: Option<&str>) -> Notes {
        Notes {
            component: ComponentName::new("web"),
            version: Version::new("1.4.0"),
            last: last.map(str::to_string),
            commits: vec![Revision::new(COMMIT)],
            executor: None,
        }
    }

    /// The notes' build record, whole: their build type, the commits that they
    /// were rendered from, the last release where there was one, and no
    /// invocation.
    #[test]
    fn names_lasting_notes_are_signed_in_slsas_layout() {
        let claim = |notes: Notes| notes.claim(Digest::of(b"the notes"), Revision::new(COMMIT));
        let first = claim(of_the_notes(None));
        let mut whole = serde_json::json!({
            "buildDefinition": {
                "buildType": "https://timber.dev/build/notes/v1",
                "externalParameters": { "component": "web" },
                "internalParameters": { "version": "1.4.0", "commits": [COMMIT] },
                "resolvedDependencies": [{ "name": "source", "digest": { "gitCommit": COMMIT } }],
            },
            "runDetails": { "builder": { "id": "https://timber.dev/publish/v1" } },
        });
        assert_eq!(first.body, whole);
        assert_eq!(first.build, None);
        assert_eq!(
            catalogue::type_of(first.kind).as_deref(),
            Some("https://slsa.dev/provenance/v1")
        );
        assert!(is_of_notes(&first));

        whole["buildDefinition"]["internalParameters"]["last"] = serde_json::json!("web-v1.3.0");
        whole["runDetails"]["builder"]["timber_executor"] =
            serde_json::json!({ "name": "studio", "confined": false });
        let next = claim(Notes {
            executor: Some(Executor {
                name: SignerId::new("studio"),
                confined: false,
            }),
            ..of_the_notes(Some("web-v1.3.0"))
        });
        assert_eq!(next.body, whole);
    }

    /// An output's build record and the notes' each name the policy that judged
    /// their version, after the source, which stays the claim's revision.
    #[test]
    fn names_lasting_policy_is_an_entry_after_the_source() {
        let file = Digest::of(b"[acceptance]");
        let subject = Digest::of(b"an artifact");
        let output = made(None).claim(subject.clone(), Revision::new(COMMIT), BuildId::new("b7e1"));
        let notes = of_the_notes(None).claim(subject, Revision::new(COMMIT));
        for claim in [output, notes] {
            assert_eq!(policies(&claim), []);
            let named = judged_by(claim, &file);
            let read = Claim::from_envelope(&sealed(&named, "studio")).unwrap();
            assert_eq!(read, named);
            assert_eq!(read.revision, Revision::new(COMMIT));
            assert_eq!(policies(&read), [Some(file.clone())]);
            assert_eq!(
                read.body["buildDefinition"]["resolvedDependencies"][1],
                serde_json::json!({ "name": "policy", "digest": { "sha256": file.hex() } })
            );
        }
    }

    /// Another builder's provenance, which names no invocation.
    fn another_builders() -> serde_json::Value {
        serde_json::json!({
            "buildDefinition": {
                "buildType": "https://example.com/build/v1",
                "externalParameters": { "target": "all" },
                "resolvedDependencies": [{ "digest": { "gitCommit": COMMIT } }],
            },
            "runDetails": { "builder": { "id": "https://example.com/builder" } },
        })
    }

    /// Members that SLSA's layout has not, and the values that a signer may
    /// give each.
    fn added() -> [(&'static str, serde_json::Value); 5] {
        [
            ("output", serde_json::json!("dist/app")),
            ("output", serde_json::json!({ "path": "dist/app" })),
            ("notes", serde_json::json!({ "text": "hi" })),
            ("notes", serde_json::json!("hi")),
            ("added_later", serde_json::json!({})),
        ]
    }

    /// Another builder's provenance is of no notes, whatever member its
    /// signer adds at the predicate's top.
    #[test]
    fn claim_form_added_member_makes_no_notes_of_another_builders() {
        let read_as_notes: Vec<_> = added()
            .into_iter()
            .filter(|(name, value)| {
                let mut predicate = another_builders();
                predicate[name] = value.clone();
                is_of_notes(&slsa(&predicate))
            })
            .collect();
        assert_eq!(read_as_notes, []);
    }

    /// An output's provenance in SLSA's layout reads the same, whatever
    /// member is added at the predicate's top.
    #[test]
    fn claim_form_added_member_leaves_an_outputs_provenance_as_it_was() {
        let as_signed = Provenance::of(&slsa(&of_an_output()));
        assert!(as_signed.is_some());
        let changed: Vec<_> = added()
            .into_iter()
            .filter(|(name, value)| {
                let mut predicate = of_an_output();
                predicate[name] = value.clone();
                let claim = slsa(&predicate);
                Provenance::of(&claim) != as_signed || is_of_notes(&claim)
            })
            .collect();
        assert_eq!(changed, []);
    }

    /// An envelope that is not at the digest its entry names is no verdict,
    /// so its provenance reads as none.
    #[test]
    fn claim_form_reads_no_verdict_at_another_digest() {
        let mut other = of_an_output();
        other["runDetails"]["byproducts"][0]["content"] =
            serde_json::json!(BASE64_STANDARD.encode(FAILED));
        assert_eq!(Provenance::of(&slsa(&other)), None);
    }

    /// The notes' provenance is told by its build type; another builder's is
    /// of no notes, though it names no invocation.
    #[test]
    fn claim_form_tells_the_notes_from_another_builders_provenance() {
        let source = serde_json::json!([{ "name": "source", "digest": { "gitCommit": COMMIT } }]);
        let notes = slsa(&serde_json::json!({
            "buildDefinition": {
                "buildType": "https://timber.dev/build/notes/v1",
                "externalParameters": { "component": "web" },
                "internalParameters": {
                    "version": "1.4.0",
                    "last": "web-v1.3.0",
                    "commits": [COMMIT],
                },
                "resolvedDependencies": source,
            },
            "runDetails": { "builder": { "id": "https://timber.dev/publish/v1" } },
        }));
        assert!(is_of_notes(&notes));
        assert_eq!(notes.build, None);
        assert_eq!(notes.revision, Revision::new(COMMIT));
        assert_eq!(Provenance::of(&notes), None);

        let another = slsa(&another_builders());
        assert_eq!(another.revision, Revision::new(COMMIT));
        assert_eq!(another.build, None);
        assert_eq!(Provenance::of(&another), None);
        assert!(!is_of_notes(&another));
    }

    /// A provenance that carries no verdict, its file made by `made_by`.
    fn made(made_by: Option<MadeBy>) -> Provenance {
        Provenance {
            output: OutputName::new("site"),
            ecosystem: Ecosystem::new("generic"),
            name: EcosystemName::new("site"),
            version: Version::new("0.2.0"),
            outcome: Outcome::Pass,
            made_by,
            executor: None,
            carried: vec![],
        }
    }

    /// `provenance`'s claim, and the same read back from its envelope.
    fn signed(provenance: &Provenance) -> (Claim, Claim) {
        let claim = provenance.claim(
            Digest::of(b"the site"),
            Revision::new(COMMIT),
            BuildId::new("b7e1"),
        );
        let read = Claim::from_envelope(&sealed(&claim, "studio")).expect("a claim");
        (claim, read)
    }

    /// The check that made an output, and the result and the file that a
    /// landing names for it, read back as signed; a check with no result named
    /// is the check alone.
    #[test]
    fn a_provenance_reads_what_its_file_came_from() {
        let (result, file) = (Digest::of(b"a signed result"), Digest::of(b"the archive"));
        let check = Check::new("site:release");
        for (from, written) in [
            (
                Some(FromResult {
                    result: result.clone(),
                    file: file.clone(),
                }),
                serde_json::json!({
                    "check": "site:release",
                    "from": { "result": result, "file": file },
                }),
            ),
            (None, serde_json::json!({ "check": "site:release" })),
        ] {
            let provenance = made(Some(MadeBy {
                check: check.clone(),
                from,
            }));
            let (claim, read) = signed(&provenance);
            let definition = &claim.body["buildDefinition"];
            assert_eq!(definition["internalParameters"]["made_by"], written);
            assert_eq!(Provenance::of(&read), Some(provenance));
        }
    }

    fn shop(address: Option<&str>) -> Origin {
        Origin {
            address: address.and_then(Address::parse),
            branch: Some(Branch::new("main")),
        }
    }

    /// The address, the branch and the component that an output's build record
    /// and the notes' each name read back, every other fact as it was.
    #[test]
    fn names_of_a_build_record_read_back() {
        let provenance = made(None);
        let output = provenance.claim(
            Digest::of(b"the site"),
            Revision::new(COMMIT),
            BuildId::new("b7e1"),
        );
        let notes = of_the_notes(None).claim(output.subject.clone(), Revision::new(COMMIT));
        let web = ComponentName::new("web");
        let shop_at = "https://github.com/acme/shop";
        for (claim, of_notes) in [(output, false), (notes, true)] {
            for (origin, names) in [
                (
                    shop(Some(shop_at)),
                    NamedRepository::At(Address::parse(shop_at).unwrap()),
                ),
                (shop(None), NamedRepository::NoAddress),
            ] {
                let named = claim.clone().naming(&origin, Some(&web));
                let read = Claim::from_envelope(&sealed(&named, "studio")).unwrap();
                assert_eq!(read.names(), names);
                assert_eq!(read.names_component(), Some(web.clone()));
                assert_eq!(read.revision, Revision::new(COMMIT));
                assert_eq!(is_of_notes(&read), of_notes);
                assert_eq!(
                    Provenance::of(&read),
                    (!of_notes).then(|| provenance.clone())
                );
                let source = &read.body["buildDefinition"]["resolvedDependencies"][0];
                let uri = origin
                    .address
                    .as_ref()
                    .map(|_| format!("git+{shop_at}@refs/heads/main"));
                assert_eq!(
                    source.get("uri").cloned(),
                    uri.map(|u| serde_json::json!(u))
                );
            }
        }
    }

    /// A provenance that names no check that made its file is written with no
    /// word of it.
    #[test]
    fn a_provenance_with_no_made_by_is_written_without_it() {
        let (claim, read) = signed(&made(None));
        let internal = &claim.body["buildDefinition"]["internalParameters"];
        assert_eq!(internal.get("made_by"), None, "{}", claim.body);
        assert_eq!(Provenance::of(&read), Some(made(None)));
    }

    /// The executor that a provenance states, read back as signed, a member
    /// that timber does not know beside its two passed over.
    #[test]
    fn a_provenance_reads_its_executor() {
        for confined in [false, true] {
            let provenance = Provenance {
                executor: Some(Executor {
                    name: SignerId::new("studio"),
                    confined,
                }),
                ..made(None)
            };
            let (claim, mut read) = signed(&provenance);
            assert_eq!(
                claim.body["runDetails"]["builder"]["timber_executor"],
                serde_json::json!({ "name": "studio", "confined": confined })
            );
            assert_eq!(Provenance::of(&read).as_ref(), Some(&provenance));
            read.body["runDetails"]["builder"]["timber_executor"]["later"] = serde_json::json!(1);
            assert_eq!(Provenance::of(&read), Some(provenance));
        }
    }

    /// SLSA's layout has the statement in one place and by one name: a member
    /// `executor`, in the builder or among the internal parameters, states
    /// none.
    #[test]
    fn slsas_layout_states_the_executor_by_timbers_name_alone() {
        let stated = serde_json::json!({ "name": "studio", "confined": false });
        for at in ["/runDetails/builder", "/buildDefinition/internalParameters"] {
            let (_, mut read) = signed(&made(None));
            read.body.pointer_mut(at).unwrap()["executor"] = stated.clone();
            assert_eq!(Provenance::of(&read), Some(made(None)), "{at}");
        }
    }

    /// A provenance that states no executor is written with no word of it.
    #[test]
    fn a_provenance_that_states_no_executor_is_written_without_it() {
        let (_, read) = signed(&made(None));
        assert!(!read.body.to_string().contains("executor"));
        assert_eq!(Provenance::of(&read), Some(made(None)));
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
                        envelope: Envelope::of(Sealed {
                            payload_type,
                            payload,
                            signatures,
                        }),
                        found,
                        files: Vec::new(),
                        replays: Vec::new(),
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
        /// revision, build and list of verdicts of any form, the
        /// claim names its subject, revision and build, reads back whole
        /// from its envelope, and carries each verdict's envelope at the
        /// same digest with where the landing found it; a claim of another
        /// kind holds no provenance.
        #[test]
        fn a_provenance_reads_back_from_its_envelope_carrying_each_verdict_byte_for_byte(
            verdicts in prop::collection::vec(verdict(), 0..3),
            output in "[a-z][a-z-]{0,8}",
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
                outcome: Outcome::Pass,
                made_by: None,
                executor: None,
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
                kind: ClaimKind::Test,
                ..back
            };
            prop_assert_eq!(Provenance::of(&other), None);
        }
    }
}
