//! A claim's statement in the form that timber signs, or in the form that
//! stays, which timber reads and does not sign yet: the one place that a
//! test makes the second.

use std::cell::Cell;
use std::collections::BTreeMap;

use serde_json::{json, Map, Value};
use timber_seams::catalogue::{self, Rebuild};
use timber_seams::{
    canonical, envelope, utc, Claim, ClaimKind, Digest, Envelope, Link, Outcome, Sealed, Signature,
    SignerId, TestResult, IN_TOTO, STATEMENT,
};

/// The media type that a carried verdict's entry names its envelope by.
const ENVELOPE: &str = "application/vnd.timber.envelope.v1+json";

/// The form that a claim is written in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    /// The one that timber signs.
    #[default]
    Before,
    /// The one that stays: the catalogue's types and layouts, and
    /// `https://timber.dev/claim/` for each other kind.
    Stays,
}

impl Form {
    pub const ALL: [Form; 2] = [Form::Before, Form::Stays];
}

thread_local! {
    static IN_FORCE: Cell<Form> = const { Cell::new(Form::Before) };
}

/// The form that every fake signer of this thread signs in.
pub(crate) fn in_force() -> Form {
    IN_FORCE.get()
}

/// What `act` answers, every claim that a fake signer signs in it being in
/// `form`, so a test makes a whole publish, move or apply as a timber that
/// signs that form makes it.
pub fn signed_in<T>(form: Form, act: impl FnOnce() -> T) -> T {
    struct Back(Form);
    impl Drop for Back {
        fn drop(&mut self) {
            IN_FORCE.set(self.0);
        }
    }
    let _back = Back(IN_FORCE.replace(form));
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
    let stays = catalogue::type_that_stays(claim.kind);
    let (Form::Stays, Some(mut predicate_type)) = (form, stays) else {
        return claim.payload();
    };
    if predicate_type.starts_with(catalogue::OWN) && claim.names().said() {
        predicate_type = claim.predicate_type();
    }
    let mut subject = json!({ "digest": { claim.subject.algorithm(): claim.subject.hex() } });
    let predicate = match claim.kind {
        ClaimKind::Provenance => provenance(claim),
        ClaimKind::Link => {
            subject["name"] = json!("index");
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
        _ => own(claim),
    };
    canonical(&json!({
        "_type": STATEMENT,
        "subject": [subject],
        "predicateType": predicate_type,
        "predicate": predicate,
    }))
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
    enveloped(payload(claim, form), signature, form)
}

/// `payload`, an in-toto statement, under `signature`, in the envelope that a
/// timber that signs `form` writes: DSSE's own for the form that stays.
pub(crate) fn enveloped(payload: Vec<u8>, signature: Signature, form: Form) -> Envelope {
    let held = Sealed {
        payload_type: IN_TOTO.into(),
        payload,
        signatures: vec![signature],
    };
    match form {
        Form::Before => Envelope::before(held),
        Form::Stays => Envelope::dsse(held),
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
fn own(claim: &Claim) -> Value {
    let mut predicate = Map::new();
    if !claim.revision.as_str().is_empty() {
        predicate.insert("revision".into(), json!(claim.revision));
    }
    if let Some(build) = &claim.build {
        predicate.insert("build".into(), json!(build));
    }
    let mut body = claim.body.clone();
    let moment = match claim.kind {
        ClaimKind::Promotion | ClaimKind::Report => Some("at"),
        ClaimKind::Fetch => Some("fetched_at"),
        _ => None,
    };
    if let Some(at) = moment.and_then(|moment| body.get_mut(moment)) {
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
    let source = source(&named["resolvedDependencies"])
        .cloned()
        .unwrap_or(bare);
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
            "resolvedDependencies": [source],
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
    use timber_seams::{BuildId, FetchBody, NamedSigner, Promotion, Revision, SignedAs, Signer};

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
