//! The type that a claim of each kind is signed under, and the layouts of
//! the public catalogue's kinds: SLSA's provenance and verification
//! summary, and in-toto's test result and link
//! (every-claim-takes-the-catalogued-kind-for-what-it-says).
//!
//! Each kind has one type and one layout. A claim of a catalogued kind holds
//! the catalogue's predicate, whole, as its body, and its revision and its
//! build are read out of that predicate; one that names no revision counts
//! for no version. A claim of timber's own kind has its facts directly in the
//! predicate, its revision and its repository among them ([`crate::naming`]).

use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::{
    utc, BuildId, Claim, ClaimKind, Digest, InstallationName, Link, Revision, Suite, TestOutcome,
    TestResult,
};

/// SLSA's provenance: where an artifact came from.
pub const PROVENANCE: &str = "https://slsa.dev/provenance/v1";
/// SLSA's verification summary: whether a second build gave the same digest.
pub const VERIFICATION_SUMMARY: &str = "https://slsa.dev/verification_summary/v1";
/// in-toto's test result: a test of a version, or a run of checks.
pub const TEST_RESULT: &str = "https://in-toto.io/attestation/test-result/v0.1";
/// in-toto's link: a publish's, to its landing.
pub const LINK: &str = "https://in-toto.io/attestation/link/v0.3";
/// What the type of each kind of timber's own begins with; the kind and
/// `/v1` follow.
pub const OWN: &str = "https://timber.dev/claim/";

/// The builder that a provenance of timber's names.
pub const PUBLISHER: &str = "https://timber.dev/publish/v1";
/// The build type of an output's provenance.
pub const OUTPUT_BUILD: &str = "https://timber.dev/build/output/v1";
/// The build type of the provenance of a version's notes.
pub const NOTES_BUILD: &str = "https://timber.dev/build/notes/v1";
/// What a rebuild was checked against, and the member of its verification
/// summary that holds its revision, its build and its repository.
pub const REBUILD: &str = "https://timber.dev/rebuild/v1";
/// The entry that names the commit that a claim was made for.
pub const SOURCE: &str = "source";
/// The step that a publish's link names.
pub const PUBLISH_STEP: &str = "publish";

/// The type of the catalogue that `kind` is signed under, none for a kind of
/// timber's own and for one that no claim is of.
pub(crate) fn catalogued(kind: ClaimKind) -> Option<&'static str> {
    match kind {
        ClaimKind::Provenance => Some(PROVENANCE),
        ClaimKind::Rebuild => Some(VERIFICATION_SUMMARY),
        ClaimKind::Test => Some(TEST_RESULT),
        ClaimKind::Link => Some(LINK),
        ClaimKind::Verdict
        | ClaimKind::Review
        | ClaimKind::Promotion
        | ClaimKind::LayoutPolicy
        | ClaimKind::Report
        | ClaimKind::PolicyChange
        | ClaimKind::Fetch
        | ClaimKind::PolicyLanding
        | ClaimKind::Check => None,
    }
}

/// The predicate type of `kind`: the catalogue's where it has the kind, else
/// timber's own; none for a kind that no claim is of
/// ([`ClaimKind::CLAIMED`]).
pub fn type_of(kind: ClaimKind) -> Option<String> {
    if !ClaimKind::CLAIMED.contains(&kind) {
        return None;
    }
    Some(match catalogued(kind) {
        Some(catalogued) => catalogued.into(),
        None => format!("{OWN}{}/v1", kind.name()),
    })
}

/// The kind that a statement of `predicate_type` is a claim of; none for a
/// type that is no claim of timber's.
pub(crate) fn kind_of(predicate_type: &str) -> Option<ClaimKind> {
    ClaimKind::CLAIMED
        .into_iter()
        .find(|kind| type_of(*kind).as_deref() == Some(predicate_type))
}

/// The revision and the build that `predicate`, a catalogued claim's of
/// `kind`, was made for, each none where it names none.
pub(crate) fn made_for(kind: ClaimKind, predicate: &Value) -> (Option<Revision>, Option<BuildId>) {
    let build = |named: &Value| text(named).map(BuildId::new);
    match kind {
        // SLSA requires the build type, and a record without one is no
        // build's.
        ClaimKind::Provenance if text(&predicate["buildDefinition"]["buildType"]).is_none() => {
            (None, None)
        }
        ClaimKind::Provenance => (
            commit(&predicate["buildDefinition"]["resolvedDependencies"]).map(|(_, at)| at),
            build(&predicate["runDetails"]["metadata"]["invocationId"]),
        ),
        ClaimKind::Link => (commit(&predicate["materials"]).map(|(_, at)| at), None),
        ClaimKind::Test => match commit(&predicate["configuration"]) {
            Some((entry, at)) => (
                Some(at),
                build(&predicate["configuration"][entry]["annotations"]["build"]),
            ),
            None => (None, None),
        },
        ClaimKind::Rebuild => (
            text(&predicate[REBUILD]["revision"]).map(Revision::new),
            build(&predicate[REBUILD]["build"]),
        ),
        _ => (None, None),
    }
}

fn text(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}

/// Which of `entries` names the commit that a claim was made for, and the
/// commit: the one entry with a `gitCommit`, or, of several, the one named
/// [`SOURCE`]; none where nothing tells one from the others.
fn commit(entries: &Value) -> Option<(usize, Revision)> {
    let holding: Vec<(usize, &str, bool)> = entries
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(at, entry)| {
            let commit = text(&entry["digest"]["gitCommit"])?;
            Some((at, commit, entry["name"] == SOURCE))
        })
        .collect();
    let sources: Vec<_> = holding.iter().filter(|(.., source)| *source).collect();
    let (at, commit, _) = match (holding.as_slice(), sources.as_slice()) {
        ([one], _) => one,
        (_, [one]) => one,
        _ => return None,
    };
    Some((*at, Revision::new(*commit)))
}

/// A descriptor of `revision`, under the name [`SOURCE`].
pub fn source(revision: &Revision) -> Value {
    json!({ "name": SOURCE, "digest": { "gitCommit": revision } })
}

/// `digest` as in-toto names one, its hex under its algorithm.
pub fn digest_set(digest: &Digest) -> Value {
    json!({ digest.algorithm(): digest.hex() })
}

/// The predicate of `link`: the step, the landed revision, and each verdict's
/// envelope in order, under a name of its own.
pub fn link(link: &Link) -> Value {
    let verdicts = link.verdicts.iter().enumerate().map(
        |(at, verdict)| json!({ "name": format!("verdict-{}", at + 1), "digest": digest_set(verdict) }),
    );
    json!({
        "name": PUBLISH_STEP,
        "materials": std::iter::once(source(&link.revision))
            .chain(verdicts)
            .collect::<Vec<_>>(),
    })
}

/// The digest of each verdict's envelope that `body` names, a link's: every
/// material but the one that names the revision, in order. None for a body
/// with no materials, a link of another step, and one with a material that
/// names no such digest.
pub(crate) fn linked(body: &Value) -> Option<Vec<Digest>> {
    let materials = body.get("materials")?;
    if body["name"] != PUBLISH_STEP {
        return None;
    }
    let landed = commit(materials).map(|(at, _)| at);
    materials
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(at, _)| Some(*at) != landed)
        .map(|(_, material)| {
            let hex = material["digest"]["sha256"].as_str()?;
            Digest::parse(&format!("sha256:{hex}")).ok()
        })
        .collect()
}

/// The predicate of `result`, a test at `revision`, and of `build` where it
/// has one.
pub fn test(result: &TestResult, revision: &Revision, build: Option<&BuildId>) -> Value {
    let named = [
        ("build", build.map(BuildId::as_str)),
        ("suite", result.suite.as_ref().map(Suite::as_str)),
        (
            "installation",
            result.installation.as_ref().map(InstallationName::as_str),
        ),
    ];
    let annotations: Map<String, Value> = named
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_string(), json!(value?))))
        .collect();
    let mut entry = source(revision);
    if !annotations.is_empty() {
        entry["annotations"] = Value::Object(annotations);
    }
    json!({ "result": result.result, "configuration": [entry] })
}

/// in-toto's Test Result, the one reader of it: what a test of a version, or
/// a run of checks, came to. A member that it does not know is passed over,
/// as in-toto asks.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tested {
    pub result: TestOutcome,
    pub configuration: Vec<Configured>,
    #[serde(default)]
    pub passed_tests: Vec<String>,
    #[serde(default)]
    pub warned_tests: Vec<String>,
    #[serde(default)]
    pub failed_tests: Vec<String>,
}

/// An entry of a Test Result's configuration: what was tested, or what ran
/// the test.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Configured {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub digest: Committed,
    #[serde(default)]
    pub annotations: Annotated,
}

/// The digest of a [`Configured`] entry that names a commit.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Committed {
    #[serde(default)]
    pub git_commit: Option<Revision>,
}

/// What timber reads of a [`Configured`] entry's annotations: a test's build,
/// suite and installation, and when a run ended.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Annotated {
    #[serde(default)]
    pub build: Option<BuildId>,
    #[serde(default)]
    pub suite: Option<Suite>,
    #[serde(default)]
    pub installation: Option<InstallationName>,
    #[serde(default)]
    pub at: Option<String>,
}

impl Tested {
    /// The one entry of its configuration named `name`; or how many there
    /// are.
    pub fn entry(&self, name: &str) -> Result<&Configured, usize> {
        let named = |entry: &&Configured| entry.name.as_deref() == Some(name);
        let mut entries = self.configuration.iter().filter(named);
        match (entries.next(), entries.count()) {
            (Some(one), 0) => Ok(one),
            (first, more) => Err(more + usize::from(first.is_some())),
        }
    }
}

/// The result that `body` holds, a test's: its suite and its installation as
/// the entry that names its revision is annotated. None for a result that is
/// not one of in-toto's words.
pub(crate) fn tested(body: &Value) -> Option<TestResult> {
    let tested: Tested = serde_json::from_value(body.clone()).ok()?;
    let annotated = commit(&body["configuration"])
        .and_then(|(at, _)| tested.configuration.get(at))
        .map(|entry| &entry.annotations);
    Some(TestResult {
        result: tested.result,
        suite: annotated.and_then(|a| a.suite.clone()),
        installation: annotated.and_then(|a| a.installation.clone()),
    })
}

/// A second build of an artifact, and what its digest came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rebuild {
    pub revision: Revision,
    pub build: Option<BuildId>,
    /// Whether the second build gave the artifact's digest.
    pub matched: bool,
    /// When the two were compared, in seconds since the Unix epoch.
    pub at: u64,
    /// The artifact's package URL.
    pub artifact: String,
    /// The envelope of each provenance that was rebuilt.
    pub provenances: Vec<Digest>,
}

/// The predicate of `rebuild` as SLSA's verification summary.
pub fn rebuild(rebuild: &Rebuild) -> Value {
    let (result, level) = if rebuild.matched {
        ("PASSED", "SLSA_BUILD_LEVEL_UNEVALUATED")
    } else {
        ("FAILED", "FAILED")
    };
    let mut made_for = json!({ "revision": rebuild.revision });
    if let Some(build) = &rebuild.build {
        made_for["build"] = json!(build);
    }
    json!({
        "verifier": { "id": REBUILD },
        "timeVerified": utc(rebuild.at),
        "resourceUri": rebuild.artifact,
        "policy": { "uri": REBUILD },
        "inputAttestations": rebuild
            .provenances
            .iter()
            .map(|provenance| json!({ "digest": digest_set(provenance) }))
            .collect::<Vec<_>>(),
        "verificationResult": result,
        "verifiedLevels": [level],
        REBUILD: made_for,
    })
}

/// Whether `claim` is a rebuild whose second build gave the artifact's
/// digest: where the summary passed the policy [`REBUILD`], since a summary
/// of another policy says nothing of a rebuild.
pub fn matched(claim: &Claim) -> bool {
    let body = &claim.body;
    claim.kind == ClaimKind::Rebuild
        && body["verificationResult"] == "PASSED"
        && body["policy"]["uri"] == REBUILD
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Envelope, Signature, SignerId, IN_TOTO};

    const COMMIT: &str = "4f2a9c1d5e6b7a8f9012345678901234567890ab";

    fn artifact() -> Digest {
        Digest::of(b"acme's artifact")
    }

    /// The claim of a statement written out in full: `predicate` under
    /// `predicate_type`, about the artifact.
    fn read(predicate_type: &str, predicate: &Value) -> Option<Claim> {
        let statement = json!({
            "_type": "https://in-toto.io/Statement/v1",
            "subject": [{ "name": "index", "digest": { "sha256": artifact().hex() } }],
            "predicateType": predicate_type,
            "predicate": predicate,
        });
        Claim::from_envelope(&Envelope::signed(
            IN_TOTO,
            serde_json::to_vec(&statement).unwrap(),
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1, 2, 3],
                material: None,
            },
        ))
    }

    fn sha256(of: &str) -> Value {
        json!({ "sha256": Digest::of(of.as_bytes()).hex() })
    }

    fn provenance() -> Value {
        json!({
            "buildDefinition": {
                "buildType": "https://timber.dev/build/output/v1",
                "externalParameters": { "output": "web:package" },
                "internalParameters": { "ecosystem": "npm", "name": "@acme/web", "version": "1.4.0" },
                "resolvedDependencies": [
                    { "name": "source", "digest": { "gitCommit": COMMIT } },
                ],
            },
            "runDetails": {
                "builder": { "id": "https://timber.dev/publish/v1" },
                "metadata": { "invocationId": "b7e1" },
            },
        })
    }

    fn landed() -> Value {
        json!({
            "name": "publish",
            "materials": [
                { "name": "source", "digest": { "gitCommit": COMMIT } },
                { "name": "verdict-1", "digest": sha256("test passed") },
                { "name": "verdict-2", "digest": sha256("e2e failed") },
            ],
        })
    }

    fn e2e() -> Value {
        json!({
            "result": "PASSED",
            "configuration": [{
                "name": "source",
                "digest": { "gitCommit": COMMIT },
                "annotations": { "build": "b7e1", "suite": "e2e", "installation": "staging" },
            }],
        })
    }

    fn summary() -> Value {
        json!({
            "verifier": { "id": "https://timber.dev/rebuild/v1" },
            "timeVerified": "2025-12-24T01:58:00Z",
            "resourceUri": "pkg:npm/%40acme/web@1.4.0",
            "policy": { "uri": "https://timber.dev/rebuild/v1" },
            "inputAttestations": [{ "digest": sha256("the provenance") }],
            "verificationResult": "PASSED",
            "verifiedLevels": ["SLSA_BUILD_LEVEL_UNEVALUATED"],
            "https://timber.dev/rebuild/v1": { "revision": COMMIT, "build": "b7e1" },
        })
    }

    /// Each catalogued kind reads under its type, about its digest, with
    /// the revision and the build that its predicate names, and its whole
    /// predicate as its body.
    #[test]
    fn claim_form_reads_each_catalogued_kind_by_its_type() {
        for (predicate_type, predicate, kind, build) in [
            (
                "https://slsa.dev/provenance/v1",
                provenance(),
                ClaimKind::Provenance,
                Some("b7e1"),
            ),
            (
                "https://slsa.dev/verification_summary/v1",
                summary(),
                ClaimKind::Rebuild,
                Some("b7e1"),
            ),
            (
                "https://in-toto.io/attestation/test-result/v0.1",
                e2e(),
                ClaimKind::Test,
                Some("b7e1"),
            ),
            (
                "https://in-toto.io/attestation/link/v0.3",
                landed(),
                ClaimKind::Link,
                None,
            ),
        ] {
            assert_eq!(
                read(predicate_type, &predicate),
                Some(Claim {
                    subject: artifact(),
                    kind,
                    revision: Revision::new(COMMIT),
                    build: build.map(BuildId::new),
                    body: predicate,
                })
            );
            assert_eq!(type_of(kind).as_deref(), Some(predicate_type));
        }
    }

    /// The constructor of each catalogued kind makes the catalogue's predicate
    /// as the claim's body, which is signed whole under the catalogue's type
    /// and reads back as made; a link's subject has the name that in-toto asks.
    #[test]
    fn names_lasting_catalogued_kinds_are_signed_in_the_catalogues_layout() {
        let link = Link {
            index: artifact(),
            revision: Revision::new(COMMIT),
            verdicts: vec![Digest::of(b"test passed"), Digest::of(b"e2e failed")],
        };
        let tested = TestResult {
            result: TestOutcome::Passed,
            suite: Some(Suite::new("e2e")),
            installation: Some(InstallationName::new("staging")),
        };
        let build = Some(BuildId::new("b7e1"));
        let made = |kind, body| Claim {
            subject: artifact(),
            kind,
            revision: Revision::new(COMMIT),
            build: build.clone(),
            body,
        };
        let digest = json!({ "sha256": artifact().hex() });
        for (claim, predicate_type, predicate, subject) in [
            (
                link.claim(),
                LINK,
                landed(),
                json!({ "name": "index", "digest": digest }),
            ),
            (
                tested.claim(artifact(), Revision::new(COMMIT), build.clone()),
                TEST_RESULT,
                e2e(),
                json!({ "digest": digest }),
            ),
            (
                made(ClaimKind::Provenance, provenance()),
                PROVENANCE,
                provenance(),
                json!({ "digest": digest }),
            ),
            (
                made(ClaimKind::Rebuild, summary()),
                VERIFICATION_SUMMARY,
                summary(),
                json!({ "digest": digest }),
            ),
        ] {
            let statement: Value = serde_json::from_slice(&claim.payload()).unwrap();
            assert_eq!(
                statement,
                json!({
                    "_type": "https://in-toto.io/Statement/v1",
                    "subject": [subject],
                    "predicateType": predicate_type,
                    "predicate": predicate,
                })
            );
            assert_eq!(read(predicate_type, &predicate), Some(claim));
        }
    }

    /// Each kind of timber's own reads under its type at `timber.dev`, its
    /// revision and its build beside its facts.
    #[test]
    fn claim_form_reads_each_kind_of_timbers_own_by_its_type() {
        let own = [
            ("promotion", ClaimKind::Promotion),
            ("report", ClaimKind::Report),
            ("layout_policy", ClaimKind::LayoutPolicy),
            ("policy_change", ClaimKind::PolicyChange),
            ("policy_landing", ClaimKind::PolicyLanding),
            ("fetch", ClaimKind::Fetch),
        ];
        let predicate = json!({ "repository": null, "revision": COMMIT, "build": "b7e1", "a": 1 });
        for (name, kind) in own {
            let claim = read(&format!("https://timber.dev/claim/{name}/v1"), &predicate)
                .unwrap_or_else(|| panic!("{name} reads"));
            assert_eq!(claim.kind, kind);
            assert_eq!(claim.revision, Revision::new(COMMIT));
            assert_eq!(claim.build, Some(BuildId::new("b7e1")));
            assert_eq!(claim.body, json!({ "repository": null, "a": 1 }));
        }
        // Four of the catalogue's are the rest.
        assert_eq!(own.len() + 4, ClaimKind::CLAIMED.len());
    }

    /// A type that timber does not sign is no claim of its.
    #[test]
    fn claim_form_reads_no_type_that_timber_does_not_sign() {
        let predicate = json!({ "repository": null, "revision": COMMIT });
        for predicate_type in [
            "https://timber.dev/claim/provenance/v1",
            "https://timber.dev/claim/verdict/v1",
            "https://timber.dev/claim/check/v1",
            "https://timber.dev/claim/promotion/v2",
            "https://timber.dev/claim/promotion",
            "https://example.com/claim/promotion/v1",
            "https://slsa.dev/provenance/v0.2",
            "https://in-toto.io/attestation/test-result/v0.2",
        ] {
            assert_eq!(read(predicate_type, &predicate), None, "{predicate_type}");
        }
    }

    /// The revision is the commit of the entry `source`, or of the one
    /// entry that holds a commit, and a claim that names none this way
    /// names no revision.
    #[test]
    fn claim_form_reads_the_revision_that_a_predicate_names() {
        let named = |dependencies: Value| {
            let mut predicate = provenance();
            predicate["buildDefinition"]["resolvedDependencies"] = dependencies;
            read(PROVENANCE, &predicate).unwrap().revision
        };
        let commit = |name: Option<&str>, commit: &str| {
            let mut entry = json!({ "digest": { "gitCommit": commit } });
            if let Some(name) = name {
                entry["name"] = json!(name);
            }
            entry
        };
        let policy = json!({ "name": "policy", "digest": sha256("[channels]") });
        let (this, none) = (Revision::new(COMMIT), Revision::new(""));

        assert_eq!(named(json!([commit(None, COMMIT)])), this);
        assert_eq!(named(json!([policy, commit(None, COMMIT)])), this);
        assert_eq!(
            named(json!([
                commit(None, "77b0e3d"),
                commit(Some("source"), COMMIT)
            ])),
            this
        );

        assert_eq!(
            named(json!([commit(None, "77b0e3d"), commit(None, COMMIT)])),
            none
        );
        assert_eq!(
            named(json!([
                commit(Some("source"), "77b0e3d"),
                commit(Some("source"), COMMIT)
            ])),
            none
        );
        assert_eq!(named(json!([policy])), none);
        assert_eq!(named(json!([])), none);
        assert_eq!(named(json!([commit(Some("source"), "")])), none);
        for predicate_type in [PROVENANCE, VERIFICATION_SUMMARY, TEST_RESULT, LINK] {
            for empty in [json!({}), json!([]), json!("text"), json!(null)] {
                let claim = read(predicate_type, &empty).unwrap();
                assert_eq!((claim.revision, claim.build), (none.clone(), None));
            }
        }
    }

    /// SLSA requires a build type: a provenance with none, or an empty one,
    /// names no revision and no build, so it counts for no version.
    #[test]
    fn claim_form_provenance_of_no_build_type_names_no_revision() {
        for without in [json!(null), json!(""), json!(1)] {
            let mut predicate = provenance();
            predicate["buildDefinition"]["buildType"] = without.clone();
            let claim = read(PROVENANCE, &predicate).unwrap();
            let none = (Revision::new(""), None);
            assert_eq!((claim.revision, claim.build), none, "{without}");
        }
    }

    #[test]
    fn claim_form_reads_a_publishs_link() {
        let claim = read(LINK, &landed()).unwrap();
        let read_as = Link {
            index: artifact(),
            revision: Revision::new(COMMIT),
            verdicts: vec![Digest::of(b"test passed"), Digest::of(b"e2e failed")],
        };
        assert_eq!(Link::of(&claim), Some(read_as.clone()));
        assert_eq!(link(&read_as), landed());

        let none = Link {
            verdicts: vec![],
            ..read_as
        };
        assert_eq!(Link::of(&read(LINK, &link(&none)).unwrap()), Some(none));
    }

    #[test]
    fn claim_form_reads_no_link_of_another_step_or_of_no_verdict() {
        let mut other = landed();
        other["name"] = json!("build");
        assert_eq!(Link::of(&read(LINK, &other).unwrap()), None);

        let mut no_digest = landed();
        no_digest["materials"][2]["digest"] = json!({ "sha1": "00" });
        assert_eq!(Link::of(&read(LINK, &no_digest).unwrap()), None);
    }

    #[test]
    fn claim_form_reads_a_test_with_its_suite_and_installation() {
        let result = TestResult::of(&read(TEST_RESULT, &e2e()).unwrap()).unwrap();
        assert!(result.passed());
        assert_eq!(result.suite, Some(Suite::new("e2e")));
        assert_eq!(result.installation, Some(InstallationName::new("staging")));
        let (revision, build) = (Revision::new(COMMIT), BuildId::new("b7e1"));
        assert_eq!(test(&result, &revision, Some(&build)), e2e());

        let warned = TestResult {
            result: TestOutcome::Warned,
            suite: None,
            installation: None,
        };
        let bare = test(&warned, &revision, None);
        assert_eq!(
            bare,
            json!({
                "result": "WARNED",
                "configuration": [{ "name": "source", "digest": { "gitCommit": COMMIT } }],
            })
        );
        let claim = read(TEST_RESULT, &bare).unwrap();
        assert_eq!((&claim.revision, &claim.build), (&revision, &None));
        assert_eq!(TestResult::of(&claim), Some(warned.clone()));
        assert!(!warned.passed());

        let mut other = e2e();
        other["result"] = json!("ok");
        assert_eq!(TestResult::of(&read(TEST_RESULT, &other).unwrap()), None);
    }

    /// A rebuild matched only where its summary passed the rebuild's own
    /// policy.
    #[test]
    fn claim_form_reads_a_rebuild_that_matched() {
        let of = |change: &dyn Fn(&mut Value)| {
            let mut predicate = summary();
            change(&mut predicate);
            matched(&read(VERIFICATION_SUMMARY, &predicate).unwrap())
        };
        assert!(of(&|_| ()));
        assert!(!of(&|p| p["verificationResult"] = json!("FAILED")));
        assert!(!of(
            &|p| p["policy"]["uri"] = json!("https://example.com/policy")
        ));
        assert!(!of(&|p| p["policy"] = json!({})));

        let made = Rebuild {
            revision: Revision::new(COMMIT),
            build: Some(BuildId::new("b7e1")),
            matched: true,
            at: 1_766_541_480,
            artifact: "pkg:npm/%40acme/web@1.4.0".into(),
            provenances: vec![Digest::of(b"the provenance")],
        };
        assert_eq!(rebuild(&made), summary());
        let not = rebuild(&Rebuild {
            matched: false,
            build: None,
            ..made
        });
        assert_eq!(not["verificationResult"], "FAILED");
        assert_eq!(not["verifiedLevels"], json!(["FAILED"]));
        let claim = read(VERIFICATION_SUMMARY, &not).unwrap();
        assert_eq!(claim.revision, Revision::new(COMMIT));
        assert_eq!(claim.build, None);
        assert!(!matched(&claim));
    }

    /// A summary that names another policy and no rebuild's member is no
    /// rebuild that matched.
    #[test]
    fn claim_form_reads_no_match_in_a_summary_of_another_policy() {
        let claim = read(
            VERIFICATION_SUMMARY,
            &json!({
                "policy": { "uri": "https://example.com/policy" },
                "verificationResult": "PASSED",
            }),
        )
        .unwrap();
        assert!(!matched(&claim));
        assert_eq!(claim.revision, Revision::new(""));
    }
}
