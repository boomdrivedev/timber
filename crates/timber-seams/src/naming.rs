//! The repository and the component that a claim names, where each kind has
//! its place for them
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! A kind of timber's own names its repository as the member `repository`
//! beside its other facts, null for none and never left out. A build record,
//! a link and a test name it at the entry `source`, where SLSA and in-toto
//! have their place for it, and a rebuild in the member of its summary that
//! timber adds. Each in-toto Test Result, the merge queue's of a run and a
//! test's alike, holds `repository` in the annotations of its entry
//! `executor`, null for none and never left out.

use serde_json::{json, Map, Value};

use crate::catalogue::{self, EXECUTOR, REBUILD, SOURCE};
use crate::{Address, Branch, Claim, ClaimKind, ComponentName};

/// The member that holds a repository's address, or null for none.
pub const REPOSITORY: &str = "repository";
/// The member that holds a component's name.
const COMPONENT: &str = "component";

/// What the host that signs read of its own checkout: the repository's
/// address, none where it has none, and the governed branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub address: Option<Address>,
    pub branch: Option<Branch>,
}

impl Origin {
    /// No repository, as a fetch's claim says.
    pub const NONE: Origin = Origin {
        address: None,
        branch: None,
    };
}

/// The repository that a claim names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NamedRepository {
    /// The claim says nothing of a repository, as another builder's record
    /// may.
    #[default]
    NotSaid,
    /// The claim says that its repository has no address.
    NoAddress,
    /// The claim names the repository at this address.
    At(Address),
}

impl NamedRepository {
    /// Whether the claim names its repository, or says that it has no
    /// address.
    pub fn said(&self) -> bool {
        *self != NamedRepository::NotSaid
    }
}

/// Whether `kind` is one of timber's own, which the catalogue carries none
/// of and a claim is of.
fn is_own(kind: ClaimKind) -> bool {
    ClaimKind::CLAIMED.contains(&kind) && catalogue::catalogued(kind).is_none()
}

/// The repository that `facts`, a kind of timber's own's or a rebuild's,
/// name; none where they have no such member, or one that is neither null nor
/// an address.
pub(crate) fn of_own(facts: &Value) -> Option<NamedRepository> {
    match facts.get(REPOSITORY)? {
        Value::Null => Some(NamedRepository::NoAddress),
        named => named
            .as_str()
            .and_then(Address::parse)
            .map(NamedRepository::At),
    }
}

impl Claim {
    /// The claim with its repository, as `origin` holds it, and its
    /// component, each where its kind has its place for it. A kind whose facts
    /// hold its component already keeps it.
    pub fn naming(mut self, origin: &Origin, component: Option<&ComponentName>) -> Claim {
        let body = &mut self.body;
        match self.kind {
            ClaimKind::Provenance => {
                let definition = &mut body["buildDefinition"];
                if let Some(component) = component {
                    definition["externalParameters"][COMPONENT] = json!(component);
                }
                if let Some(source) = source_mut(&mut definition["resolvedDependencies"]) {
                    name_source(source, origin);
                }
            }
            ClaimKind::Link | ClaimKind::Test => {
                let entries = match self.kind {
                    ClaimKind::Link => &mut body["materials"],
                    _ => &mut body["configuration"],
                };
                if let Some(source) = source_mut(entries) {
                    name_source(source, origin);
                    if let Some(component) = component {
                        annotate(source, COMPONENT, json!(component));
                    }
                }
                if let (ClaimKind::Test, Some(entries)) = (self.kind, entries.as_array_mut()) {
                    entries.retain(|entry| entry["name"] != EXECUTOR);
                    entries.push(json!({
                        "name": EXECUTOR,
                        "annotations": { REPOSITORY: origin.address },
                    }));
                }
            }
            ClaimKind::Rebuild => {
                body[REBUILD][REPOSITORY] = json!(origin.address);
                if let Some(component) = component {
                    body[REBUILD][COMPONENT] = json!(component);
                }
            }
            kind if is_own(kind) => {
                body[REPOSITORY] = json!(origin.address);
                if let (ClaimKind::LayoutPolicy, Some(component)) = (kind, component) {
                    body[COMPONENT] = json!(component);
                }
            }
            _ => {}
        }
        self
    }

    /// The repository that the claim names, or says that it has none, and not
    /// said where it does neither.
    pub fn names(&self) -> NamedRepository {
        let source = match self.kind {
            ClaimKind::Provenance => source(&self.body["buildDefinition"]["resolvedDependencies"]),
            ClaimKind::Link => source(&self.body["materials"]),
            ClaimKind::Test => match of_source(source(&self.body["configuration"])) {
                NamedRepository::NotSaid => {
                    let executor = named(&self.body["configuration"], EXECUTOR);
                    return executor
                        .and_then(|entry| of_own(&entry["annotations"]))
                        .unwrap_or_default();
                }
                said => return said,
            },
            kind => {
                let facts = match kind {
                    ClaimKind::Rebuild => &self.body[REBUILD],
                    _ => &self.body,
                };
                return of_own(facts).unwrap_or_default();
            }
        };
        of_source(source)
    }

    /// The component that the claim names, none where it names none.
    pub fn names_component(&self) -> Option<ComponentName> {
        let named = match self.kind {
            ClaimKind::Provenance => &self.body["buildDefinition"]["externalParameters"][COMPONENT],
            ClaimKind::Link => &source(&self.body["materials"])?["annotations"][COMPONENT],
            ClaimKind::Test => &source(&self.body["configuration"])?["annotations"][COMPONENT],
            ClaimKind::Rebuild => &self.body[REBUILD][COMPONENT],
            ClaimKind::Promotion | ClaimKind::Report | ClaimKind::LayoutPolicy => {
                &self.body[COMPONENT]
            }
            _ => return None,
        };
        named.as_str().map(ComponentName::new)
    }
}

/// The one entry of `entries` named [`SOURCE`] ([`named`]).
fn source(entries: &Value) -> Option<&Value> {
    named(entries, SOURCE)
}

/// The one entry of `entries` named `name`; none where there is none, and
/// where there are several, since nothing tells one from the others.
fn named<'v>(entries: &'v Value, name: &str) -> Option<&'v Value> {
    let mut named = entries.as_array()?.iter().filter(|e| e["name"] == name);
    named.next().filter(|_| named.next().is_none())
}

/// The repository that `source`, an entry of that name, names.
fn of_source(source: Option<&Value>) -> NamedRepository {
    let Some(source) = source else {
        return NamedRepository::NotSaid;
    };
    if let Some(address) = source["uri"].as_str().and_then(Address::of_source) {
        return NamedRepository::At(address);
    }
    match source["annotations"].get(REPOSITORY) {
        Some(Value::Null) => NamedRepository::NoAddress,
        _ => NamedRepository::NotSaid,
    }
}

/// Whether `body`, a test's, names one repository at most: what its entry
/// `executor` says, where it says it, is an address or null, and is what its
/// entry `source` says where that says one too.
pub(crate) fn one_repository(body: &Value) -> bool {
    let entries = &body["configuration"];
    let executors = entries.as_array().into_iter().flatten();
    let mut said = executors
        .filter(|entry| entry["name"] == EXECUTOR)
        .filter(|entry| entry["annotations"].get(REPOSITORY).is_some())
        .map(|entry| of_own(&entry["annotations"]));
    match (said.next(), said.next()) {
        (None, _) => true,
        (Some(Some(ran)), None) => {
            let source = of_source(source(entries));
            source == NamedRepository::NotSaid || source == ran
        }
        _ => false,
    }
}

fn source_mut(entries: &mut Value) -> Option<&mut Value> {
    entries
        .as_array_mut()?
        .iter_mut()
        .find(|e| e["name"] == SOURCE)
}

/// `source` at the address and branch of `origin`, or annotated that its
/// repository has none, since an entry with no `uri` alone could be another
/// builder's.
fn name_source(source: &mut Value, origin: &Origin) {
    match &origin.address {
        Some(address) => source["uri"] = json!(address.source(origin.branch.as_ref())),
        None => annotate(source, REPOSITORY, Value::Null),
    }
}

fn annotate(source: &mut Value, name: &str, value: Value) {
    if !source["annotations"].is_object() {
        source["annotations"] = Value::Object(Map::new());
    }
    source["annotations"][name] = value;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalogue, Digest, Envelope, Link, Revision, Signature, SignerId, IN_TOTO};

    const COMMIT: &str = "4f2a9c1d5e6b7a8f9012345678901234567890ab";

    fn shop() -> Origin {
        Origin {
            address: Address::parse("https://github.com/acme/shop"),
            branch: Some(Branch::new("main")),
        }
    }

    fn web() -> ComponentName {
        ComponentName::new("web")
    }

    fn sealed(payload: Vec<u8>) -> Envelope {
        Envelope::signed(
            IN_TOTO,
            payload,
            Signature {
                signer: SignerId::new("host"),
                keyid: String::new(),
                sig: vec![1, 2, 3],
                material: None,
            },
        )
    }

    fn back(claim: &Claim) -> Option<Claim> {
        Claim::from_envelope(&sealed(claim.payload()))
    }

    /// `predicate` under `predicate_type`, about one digest, read back.
    fn read(predicate_type: &str, predicate: &Value) -> Option<Claim> {
        Claim::from_envelope(&sealed(
            serde_json::to_vec(&json!({
                "_type": crate::STATEMENT,
                "subject": [{ "digest": { "sha256": Digest::of(b"index").hex() } }],
                "predicateType": predicate_type,
                "predicate": predicate,
            }))
            .unwrap(),
        ))
    }

    fn made(kind: ClaimKind, body: Value) -> Claim {
        Claim {
            subject: Digest::of(b"index"),
            kind,
            revision: Revision::new(COMMIT),
            build: None,
            body,
        }
    }

    const OWN: [ClaimKind; 6] = [
        ClaimKind::Promotion,
        ClaimKind::Report,
        ClaimKind::LayoutPolicy,
        ClaimKind::PolicyChange,
        ClaimKind::PolicyLanding,
        ClaimKind::Fetch,
    ];

    /// Each kind of timber's own names its repository, or says that it has
    /// none, beside its other facts, and reads back as it was made.
    #[test]
    fn names_own_kinds_name_their_repository_among_their_facts() {
        for kind in OWN {
            for (origin, names) in [
                (shop(), NamedRepository::At(shop().address.unwrap())),
                (Origin::NONE, NamedRepository::NoAddress),
            ] {
                let claim = made(kind, json!({ "component": "web" })).naming(&origin, Some(&web()));
                let read = back(&claim).expect("a claim");
                assert_eq!(read, claim);
                assert_eq!(read.body[REPOSITORY], json!(origin.address));
                assert_eq!(read.names(), names, "{kind}");
                assert!(read.names().said());
            }
        }
    }

    #[test]
    fn names_own_reads_no_claim_without_its_repository() {
        for kind in OWN {
            let own = format!("https://timber.dev/claim/{kind}/v1");
            let read = |mut facts: Value| {
                facts["revision"] = json!(COMMIT);
                read(&own, &facts)
            };
            assert_eq!(read(json!({ "component": "web" })), None, "{kind}");
            for wrong in [
                json!(1),
                json!("acme/shop"),
                json!("https://a@github.com/a/b"),
            ] {
                assert_eq!(read(json!({ "repository": wrong })), None, "{kind}");
            }
            assert!(read(json!({ "repository": null })).is_some(), "{kind}");
        }
    }

    /// A layout policy gains its component; a move and a report hold theirs;
    /// a signed policy, a policy's landing and a fetch name none.
    #[test]
    fn names_own_component_stands_in_the_body() {
        let component = |kind, body| {
            made(kind, body)
                .naming(&shop(), Some(&web()))
                .names_component()
        };
        assert_eq!(
            component(ClaimKind::LayoutPolicy, json!({ "claims": [] })),
            Some(web())
        );
        let lib = json!({ "component": "lib" });
        for kind in [ClaimKind::Promotion, ClaimKind::Report] {
            assert_eq!(
                component(kind, lib.clone()),
                Some(ComponentName::new("lib"))
            );
        }
        for kind in [
            ClaimKind::PolicyChange,
            ClaimKind::PolicyLanding,
            ClaimKind::Fetch,
        ] {
            assert_eq!(component(kind, json!({})), None, "{kind}");
        }
    }

    fn slsa() -> Value {
        json!({
            "buildDefinition": {
                "buildType": catalogue::OUTPUT_BUILD,
                "externalParameters": { "output": "web:package" },
                "resolvedDependencies": [
                    { "name": "source", "digest": { "gitCommit": COMMIT } },
                ],
            },
            "runDetails": { "metadata": { "invocationId": "b7e1" } },
        })
    }

    /// A build record names its source and its component at SLSA's paths.
    #[test]
    fn names_catalogued_build_record_has_slsas_places() {
        let claim = read(catalogue::PROVENANCE, &slsa()).unwrap();
        {
            assert_eq!(claim.names(), NamedRepository::NotSaid);
            assert_eq!(claim.names_component(), None);
            let named = claim.clone().naming(&shop(), Some(&web()));
            let definition = &named.body["buildDefinition"];
            assert_eq!(
                definition["resolvedDependencies"],
                json!([{
                    "name": "source",
                    "uri": "git+https://github.com/acme/shop@refs/heads/main",
                    "digest": { "gitCommit": COMMIT },
                }])
            );
            assert_eq!(definition["externalParameters"]["component"], "web");
            assert_eq!(named.names(), NamedRepository::At(shop().address.unwrap()));
            assert_eq!(named.names_component(), Some(web()));

            let none = claim.clone().naming(&Origin::NONE, Some(&web()));
            assert_eq!(
                none.body["buildDefinition"]["resolvedDependencies"],
                json!([{
                    "name": "source",
                    "digest": { "gitCommit": COMMIT },
                    "annotations": { "repository": null },
                }])
            );
            assert_eq!(none.names(), NamedRepository::NoAddress);
        }
    }

    /// A test names its source and its component as a link does, and a rebuild
    /// in its own member of the summary.
    #[test]
    fn names_catalogued_test_and_rebuild_name_their_repository() {
        let result = crate::TestResult {
            result: crate::TestOutcome::Passed,
            suite: None,
            installation: None,
        };
        let test = result.claim(Digest::of(b"index"), Revision::new(COMMIT), None);
        let summary = json!({ REBUILD: { "revision": COMMIT } });
        for claim in [test, made(ClaimKind::Rebuild, summary)] {
            assert_eq!(claim.names(), NamedRepository::NotSaid);
            let named = back(&claim.clone().naming(&shop(), Some(&web()))).unwrap();
            assert_eq!(named.names(), NamedRepository::At(shop().address.unwrap()));
            assert_eq!(named.names_component(), Some(web()));
            assert_eq!(named.revision, claim.revision);
            let none = back(&claim.naming(&Origin::NONE, None)).unwrap();
            assert_eq!(none.names(), NamedRepository::NoAddress);
        }
    }

    /// A test holds `repository` at its entry `executor` too, as each in-toto
    /// Test Result does, null where there is none.
    #[test]
    fn names_catalogued_test_names_its_repository_at_its_executor() {
        let result = crate::TestResult {
            result: crate::TestOutcome::Passed,
            suite: None,
            installation: None,
        };
        let test = result.claim(Digest::of(b"index"), Revision::new(COMMIT), None);
        for (origin, address) in [
            (shop(), json!("https://github.com/acme/shop")),
            (Origin::NONE, json!(null)),
        ] {
            let named = test.clone().naming(&origin, Some(&web()));
            // Naming it again leaves one entry.
            let named = named.naming(&origin, Some(&web()));
            let entries = named.body["configuration"].as_array().unwrap();
            assert_eq!(entries.len(), 2);
            assert_eq!(
                entries[1],
                json!({ "name": "executor", "annotations": { "repository": address } })
            );
            assert_eq!(crate::TestResult::of(&named), Some(result.clone()));
        }

        // The executor alone names it where the source does not.
        let mut alone = test.clone();
        let entries = alone.body["configuration"].as_array_mut().unwrap();
        entries.push(json!({
            "name": "executor",
            "annotations": { "repository": "https://github.com/acme/shop" },
        }));
        assert_eq!(alone.names(), NamedRepository::At(shop().address.unwrap()));

        // One that is no address, or is another than the source's, is none.
        for wrong in [json!("acme/shop"), json!("https://github.com/acme/site")] {
            let mut named = test.clone().naming(&shop(), None);
            named.body["configuration"][1]["annotations"]["repository"] = wrong.clone();
            assert_eq!(crate::TestResult::of(&named), None, "{wrong}");
        }
    }

    /// A link names its source and its component at the material `source`, and
    /// its verdicts read as they did.
    #[test]
    fn names_catalogued_link_names_its_source() {
        let link = Link {
            index: Digest::of(b"index"),
            revision: Revision::new(COMMIT),
            verdicts: vec![Digest::of(b"passed"), Digest::of(b"failed")],
        };
        let claim = link.claim();
        {
            let named = claim.clone().naming(&shop(), Some(&web()));
            assert_eq!(
                named.body["materials"][0],
                json!({
                    "name": "source",
                    "uri": "git+https://github.com/acme/shop@refs/heads/main",
                    "digest": { "gitCommit": COMMIT },
                    "annotations": { "component": "web" },
                })
            );
            assert_eq!(Link::of(&named), Some(link.clone()));
            assert_eq!(named.names(), NamedRepository::At(shop().address.unwrap()));
            assert_eq!(named.names_component(), Some(web()));
            let none = claim.naming(&Origin::NONE, Some(&web()));
            assert_eq!(
                none.body["materials"][0]["annotations"],
                json!({ "component": "web", "repository": null })
            );
            assert_eq!(none.names(), NamedRepository::NoAddress);
        }
    }

    /// Another builder's source with no `uri`, and two sources, name nothing.
    #[test]
    fn names_catalogued_source_with_neither_names_nothing() {
        let mut record = slsa();
        let entries = |record: &Value| read(catalogue::PROVENANCE, record).unwrap().names();
        assert_eq!(entries(&record), NamedRepository::NotSaid);
        let at = "git+https://github.com/acme/shop@refs/heads/main";
        record["buildDefinition"]["resolvedDependencies"] = json!([
            { "name": "source", "uri": at },
            { "name": "source", "uri": at },
        ]);
        assert_eq!(entries(&record), NamedRepository::NotSaid);
        record["buildDefinition"]["resolvedDependencies"] =
            json!([{ "name": "source", "uri": "https://github.com/acme/shop" }]);
        assert_eq!(entries(&record), NamedRepository::NotSaid);
    }
}
