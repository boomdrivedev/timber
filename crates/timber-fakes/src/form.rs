//! A claim's statement in the form that stays, which timber signs, or in the
//! form of before, which it reads: the one place that a test makes the second.

use std::cell::Cell;
use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{json, Map, Value};
use timber_seams::catalogue::{self, Rebuild};
use timber_seams::{
    canonical, envelope, utc, Claim, ClaimKind, Digest, Envelope, Link, Outcome, Revision, Sealed,
    Seam, Signature, SignerId, TestResult, IN_TOTO, STATEMENT,
};

/// What a carried verdict's entry names its envelope by.
const ENVELOPE: &str = "application/vnd.timber.envelope.v1+json";

/// The form that a claim is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The one that timber signed before, its types at
    /// `https://agentplot.github.io/timber/claim/`. A claim of timber's own
    /// kind that has the names had none of it, and stays as it is.
    Before,
    /// The one that stays, which timber signs: the catalogue's types and
    /// layouts, and `https://timber.dev/claim/` for each other kind.
    Stays,
}

impl Form {
    pub const ALL: [Form; 2] = [Form::Before, Form::Stays];
}

thread_local! {
    static IN_FORCE: Cell<Option<Form>> = const { Cell::new(None) };
}

/// The form that every fake signer of this thread signs in; none where each
/// signs a claim as its asker made it.
pub(crate) fn in_force() -> Option<Form> {
    IN_FORCE.get()
}

/// What `act` answers, every claim that a fake signer signs in it being in
/// `form`, so a test makes a whole publish, move or apply as a timber that
/// signs that form makes it.
pub fn signed_in<T>(form: Form, act: impl FnOnce() -> T) -> T {
    struct Back(Option<Form>);
    impl Drop for Back {
        fn drop(&mut self) {
            IN_FORCE.set(self.0);
        }
    }
    let _back = Back(IN_FORCE.replace(Some(form)));
    act()
}

/// The bytes a signer signs for `claim`, made as timber makes it, in
/// `form`. An acceptance has the form of before alone, so it is in that
/// one whichever is asked.
///
/// # Panics
///
/// Where a link's, a test's or a provenance's body is not one that timber
/// makes, since nothing says what the other form of it is.
pub fn payload(claim: &Claim, form: Form) -> Vec<u8> {
    let laid_out = claim.predicate_type() != claim.kind.predicate_type();
    let own = matches!(
        catalogue::type_that_stays(claim.kind),
        Some(stays) if stays.starts_with(catalogue::OWN)
    );
    match form {
        Form::Before if own && !laid_out => return in_seconds(claim).payload(),
        Form::Before if laid_out && !own => return before(claim).payload(),
        Form::Stays if !laid_out => {}
        _ => return claim.payload(),
    }
    let Some(predicate_type) = catalogue::type_that_stays(claim.kind) else {
        return claim.payload();
    };
    let subject = json!({ "digest": { claim.subject.algorithm(): claim.subject.hex() } });
    let body = match claim.kind {
        ClaimKind::Provenance => provenance(claim),
        ClaimKind::Link => {
            let mut link = catalogue::link(&Link::of(claim).expect("a link's body"));
            if let Some(named) = source(&claim.body["materials"]) {
                link["materials"][0] = named.clone();
            }
            link
        }
        ClaimKind::Test => catalogue::test(
            &TestResult::of(claim).expect("a test's body"),
            &claim.revision,
            claim.build.as_ref(),
        ),
        ClaimKind::Rebuild => catalogue::rebuild(&Rebuild {
            revision: claim.revision.clone(),
            build: claim.build.clone(),
            matched: catalogue::matched(claim),
            at: crate::NOW,
            artifact: "pkg:generic/acme".into(),
            provenances: vec![Digest::of(b"the provenance rebuilt")],
        }),
        _ => {
            return canonical(&json!({
                "_type": STATEMENT,
                "subject": [subject],
                "predicateType": predicate_type,
                "predicate": own_of(claim),
            }))
        }
    };
    let laid_out = Claim {
        body,
        ..claim.clone()
    };
    laid_out.payload()
}

/// A moment, read as text or as seconds.
#[derive(Deserialize)]
struct Moment(#[serde(deserialize_with = "timber_seams::moment::seconds")] u64);

/// The member of `kind`'s body that holds its moment.
fn moment_of(kind: ClaimKind) -> Option<&'static str> {
    match kind {
        ClaimKind::Promotion | ClaimKind::Report => Some("at"),
        ClaimKind::Fetch => Some("fetched_at"),
        _ => None,
    }
}

/// `claim`, of a kind of timber's own with no names, its moment as seconds.
fn in_seconds(claim: &Claim) -> Claim {
    let mut claim = claim.clone();
    let at = moment_of(claim.kind).and_then(|named| claim.body.get_mut(named));
    if let Some(at) = at {
        if let Ok(Moment(seconds)) = serde_json::from_value(at.clone()) {
            *at = json!(seconds);
        }
    }
    claim
}

/// `claim`, whose body is the catalogue's predicate, with the body of before.
/// The names it has stay at their places, and the policy that a provenance names
/// is left out: a timber of before named none.
fn before(claim: &Claim) -> Claim {
    let said = &claim.body;
    let body = match claim.kind {
        ClaimKind::Provenance => provenance_before(claim),
        ClaimKind::Link => {
            let link = Link::of(claim).expect("a publish's link");
            let mut body = json!({ "landing": { "verdicts": link.verdicts } });
            if claim.names().said() {
                body["name"] = said["name"].clone();
                body["materials"] = said["materials"].clone();
            }
            body
        }
        ClaimKind::Test => json!(TestResult::of(claim).expect("a test's result")),
        _ => json!({ "matched": catalogue::matched(claim) }),
    };
    Claim {
        body,
        ..claim.clone()
    }
}

/// The body of before of `claim`, a provenance in SLSA's layout: an output's,
/// or the notes', which name no build.
fn provenance_before(claim: &Claim) -> Value {
    let (definition, details) = (&claim.body["buildDefinition"], &claim.body["runDetails"]);
    let (external, internal) = (
        &definition["externalParameters"],
        &definition["internalParameters"],
    );
    let mut body = if definition["buildType"] == catalogue::NOTES_BUILD {
        let mut notes = internal.clone();
        notes["component"] = external["component"].clone();
        if notes.get("last").is_none() {
            notes["last"] = Value::Null;
        }
        json!({ "notes": notes })
    } else {
        let mut body = internal.clone();
        body["output"] = external["output"].clone();
        body["outcome"] = json!(Outcome::Pass);
        body["carried"] = details["byproducts"]
            .as_array()
            .into_iter()
            .flatten()
            .map(carried_before)
            .collect();
        body
    };
    if let Some(executor) = details["builder"].get("timber_executor") {
        body["executor"] = executor.clone();
    }
    let entries: Vec<&Value> = definition["resolvedDependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| claim.names().said() && entry["name"] == catalogue::SOURCE)
        .collect();
    if !entries.is_empty() {
        body["buildDefinition"] = json!({ "resolvedDependencies": entries });
    }
    if claim.names().said() && external.get("component").is_some() {
        body["buildDefinition"]["externalParameters"] =
            json!({ "component": external["component"] });
    }
    body
}

/// An entry of a provenance's byproducts as the verdict it was carried as.
fn carried_before(entry: &Value) -> Value {
    let content = entry["content"].as_str().expect("an entry's content");
    let envelope: Envelope = content.parse().expect("an envelope");
    let said = &entry["annotations"];
    let outcome = match said["result"] == "PASSED" {
        true => Outcome::Pass,
        false => Outcome::Fail,
    };
    json!({
        "found": { "seam": Seam::Landing, "revision": said["revision"], "at": said["found"] },
        "check": entry["name"],
        "build": said["build"],
        "outcome": outcome,
        "signer": said["signer"],
        "envelope": envelope::inlined::serialize(&envelope, serde_json::value::Serializer)
            .expect("an envelope's JSON"),
    })
}

/// `claim`, a provenance, naming the policy of `digest`, as SLSA writes a
/// digest, in place of the one that it names.
pub fn judged_by(mut claim: Claim, digest: &Value) -> Claim {
    let entries = &mut claim.body["buildDefinition"]["resolvedDependencies"];
    if !entries.is_array() {
        *entries = json!([]);
    }
    let entries = entries.as_array_mut().expect("entries");
    entries.retain(|entry| entry["name"] != "policy");
    entries.push(json!({ "name": "policy", "digest": digest }));
    claim
}

/// `claim`, a provenance in SLSA's layout, made for `revision` in place of its
/// own.
pub fn at_revision(mut claim: Claim, revision: Revision) -> Claim {
    let entries = claim.body["buildDefinition"]["resolvedDependencies"].as_array_mut();
    for entry in entries.into_iter().flatten() {
        if entry["name"] == catalogue::SOURCE {
            entry["digest"] = json!({ "gitCommit": revision });
        }
    }
    claim.revision = revision;
    claim
}

/// `claim` in `form`, in an envelope that names `signer`, whose signature
/// is of no key and is verified by nothing.
pub fn sealed(claim: &Claim, form: Form, signer: &str) -> Envelope {
    let signature = Signature {
        signer: SignerId::new(signer),
        keyid: String::new(),
        sig: vec![1, 2, 3],
        material: None,
    };
    enveloped(payload(claim, form), signature, Some(form))
}

/// `payload`, an in-toto statement, under `signature`, in the envelope that a
/// timber that signs `form` writes: DSSE's own for the form that stays, and
/// timber's own of today where none is asked.
pub(crate) fn enveloped(payload: Vec<u8>, signature: Signature, form: Option<Form>) -> Envelope {
    let held = Sealed {
        payload_type: IN_TOTO.into(),
        payload,
        signatures: vec![signature],
    };
    match form {
        Some(Form::Before) => Envelope::before(held),
        Some(Form::Stays) => Envelope::dsse(held),
        None => Envelope::of(held),
    }
}

/// `payload`, an in-toto statement written out by a test, in an envelope
/// that the fake signer verifies as signed by `signer`.
pub fn signed_by(signer: &str, payload: Vec<u8>) -> Envelope {
    let signer = SignerId::new(signer);
    let sig = crate::signer::signature(&signer, IN_TOTO, &payload);
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer,
            keyid: String::new(),
            sig,
            material: None,
        },
    )
}

/// sluice's statement of a run of `results` on `system` for `commit`: the
/// subject of each result's check, then one for each file that it names, in
/// the byte order of their names.
pub fn run(commit: &str, system: &str, results: &[Value]) -> Value {
    let mut subject = Vec::new();
    for result in results {
        let check = result["check"].as_str().expect("a result's check");
        subject.push(json!({
            "name": format!("{check}@{system}"),
            "digest": { "sha256": result["key"] },
        }));
        let files: BTreeMap<&String, &Value> =
            result["files"].as_object().into_iter().flatten().collect();
        for (file, digest) in files {
            subject.push(json!({ "name": file, "digest": { "sha256": digest } }));
        }
    }
    json!({
        "_type": STATEMENT,
        "subject": subject,
        "predicateType": "https://agentplot.github.io/sluice/run/v1",
        "predicate": {
            "results": results,
            "claims": { "executor": "process", "confined": false, "system": system },
            "branch": "main",
            "combination": commit,
            "at": "2026-10-19T12:00:00Z",
        },
    })
}

/// The bytes that a signer signs for a run at `commit` whose checks each
/// ran on the key `build` and came to an outcome.
pub fn ran(commit: &str, build: &str, checks: &[(&str, Outcome)]) -> Vec<u8> {
    let results: Vec<Value> = checks
        .iter()
        .map(|(check, outcome)| json!({ "check": check, "key": build, "outcome": outcome }))
        .collect();
    serde_json::to_vec(&run(commit, "x86_64-linux", &results)).expect("a statement is plain data")
}

/// The bytes that a signer signs for a run at `commit` whose `check` passed
/// on the key `build` and made one file, of the digest `file`, which the run
/// pushed. The key is one that sluice names a file by: letters, digits, `.`,
/// `_` and `-`.
pub fn made_file(commit: &str, build: &str, check: &str, file: &Digest) -> Vec<u8> {
    let result = json!({
        "check": check,
        "key": build,
        "outcome": Outcome::Pass,
        "files": { build: file.hex() },
    });
    let mut run = run(commit, "x86_64-linux", &[result]);
    run["predicate"]["pushed"] = json!(true);
    serde_json::to_vec(&run).expect("a statement is plain data")
}

/// The predicate of a kind of timber's own, its moment as text.
fn own_of(claim: &Claim) -> Value {
    let mut predicate = Map::new();
    if !claim.revision.as_str().is_empty() {
        predicate.insert("revision".into(), json!(claim.revision));
    }
    if let Some(build) = &claim.build {
        predicate.insert("build".into(), json!(build));
    }
    let mut body = claim.body.clone();
    if let Some(at) = moment_of(claim.kind).and_then(|moment| body.get_mut(moment)) {
        if let Some(seconds) = at.as_u64() {
            *at = json!(utc(seconds));
        }
    }
    predicate.insert("body".into(), body);
    Value::Object(predicate)
}

/// The entry of `entries` that names what a claim was made from.
fn source(entries: &Value) -> Option<&Value> {
    let mut entries = entries.as_array()?.iter();
    entries.find(|entry| entry["name"] == catalogue::SOURCE)
}

/// The predicate of an output's provenance, or of the notes', which names
/// no build, in SLSA's layout.
fn provenance(claim: &Claim) -> Value {
    let body = &claim.body;
    let picked = |from: &Value, names: &[&str]| -> Value {
        names
            .iter()
            .filter_map(|name| Some((name.to_string(), from.get(name)?.clone())))
            .collect::<Map<_, _>>()
            .into()
    };
    let (build_type, external, internal) = match &claim.build {
        Some(_) => (
            catalogue::OUTPUT_BUILD,
            picked(body, &["output"]),
            picked(body, &["ecosystem", "name", "version", "made_by"]),
        ),
        None => (
            catalogue::NOTES_BUILD,
            picked(&body["notes"], &["component"]),
            picked(&body["notes"], &["version", "last", "commits"]),
        ),
    };
    let named = &body["buildDefinition"];
    let mut external = external;
    if let Some(component) = named["externalParameters"].get("component") {
        external["component"] = component.clone();
    }
    let bare = json!({ "name": catalogue::SOURCE, "digest": { "gitCommit": claim.revision } });
    let mut entries = vec![source(&named["resolvedDependencies"])
        .cloned()
        .unwrap_or(bare)];
    let rest = named["resolvedDependencies"].as_array();
    entries.extend(
        rest.into_iter()
            .flatten()
            .filter(|entry| entry["name"] != catalogue::SOURCE)
            .cloned(),
    );
    let byproducts: Vec<Value> = body["carried"]
        .as_array()
        .into_iter()
        .flatten()
        .map(byproduct)
        .collect();
    let mut details = json!({ "builder": { "id": catalogue::PUBLISHER } });
    if let Some(executor) = body.get("executor") {
        details["builder"]["timber_executor"] = executor.clone();
    }
    if let Some(build) = &claim.build {
        details["metadata"] = json!({ "invocationId": build });
    }
    if !byproducts.is_empty() {
        details["byproducts"] = json!(byproducts);
    }
    json!({
        "buildDefinition": {
            "buildType": build_type,
            "externalParameters": external,
            "internalParameters": internal,
            "resolvedDependencies": entries,
        },
        "runDetails": details,
    })
}

/// A carried verdict of the form of before as an entry of a provenance's
/// byproducts, its envelope byte for byte.
fn byproduct(carried: &Value) -> Value {
    let envelope =
        envelope::inlined::deserialize(&carried["envelope"]).expect("a carried envelope");
    let result = if carried["outcome"] == json!(Outcome::Pass) {
        "PASSED"
    } else {
        "FAILED"
    };
    json!({
        "name": carried["check"],
        "digest": { "sha256": envelope.digest().hex() },
        "content": envelope.to_string(),
        "mediaType": ENVELOPE,
        "annotations": {
            "build": carried["build"],
            "result": result,
            "signer": carried["signer"],
            "revision": carried["found"]["revision"],
            "found": carried["found"]["at"],
        },
    })
}

#[cfg(test)]
mod tests {
    use timber_seams::{BuildId, FetchBody, NamedSigner, Promotion, SignedAs, Signer};

    use super::*;
    use crate::FakeSigner;

    fn body(kind: ClaimKind) -> Value {
        let index = Digest::of(b"index");
        match kind {
            ClaimKind::Provenance => json!({
                "output": "web:package",
                "ecosystem": "npm",
                "name": "@acme/web",
                "version": "1.4.0",
                "outcome": "pass",
                "carried": [],
            }),
            ClaimKind::Verdict => json!({ "check": "test", "outcome": "pass" }),
            ClaimKind::Test => json!({ "result": "PASSED", "suite": "e2e" }),
            ClaimKind::Rebuild => json!({ "matched": true }),
            ClaimKind::Link => json!({ "landing": { "verdicts": [Digest::of(b"a verdict")] } }),
            ClaimKind::Promotion => json!({
                "channel": "stable",
                "component": "web",
                "to": { "version": "1.4.0", "index": index },
                "from": null,
                "predecessor": null,
                "policy": { "revision": "4f2a9c1", "claims": [] },
                "at": 1_766_541_480,
            }),
            ClaimKind::Fetch => json!({
                "ecosystem": "npm",
                "name": "left-pad",
                "version": "1.3.0",
                "upstream": "https://registry.example.com",
                "address": "https://registry.example.com/left-pad-1.3.0.tgz",
                "checksum": { "sha512": "ab".repeat(64) },
                "fetched_at": 1_766_541_480,
            }),
            ClaimKind::PolicyChange | ClaimKind::PolicyLanding => json!({ "roots": [] }),
            ClaimKind::LayoutPolicy => json!({ "claims": [] }),
            ClaimKind::Review
            | ClaimKind::Acceptance
            | ClaimKind::Carried
            | ClaimKind::Report
            | ClaimKind::Check => json!({}),
        }
    }

    /// A claim of `kind` as timber makes it, with a build where its kind
    /// can name one.
    fn made(kind: ClaimKind) -> Claim {
        let built = matches!(
            kind,
            ClaimKind::Provenance | ClaimKind::Verdict | ClaimKind::Test | ClaimKind::Rebuild
        );
        let revision = if kind == ClaimKind::Fetch {
            ""
        } else {
            "4f2a9c1"
        };
        Claim {
            subject: Digest::of(b"index"),
            kind,
            revision: Revision::new(revision),
            build: built.then(|| BuildId::new("b7e1")),
            body: body(kind),
        }
    }

    /// Each kind sealed in each form that it has reads back with the same
    /// subject, kind, revision and build, under the type of that form.
    #[test]
    fn claim_form_seals_each_kind_in_each_form() {
        for kind in ClaimKind::CLAIMED {
            let claim = made(kind);
            for form in Form::ALL {
                let envelope = sealed(&claim, form, "host");
                let back = Claim::from_envelope(&envelope)
                    .unwrap_or_else(|| panic!("{kind} in {form:?} is no claim"));
                assert_eq!(
                    (&back.subject, back.kind, &back.revision, &back.build),
                    (&claim.subject, kind, &claim.revision, &claim.build),
                    "{form:?}"
                );
                let statement: Value = serde_json::from_slice(&envelope.payload).unwrap();
                let stays = catalogue::type_that_stays(kind).filter(|_| form == Form::Stays);
                assert_eq!(
                    statement["predicateType"],
                    stays.unwrap_or_else(|| kind.predicate_type())
                );
            }
            assert_eq!(
                payload(&claim, Form::Before) == payload(&claim, Form::Stays),
                kind == ClaimKind::Acceptance,
                "{kind}"
            );
        }
    }

    /// A claim in the catalogue's layout goes to the form of before and back
    /// with nothing of it changed, a failed verdict that it carries among it.
    #[test]
    fn claim_form_of_a_catalogued_claim_goes_to_before_and_back() {
        let carried = signed_by("landing", b"a verdict".to_vec());
        let inlined =
            envelope::inlined::serialize(&carried, serde_json::value::Serializer).unwrap();
        let entry = json!({
            "found": { "seam": Seam::Landing, "revision": "4f2a9c1", "at": "a record" },
            "check": "e2e",
            "build": "b7e1",
            "outcome": Outcome::Fail,
            "signer": "landing",
            "envelope": inlined,
        });
        for kind in [ClaimKind::Provenance, ClaimKind::Link, ClaimKind::Test] {
            let mut claim = made(kind);
            if kind == ClaimKind::Provenance {
                claim.body["carried"] = json!([entry]);
                claim.body["executor"] = json!({ "name": "studio", "confined": false });
            }
            let read = |claim: &Claim, form| {
                Claim::from_envelope(&sealed(claim, form, "host")).expect("a claim")
            };
            let laid_out = read(&claim, Form::Stays);
            assert_ne!(laid_out.predicate_type(), kind.predicate_type());
            assert_eq!(payload(&laid_out, Form::Stays), laid_out.payload());
            let before = read(&laid_out, Form::Before);
            assert_eq!(before.predicate_type(), kind.predicate_type());
            assert_eq!(read(&before, Form::Stays), laid_out);
        }
    }

    /// The facts read from one form are those read from the other.
    #[test]
    fn claim_form_seals_the_same_facts_in_each_form() {
        let read =
            |kind, form| Claim::from_envelope(&sealed(&made(kind), form, "host")).expect("a claim");
        let [before, stays] = Form::ALL.map(|form| Link::of(&read(ClaimKind::Link, form)));
        assert!(before.is_some());
        assert_eq!(before, stays);
        let [before, stays] = Form::ALL.map(|form| TestResult::of(&read(ClaimKind::Test, form)));
        assert!(before.is_some());
        assert_eq!(before, stays);
        let [before, stays] =
            Form::ALL.map(|form| Promotion::of(&read(ClaimKind::Promotion, form)));
        assert!(before.is_some());
        assert_eq!(before, stays);
        let [before, stays] = Form::ALL.map(|form| FetchBody::of(&read(ClaimKind::Fetch, form)));
        assert!(before.is_some());
        assert_eq!(before, stays);
        for form in Form::ALL {
            assert!(catalogue::matched(&read(ClaimKind::Rebuild, form)));
        }
    }

    /// A fake signer signs in the form that holds where it signs, and
    /// verifies both.
    #[test]
    fn claim_form_seals_what_a_fake_signer_signs() {
        let host = SignerId::new("host");
        let listed = NamedSigner {
            id: host.clone(),
            verified_by: "host".into(),
            kinds: vec![ClaimKind::Promotion],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        };
        let signer = FakeSigner::new();
        signer.hold(&host);
        signer.unnamed();
        let claim = made(ClaimKind::Promotion);
        for form in Form::ALL {
            let envelope = signed_in(form, || signer.sign(&claim, &host).unwrap());
            assert_eq!(envelope.payload, payload(&claim, form));
            let told = signer.verify(&envelope, std::slice::from_ref(&listed), SignedAs::Claim);
            assert_eq!(told.unwrap().signer, host);
        }
        assert_eq!(signer.sign(&claim, &host).unwrap().payload, claim.payload());
    }
}
