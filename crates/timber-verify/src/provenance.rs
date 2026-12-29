//! The provenance claim a publish attaches to each artifact: what this
//! host observed of the build an output came from, and the landing's
//! verdicts naming that build, carried as the landing made them and where
//! they were found (timber-signs-only-what-its-own-party-observed,
//! every-claim-names-its-revision-and-its-build).

use base64::prelude::{Engine, BASE64_STANDARD};
use serde::{Deserialize, Serialize};
use timber_seams::catalogue::NOTES_BUILD;
use timber_seams::{
    BuildId, Check, Claim, ClaimKind, Digest, Ecosystem, EcosystemName, Envelope, Executor,
    Outcome, OutputName, Revision, Seam, SignerId, TestOutcome, Verdict, Version,
};

/// The body of a provenance claim: the output, what its projection made
/// of it, the build's outcome, what the output's file came from, and every
/// verdict of the landing naming the output's build identity
/// (timber-signs-only-what-its-own-party-observed,
/// every-claim-names-its-revision-and-its-build), and the executor that made
/// the claim (a-channels-policy-says-which-executors-it-trusts). `made_by`
/// and `executor` are each left out where there is none, so a provenance that
/// names none keeps its bytes. The repository and the component stand beside
/// these in the claim's body, at SLSA's paths, which [`Claim::names`] and
/// [`Claim::names_component`] read in either layout.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub output: OutputName,
    pub ecosystem: Ecosystem,
    pub name: EcosystemName,
    pub version: Version,
    pub outcome: Outcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_by: Option<MadeBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
/// landing commit names it by ([`crate::run::digest`]), and the file's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FromResult {
    pub result: Digest,
    pub file: Digest,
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
    #[serde(with = "timber_seams::envelope::inlined")]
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

    /// The provenance `claim` holds, in timber's layout or in SLSA's, or
    /// `None` for a claim of another kind or one whose body is not a
    /// provenance's, such as another builder's that names no output.
    pub fn of(claim: &Claim) -> Option<Provenance> {
        if claim.kind != ClaimKind::Provenance {
            return None;
        }
        if in_slsas_layout(claim) {
            let slsa: Slsa = serde_json::from_value(claim.body.clone()).ok()?;
            return slsa.provenance();
        }
        serde_json::from_value(claim.body.clone()).ok()
    }
}

/// Whether `claim`'s body is SLSA's layout: it names a build type, which
/// each provenance of SLSA's does and none of before does, though one of
/// before may name its policy in SLSA's member ([`policies`]). No other
/// member says so, since a signer may add any; and a claim under SLSA's type
/// that names no build type names no revision either, so it counts for none
/// ([`timber_seams::catalogue`]).
fn in_slsas_layout(claim: &Claim) -> bool {
    claim.body.pointer("/buildDefinition/buildType").is_some()
}

/// Whether `claim`, a provenance, is of the notes that timber rendered: of
/// timber's build type for them in SLSA's layout, whether or not it names
/// an invocation's id, or, in the form of before, naming no build. Another
/// builder's provenance is never one
/// (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub fn is_of_notes(claim: &Claim) -> bool {
    if claim.kind != ClaimKind::Provenance {
        return false;
    }
    if in_slsas_layout(claim) {
        return claim.body["buildDefinition"]["buildType"] == NOTES_BUILD;
    }
    claim.build.is_none()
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
    use timber_fakes::form::{sealed, Form};
    use timber_seams::{
        Address, Branch, ComponentName, NamedRepository, Origin, Sealed, Signature, IN_TOTO,
    };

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

    /// A verdict of the landing's own form, whose bytes the
    /// predicate below holds in base64.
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

    const PASSED: &str = r#"{"payload_type":"application/vnd.their-own+json","payload":[111,107],"signatures":[{"signer":"runner","keyid":"SHA256:runner","sig":[7,0,255]}]}"#;
    const FAILED: &str = r#"{"payload_type":"application/vnd.their-own+json","payload":[110,111],"signatures":[{"signer":"runner","keyid":"SHA256:runner","sig":[7,0,255]}]}"#;

    fn of_an_output() -> serde_json::Value {
        let entry = |check: &str, result: &str, written: &str| {
            serde_json::json!({
                "name": check,
                "digest": { "sha256": Digest::of(written.as_bytes()).hex() },
                "content": BASE64_STANDARD.encode(written),
                "mediaType": "application/vnd.timber.envelope.v1+json",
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

        // A member that timber does not know changes nothing.
        let mut later = of_an_output();
        later["buildDefinition"]["externalParameters"]["later"] = serde_json::json!(1);
        later["runDetails"]["byproducts"][0]["annotations"]["later"] = serde_json::json!("x");
        assert_eq!(Provenance::of(&slsa(&later)), Some(read));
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

    /// Each member that timber's own layout has and SLSA's has not, one of
    /// another name, and the values that a signer may give each.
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

    /// The notes' provenance is told by its build type, and in the form of
    /// before by its naming no build; another builder's is of no notes,
    /// though it names no invocation.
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

        // One of before that names its policy as SLSA does is still timber's.
        let policy = serde_json::json!({ "resolvedDependencies": [
            { "name": "source", "digest": { "gitCommit": COMMIT } },
            { "name": "policy", "digest": { "sha256": Digest::of(b"[acceptance]").hex() } },
        ] });
        let naming = |mut body: serde_json::Value, build: Option<&str>| {
            body["buildDefinition"] = policy.clone();
            Claim {
                build: build.map(BuildId::new),
                body,
                ..another.clone()
            }
        };
        assert!(is_of_notes(&naming(
            serde_json::json!({ "notes": { "component": "web" } }),
            None
        )));
        let output = serde_json::json!({
            "output": "web:package",
            "ecosystem": "npm",
            "name": "@acme/web",
            "version": "1.4.0",
            "outcome": "pass",
            "carried": [],
        });
        let output = naming(output, Some("b7e1"));
        assert!(!is_of_notes(&output));
        assert!(Provenance::of(&output).is_some());

        let before = |build: Option<&str>| Claim {
            build: build.map(BuildId::new),
            body: serde_json::json!({}),
            ..another.clone()
        };
        assert!(is_of_notes(&before(None)));
        assert!(!is_of_notes(&before(Some("b7e1"))));
        assert!(!is_of_notes(&Claim {
            kind: ClaimKind::Review,
            ..before(None)
        }));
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

    /// `provenance`'s claim, and the same read back from its envelope signed
    /// in `form`.
    fn signed_in(provenance: &Provenance, form: Form) -> (Claim, Claim) {
        let claim = provenance.claim(
            Digest::of(b"the site"),
            Revision::new(COMMIT),
            BuildId::new("b7e1"),
        );
        let read = Claim::from_envelope(&sealed(&claim, form, "studio")).expect("a claim");
        (claim, read)
    }

    /// The check that made an output, and the result and the file that a
    /// landing names for it, read alike from timber's layout and from
    /// SLSA's; a check with no result named is the check alone.
    #[test]
    fn a_provenance_reads_what_its_file_came_from_in_both_layouts() {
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
            for form in Form::ALL {
                let (claim, read) = signed_in(&provenance, form);
                assert_eq!(claim.body["made_by"], written);
                assert_eq!(
                    Provenance::of(&read).as_ref(),
                    Some(&provenance),
                    "{form:?}"
                );
            }
        }
    }

    fn shop(address: Option<&str>) -> Origin {
        Origin {
            address: address.and_then(Address::parse),
            branch: Some(Branch::new("main")),
        }
    }

    /// The address, the branch and the component that an output's build record
    /// and the notes' each name, read alike from timber's layout and from
    /// SLSA's, every other fact as it was.
    #[test]
    fn names_of_a_build_record_read_alike_in_both_layouts() {
        let provenance = made(None);
        let output = provenance.claim(
            Digest::of(b"the site"),
            Revision::new(COMMIT),
            BuildId::new("b7e1"),
        );
        let notes = Claim {
            build: None,
            body: serde_json::json!({ "notes": {
                "component": "web", "version": "0.2.0", "last": null, "commits": [COMMIT],
            } }),
            ..output.clone()
        };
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
                for form in Form::ALL {
                    let read = Claim::from_envelope(&sealed(&named, form, "studio")).unwrap();
                    assert_eq!(read.names(), names, "{form:?}");
                    assert_eq!(read.names_component(), Some(web.clone()), "{form:?}");
                    assert_eq!(read.revision, Revision::new(COMMIT));
                    assert_eq!(is_of_notes(&read), of_notes, "{form:?}");
                    assert_eq!(in_slsas_layout(&read), form == Form::Stays);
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
    }

    /// One made before the names says nothing of them in either layout.
    #[test]
    fn names_of_a_build_record_of_before_are_not_said() {
        for form in Form::ALL {
            let (_, read) = signed_in(&made(None), form);
            assert_eq!(read.names(), NamedRepository::NotSaid, "{form:?}");
            assert_eq!(read.names_component(), None, "{form:?}");
        }
    }

    /// A provenance that names none is written with no word of it, so one
    /// made before the member keeps its bytes.
    #[test]
    fn a_provenance_with_no_made_by_is_written_without_it() {
        for form in Form::ALL {
            let (claim, read) = signed_in(&made(None), form);
            assert_eq!(claim.body.get("made_by"), None, "{}", claim.body);
            assert_eq!(Provenance::of(&read), Some(made(None)), "{form:?}");
        }
    }

    /// The executor that a provenance states, read alike from timber's layout
    /// and from SLSA's, a member that timber does not know beside the two
    /// passed over.
    #[test]
    fn a_provenance_reads_its_executor_in_both_layouts() {
        for confined in [false, true] {
            let provenance = Provenance {
                executor: Some(Executor {
                    name: SignerId::new("studio"),
                    confined,
                }),
                ..made(None)
            };
            for form in Form::ALL {
                let (claim, mut read) = signed_in(&provenance, form);
                assert_eq!(
                    claim.body["executor"],
                    serde_json::json!({ "name": "studio", "confined": confined })
                );
                assert_eq!(
                    Provenance::of(&read).as_ref(),
                    Some(&provenance),
                    "{form:?}"
                );
                let stated = match form {
                    Form::Before => &mut read.body["executor"],
                    Form::Stays => &mut read.body["runDetails"]["builder"]["timber_executor"],
                };
                stated["later"] = serde_json::json!(1);
                assert_eq!(
                    Provenance::of(&read).as_ref(),
                    Some(&provenance),
                    "{form:?}"
                );
            }
        }
    }

    /// SLSA's layout has the statement in one place and by one name: a member
    /// `executor`, in the builder or among the internal parameters, states
    /// none.
    #[test]
    fn slsas_layout_states_the_executor_by_timbers_name_alone() {
        let stated = serde_json::json!({ "name": "studio", "confined": false });
        for at in ["/runDetails/builder", "/buildDefinition/internalParameters"] {
            let (_, mut read) = signed_in(&made(None), Form::Stays);
            read.body.pointer_mut(at).unwrap()["executor"] = stated.clone();
            assert_eq!(Provenance::of(&read), Some(made(None)), "{at}");
        }
    }

    /// One made before the statement reads as stating none, and is written
    /// again as it was.
    #[test]
    fn a_provenance_that_states_no_executor_keeps_its_bytes() {
        let (claim, read) = signed_in(&made(None), Form::Before);
        assert_eq!(claim.body.get("executor"), None, "{}", claim.body);
        let again = Provenance::of(&read).expect("a provenance");
        assert_eq!(again.executor, None);
        assert_eq!(signed_in(&again, Form::Before).0.payload(), claim.payload());
        let (_, stays) = signed_in(&made(None), Form::Stays);
        assert_eq!(Provenance::of(&stays), Some(made(None)));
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
                kind: ClaimKind::Acceptance,
                ..back
            };
            prop_assert_eq!(Provenance::of(&other), None);
        }
    }
}
