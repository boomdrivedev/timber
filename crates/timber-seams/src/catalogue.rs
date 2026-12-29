//! The types that a claim of each kind is signed under, and the layouts of
//! the public catalogue's kinds: SLSA's provenance and verification
//! summary, and in-toto's test result and link
//! (every-claim-takes-the-catalogued-kind-for-what-it-says).
//!
//! A claim of a catalogued kind holds the catalogue's predicate, whole, as
//! its body. Its revision and its build are read out of that predicate, and
//! each reader takes the catalogue's layout or timber's own of before. A
//! member that the catalogue's layout has and timber's never had tells which
//! of the two a body is. A catalogued claim that leaves that member out
//! names no revision, so it counts for no version.
//!
//! timber signs each catalogued kind so, through the constructors here, which
//! stand beside the readers that they are held to. A kind of timber's own that
//! names its repository is signed under [`OWN`], `/v2` ([`crate::naming`]).
//! timber signs nothing under the type of before
//! ([`ClaimKind::predicate_type`]), and a claim of before keeps it.

use serde_json::{json, Map, Value};

use crate::{
    naming, utc, BuildId, Claim, ClaimKind, Digest, InstallationName, Link, Revision, Suite,
    TestOutcome, TestResult, PREDICATES,
};

/// SLSA's provenance: where an artifact came from.
pub const PROVENANCE: &str = "https://slsa.dev/provenance/v1";
/// SLSA's verification summary: whether a second build gave the same digest.
pub const VERIFICATION_SUMMARY: &str = "https://slsa.dev/verification_summary/v1";
/// in-toto's test result.
pub const TEST_RESULT: &str = "https://in-toto.io/attestation/test-result/v0.1";
/// in-toto's link: a publish's, to its landing.
pub const LINK: &str = "https://in-toto.io/attestation/link/v0.3";
/// What the type of each kind of timber's own begins with; the kind follows,
/// and `/v2` for a claim that names its repository or says that it has none,
/// else `/v1`.
pub const OWN: &str = "https://timber.dev/claim/";

/// The builder that a provenance of timber's names.
pub const PUBLISHER: &str = "https://timber.dev/publish/v1";
/// The build type of an output's provenance.
pub const OUTPUT_BUILD: &str = "https://timber.dev/build/output/v1";
/// The build type of the provenance of a version's notes.
pub const NOTES_BUILD: &str = "https://timber.dev/build/notes/v1";
/// What a rebuild was checked against, and the member of its verification
/// summary that holds its revision and its build.
pub const REBUILD: &str = "https://timber.dev/rebuild/v1";
/// The entry that names the commit that a claim was made for.
pub const SOURCE: &str = "source";
/// The step that a publish's link names.
pub const PUBLISH_STEP: &str = "publish";

/// Where a claim's revision, build and body stand in its predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    /// timber's own: `{ revision, build, body }`, whose body holds the names
    /// of its repository where it is `named`.
    Own { named: bool },
    /// A catalogued kind's, whose whole predicate is the body.
    Catalogued,
}

/// The type of the catalogue that `kind` is signed under, none for a kind of
/// timber's own.
fn catalogued(kind: ClaimKind) -> Option<&'static str> {
    match kind {
        ClaimKind::Provenance => Some(PROVENANCE),
        ClaimKind::Rebuild => Some(VERIFICATION_SUMMARY),
        ClaimKind::Test => Some(TEST_RESULT),
        ClaimKind::Link => Some(LINK),
        ClaimKind::Verdict
        | ClaimKind::Review
        | ClaimKind::Acceptance
        | ClaimKind::Promotion
        | ClaimKind::Carried
        | ClaimKind::LayoutPolicy
        | ClaimKind::Report
        | ClaimKind::PolicyChange
        | ClaimKind::Fetch
        | ClaimKind::PolicyLanding
        | ClaimKind::Check => None,
    }
}

/// The type of the catalogue that a claim of `kind` with `body` is signed
/// under: the kind's, where the body is the catalogue's predicate, and none for
/// one of before or of timber's own. A body of before keeps its form, though it
/// may hold a member of the catalogue's.
pub(crate) fn laid_out(kind: ClaimKind, body: &Value) -> Option<&'static str> {
    let is = match kind {
        ClaimKind::Provenance => text(&body["buildDefinition"]["buildType"]).is_some(),
        ClaimKind::Link => body.get("materials").is_some() && body.get("landing").is_none(),
        ClaimKind::Test => is_test_result(body),
        ClaimKind::Rebuild => is_summary(body),
        _ => false,
    };
    catalogued(kind).filter(|_| is)
}

/// The type that stays of `kind`: the catalogue's where it has the kind,
/// else timber's own; none for an acceptance, which is read only as it was
/// signed before, and none for a check, which no claim is of.
pub fn type_that_stays(kind: ClaimKind) -> Option<String> {
    match (kind, catalogued(kind)) {
        (ClaimKind::Acceptance | ClaimKind::Check, _) => None,
        (_, Some(catalogued)) => Some(catalogued.into()),
        (_, None) => Some(format!("{OWN}{}/v1", kind.name())),
    }
}

/// The type that a claim of `kind`, one of timber's own, is signed under once
/// it names its repository or says that it has none.
pub(crate) fn named_type(kind: ClaimKind) -> String {
    format!("{OWN}{}/v2", kind.name())
}

/// The kind that a statement of `predicate_type` is a claim of, and where
/// its facts stand; none for a type that is no claim of timber's.
pub(crate) fn kind_of(predicate_type: &str) -> Option<(ClaimKind, Layout)> {
    let before = predicate_type
        .strip_prefix(PREDICATES)
        .and_then(|rest| rest.strip_suffix("/v1"));
    ClaimKind::CLAIMED.into_iter().find_map(|kind| {
        if before == Some(kind.name()) {
            return Some((kind, Layout::Own { named: false }));
        }
        if naming::is_own(kind) && named_type(kind) == predicate_type {
            return Some((kind, Layout::Own { named: true }));
        }
        if type_that_stays(kind).as_deref() != Some(predicate_type) {
            return None;
        }
        let layout = match catalogued(kind) {
            Some(_) => Layout::Catalogued,
            None => Layout::Own { named: false },
        };
        Some((kind, layout))
    })
}

/// The revision and the build that `predicate`, a catalogued claim's of
/// `kind`, was made for, each none where it names none.
pub(crate) fn made_for(kind: ClaimKind, predicate: &Value) -> (Option<Revision>, Option<BuildId>) {
    let build = |named: &Value| text(named).map(BuildId::new);
    match kind {
        // SLSA requires the build type, and it tells the layout from timber's.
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

/// The predicate of `link` in in-toto's layout: the step, the landed
/// revision, and each verdict's envelope in order, under a name of its own.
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

/// The digest of each verdict's envelope that `body` names, a link's in
/// in-toto's layout: every material but the one that names the revision,
/// in order. None for a body of another layout, a link of another step,
/// and one with a material that names no such digest.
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

/// The predicate of `result` in in-toto's layout, a test at `revision`, and
/// of `build` where it has one.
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

/// Whether `body` is a test's in in-toto's layout, which a claim of before
/// never is.
pub(crate) fn is_test_result(body: &Value) -> bool {
    body.get("configuration").is_some()
}

/// The result that `body` holds, a test's in in-toto's layout: its suite
/// and installation as the entry that names its revision is annotated.
/// None for a result that is not one of in-toto's words.
pub(crate) fn tested(body: &Value) -> Option<TestResult> {
    let result: TestOutcome = serde_json::from_value(body["result"].clone()).ok()?;
    let configuration = &body["configuration"];
    let annotated = |name: &str| {
        let (at, _) = commit(configuration)?;
        text(&configuration[at]["annotations"][name])
    };
    Some(TestResult {
        result,
        suite: annotated("suite").map(Suite::new),
        installation: annotated("installation").map(InstallationName::new),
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

/// Whether `body` is a rebuild's in SLSA's layout, which a claim of before
/// never is.
fn is_summary(body: &Value) -> bool {
    body.get("verificationResult").is_some() || body.get(REBUILD).is_some()
}

/// Whether `claim` is a rebuild whose second build gave the artifact's
/// digest: in SLSA's layout, where the summary passed the policy
/// [`REBUILD`], since a summary of another policy says nothing of a
/// rebuild; in the form of before, where it says so.
pub fn matched(claim: &Claim) -> bool {
    let body = &claim.body;
    if claim.kind != ClaimKind::Rebuild {
        return false;
    }
    if is_summary(body) {
        return body["verificationResult"] == "PASSED" && body["policy"]["uri"] == REBUILD;
    }
    body["matched"] == true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Envelope, Promotion, Signature, SignerId, IN_TOTO};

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
            assert_eq!(type_that_stays(kind).as_deref(), Some(predicate_type));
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

    /// A claim of before that is made again is one of before, though it holds a
    /// member that the catalogue's layout has.
    #[test]
    fn names_lasting_claim_of_before_keeps_its_type() {
        let source = json!([{ "name": "source", "digest": { "gitCommit": COMMIT } }]);
        for (kind, body) in [
            (
                ClaimKind::Provenance,
                json!({ "output": "web", "buildDefinition": { "resolvedDependencies": source } }),
            ),
            (
                ClaimKind::Link,
                json!({ "landing": { "verdicts": [] }, "name": "publish", "materials": source }),
            ),
            (ClaimKind::Test, json!({ "result": "PASSED" })),
            (ClaimKind::Rebuild, json!({ "matched": true })),
        ] {
            let claim = Claim {
                subject: artifact(),
                kind,
                revision: Revision::new(COMMIT),
                build: None,
                body: body.clone(),
            };
            let predicate = json!({ "revision": COMMIT, "body": body });
            assert_eq!(claim.predicate_type(), kind.predicate_type());
            assert_eq!(read(&kind.predicate_type(), &predicate), Some(claim));
        }
    }

    /// Each kind of timber's own reads under its type at `timber.dev`, as
    /// it reads under the type of before.
    #[test]
    fn claim_form_reads_each_kind_of_timbers_own_by_its_type() {
        let own = [
            ("promotion", ClaimKind::Promotion),
            ("report", ClaimKind::Report),
            ("layout_policy", ClaimKind::LayoutPolicy),
            ("policy_change", ClaimKind::PolicyChange),
            ("policy_landing", ClaimKind::PolicyLanding),
            ("fetch", ClaimKind::Fetch),
            ("review", ClaimKind::Review),
            ("carried", ClaimKind::Carried),
            ("verdict", ClaimKind::Verdict),
        ];
        let predicate = json!({ "revision": COMMIT, "build": "b7e1", "body": { "a": [1] } });
        for (name, kind) in own {
            let stays = read(&format!("https://timber.dev/claim/{name}/v1"), &predicate);
            let claim = stays.as_ref().unwrap_or_else(|| panic!("{name} reads"));
            assert_eq!(claim.kind, kind);
            assert_eq!(claim.revision, Revision::new(COMMIT));
            assert_eq!(claim.build, Some(BuildId::new("b7e1")));
            assert_eq!(claim.body, json!({ "a": [1] }));
            assert_eq!(stays, read(&kind.predicate_type(), &predicate), "{name}");
        }
        // Four of the catalogue's, and an acceptance, are the rest.
        assert_eq!(own.len() + 5, ClaimKind::CLAIMED.len());
    }

    /// A type that timber never signs is no claim of its own.
    #[test]
    fn claim_form_reads_no_type_that_timber_never_signs() {
        let predicate = json!({ "revision": COMMIT, "body": {} });
        for predicate_type in [
            "https://timber.dev/claim/provenance/v1",
            "https://timber.dev/claim/acceptance/v1",
            "https://timber.dev/claim/rebuild/v1",
            "https://timber.dev/claim/test/v1",
            "https://timber.dev/claim/link/v1",
            "https://timber.dev/claim/check/v1",
            "https://timber.dev/claim/promotion/v2",
            "https://timber.dev/claim/promotion/v3",
            "https://timber.dev/claim/promotion",
            "https://slsa.dev/provenance/v0.2",
            "https://in-toto.io/attestation/test-result/v0.2",
        ] {
            assert_eq!(read(predicate_type, &predicate), None, "{predicate_type}");
        }
        assert_eq!(type_that_stays(ClaimKind::Acceptance), None);
        assert_eq!(type_that_stays(ClaimKind::Check), None);
        assert_eq!(
            read(&ClaimKind::Acceptance.predicate_type(), &predicate).map(|c| c.kind),
            Some(ClaimKind::Acceptance)
        );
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
        let policy = json!({ "name": "policy", "digest": sha256("[acceptance]") });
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
        // A member of timber's form of before says nothing in SLSA's layout.
        assert!(!of(&|p| {
            p["verificationResult"] = json!("FAILED");
            p["matched"] = json!(true);
        }));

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

        let before = |body: Value| {
            let predicate = json!({ "revision": COMMIT, "build": "b7e1", "body": body });
            matched(&read(&ClaimKind::Rebuild.predicate_type(), &predicate).unwrap())
        };
        assert!(before(json!({ "matched": true })));
        assert!(!before(json!({ "matched": false })));
        assert!(!before(json!({})));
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

    /// The member that tells a catalogued body from one of before is one that
    /// it cannot do without: a claim under the catalogue's type that leaves
    /// it out, and holds the members of before in its place, names no
    /// revision, so it counts for no version.
    #[test]
    fn claim_form_told_by_a_member_that_no_catalogued_claim_leaves_out() {
        let mut no_build_type = provenance();
        let definition = no_build_type["buildDefinition"].as_object_mut().unwrap();
        definition.remove("buildType");
        no_build_type["notes"] = json!({ "component": "web" });
        let landing = json!({ "name": "publish", "landing": { "verdicts": [] } });
        let named = [
            (PROVENANCE, no_build_type),
            (LINK, landing),
            (TEST_RESULT, json!({ "result": "PASSED", "suite": "e2e" })),
            (VERIFICATION_SUMMARY, json!({ "matched": true })),
        ]
        .map(|(of, predicate)| (of, read(of, &predicate).unwrap().revision));
        let none = Revision::new("");
        assert_eq!(
            named,
            [PROVENANCE, LINK, TEST_RESULT, VERIFICATION_SUMMARY].map(|of| (of, none.clone()))
        );
    }

    /// A member of timber's form of before, added to a catalogued body, does
    /// not change how the body reads.
    #[test]
    fn claim_form_told_the_same_with_a_member_of_before_added() {
        let with = |mut predicate: Value, name: &str, value: Value| {
            predicate[name] = value;
            predicate
        };
        let link = with(landed(), "landing", json!({ "verdicts": [] }));
        assert_eq!(
            Link::of(&read(LINK, &link).unwrap()),
            Link::of(&read(LINK, &landed()).unwrap())
        );
        let tested = with(e2e(), "suite", json!("smoke"));
        assert_eq!(
            TestResult::of(&read(TEST_RESULT, &tested).unwrap()),
            TestResult::of(&read(TEST_RESULT, &e2e()).unwrap())
        );
        let mut other = with(summary(), "matched", json!(true));
        other["policy"]["uri"] = json!("https://example.com/policy");
        assert!(!matched(&read(VERIFICATION_SUMMARY, &other).unwrap()));
    }

    /// A promotion that stays follows one signed before by its envelope's
    /// digest, so the two are one chain.
    #[test]
    fn claim_form_reads_a_promotion_that_follows_one_of_before() {
        let before =
            Envelope::read(include_bytes!("../tests/signed_before/promotion.json")).unwrap();
        let first = Promotion::of(&Claim::from_envelope(&before).unwrap()).unwrap();
        let next = json!({
            "channel": first.channel,
            "component": first.component,
            "to": { "version": "1.5.0", "index": artifact() },
            "from": first.to,
            "predecessor": before.digest(),
            "asker": "ci",
            "policy": { "revision": COMMIT, "claims": [] },
            "at": "2025-12-25T00:00:00Z",
        });
        let claim = read(
            "https://timber.dev/claim/promotion/v1",
            &json!({ "revision": COMMIT, "body": next }),
        )
        .unwrap();
        let next = Promotion::of(&claim).unwrap();
        assert_eq!(next.predecessor, Some(before.digest()));
        assert_eq!(next.from, Some(first.to));
        assert!(next.at > first.at);
    }
}
