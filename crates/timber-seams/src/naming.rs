//! The repository and the component that a claim names, where each kind has
//! its place for them
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).
//!
//! A kind of timber's own names its repository as the member `repository`
//! of its body, null for none, under `https://timber.dev/claim/<kind>/v2`,
//! since the names change what counts
//! (a-reader-of-a-signed-claim-passes-over-a-member-it-does-not-know). A
//! build record and a link name it at the entry `source`, where SLSA and
//! in-toto have their place for it, at the same paths in the form of before
//! and in the catalogue's layout.

use serde_json::{json, Map, Value};

use crate::catalogue::{self, SOURCE};
use crate::{Address, Branch, Claim, ClaimKind, ComponentName, Link};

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NamedRepository {
    /// The claim says nothing of a repository, as each made before the
    /// names did.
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

/// Whether timber signs `kind` in a form of its own under the version of its
/// type that has the names: each kind that the catalogue carries none of, but
/// an acceptance, which timber signs none of, and a check, which no claim is
/// of.
pub(crate) fn is_own(kind: ClaimKind) -> bool {
    catalogue::type_that_stays(kind).is_some_and(|stays| stays.starts_with(catalogue::OWN))
}

/// The repository that `body`, of a kind of timber's own, names: not said
/// where it has no such member, and none where the member is neither null nor
/// an address.
pub(crate) fn of_own(body: &Value) -> Option<NamedRepository> {
    match body.get(REPOSITORY) {
        None => Some(NamedRepository::NotSaid),
        Some(Value::Null) => Some(NamedRepository::NoAddress),
        Some(named) => named
            .as_str()
            .and_then(Address::parse)
            .map(NamedRepository::At),
    }
}

impl Claim {
    /// The claim with its repository, as `origin` holds it, and its
    /// component, each where its kind has its place for it. A kind whose body
    /// holds its component already keeps it; a test and a rebuild name none,
    /// since the catalogue has no place for it.
    pub fn naming(mut self, origin: &Origin, component: Option<&ComponentName>) -> Claim {
        match self.kind {
            ClaimKind::Provenance => {
                name_build(&mut self.body, self.revision.as_str(), origin, component);
            }
            ClaimKind::Link => {
                if self.body.get("materials").is_none() {
                    let Some(Value::Object(whole)) = Link::of(&self).map(|l| catalogue::link(&l))
                    else {
                        return self;
                    };
                    self.body
                        .as_object_mut()
                        .expect("a link's body")
                        .extend(whole);
                }
                if let Some(source) = source_mut(&mut self.body["materials"]) {
                    name_source(source, origin);
                    if let Some(component) = component {
                        annotate(source, COMPONENT, json!(component));
                    }
                }
            }
            kind if is_own(kind) => {
                if let Some(body) = self.body.as_object_mut() {
                    body.insert(REPOSITORY.into(), json!(origin.address));
                    if let (ClaimKind::LayoutPolicy, Some(component)) = (kind, component) {
                        body.insert(COMPONENT.into(), json!(component));
                    }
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
            kind if is_own(kind) => return of_own(&self.body).unwrap_or(NamedRepository::NotSaid),
            _ => None,
        };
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

    /// The component that the claim names, none where it names none.
    pub fn names_component(&self) -> Option<ComponentName> {
        let named = match self.kind {
            ClaimKind::Provenance => &self.body["buildDefinition"]["externalParameters"][COMPONENT],
            ClaimKind::Link => &source(&self.body["materials"])?["annotations"][COMPONENT],
            ClaimKind::Promotion | ClaimKind::Report | ClaimKind::LayoutPolicy => {
                &self.body[COMPONENT]
            }
            _ => return None,
        };
        named.as_str().map(ComponentName::new)
    }
}

/// `body`, a build record's in either form, with its source's address and its
/// component at SLSA's places for them.
fn name_build(
    body: &mut Value,
    revision: &str,
    origin: &Origin,
    component: Option<&ComponentName>,
) {
    let Some(definition) = member(body, "buildDefinition", json!({})) else {
        return;
    };
    if let (Some(component), Some(external)) = (
        component,
        member(definition, "externalParameters", json!({})),
    ) {
        external[COMPONENT] = json!(component);
    }
    let Some(entries) = member(definition, "resolvedDependencies", json!([])) else {
        return;
    };
    if source(entries).is_none() {
        if let Some(entries) = entries.as_array_mut() {
            let made = json!({ "name": SOURCE, "digest": { "gitCommit": revision } });
            entries.insert(0, made);
        }
    }
    if let Some(source) = source_mut(entries) {
        name_source(source, origin);
    }
}

/// The member `name` of `within`, `given` where it has none; none where
/// `within` is no object.
fn member<'a>(within: &'a mut Value, name: &str, given: Value) -> Option<&'a mut Value> {
    Some(
        within
            .as_object_mut()?
            .entry(name.to_string())
            .or_insert(given),
    )
}

/// The one entry of `entries` named [`SOURCE`]; none where there is none, and
/// where there are several, since nothing tells one from the others.
fn source(entries: &Value) -> Option<&Value> {
    let mut named = entries.as_array()?.iter().filter(|e| e["name"] == SOURCE);
    named.next().filter(|_| named.next().is_none())
}

fn source_mut(entries: &mut Value) -> Option<&mut Value> {
    entries
        .as_array_mut()?
        .iter_mut()
        .find(|e| e["name"] == SOURCE)
}

/// `source` at the address and branch of `origin`, or annotated that its
/// repository has none: an entry with no `uri` alone could be another
/// builder's, or an older timber's.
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
    use crate::{
        BuildId, Digest, Envelope, FetchBody, PolicyChange, Promotion, Revision, Signature,
        SignerId, IN_TOTO, PREDICATES,
    };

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

    fn predicate_type(claim: &Claim) -> String {
        let statement: Value = serde_json::from_slice(&claim.payload()).unwrap();
        statement["predicateType"].as_str().unwrap().into()
    }

    const OWN: [ClaimKind; 6] = [
        ClaimKind::Promotion,
        ClaimKind::Report,
        ClaimKind::LayoutPolicy,
        ClaimKind::PolicyChange,
        ClaimKind::PolicyLanding,
        ClaimKind::Fetch,
    ];

    /// Each kind of timber's own that names its repository, or says that it
    /// has none, is signed under the second version of its type and reads
    /// back as it was made.
    #[test]
    fn names_own_kinds_are_signed_under_their_second_version() {
        for kind in OWN {
            for (origin, names) in [
                (shop(), NamedRepository::At(shop().address.unwrap())),
                (Origin::NONE, NamedRepository::NoAddress),
            ] {
                let claim = made(kind, json!({ "component": "web" })).naming(&origin, Some(&web()));
                assert_eq!(
                    predicate_type(&claim),
                    format!("https://timber.dev/claim/{kind}/v2")
                );
                let read = back(&claim).expect("a claim");
                assert_eq!(read, claim);
                assert_eq!(read.names(), names, "{kind}");
                assert!(read.names().said());
            }
            let unnamed = made(kind, json!({}));
            assert_eq!(predicate_type(&unnamed), format!("{PREDICATES}{kind}/v1"));
            assert_eq!(unnamed.names(), NamedRepository::NotSaid);
        }
    }

    #[test]
    fn names_own_reads_no_second_version_without_its_repository() {
        for kind in OWN {
            let v2 = format!("https://timber.dev/claim/{kind}/v2");
            let read = |body: Value| read(&v2, &json!({ "revision": COMMIT, "body": body }));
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
        for kind in ["acceptance", "check", "provenance", "link", "test"] {
            let v2 = format!("https://timber.dev/claim/{kind}/v2");
            assert_eq!(read(&v2, &json!({ "body": { "repository": null } })), None);
        }
    }

    /// Neither first version has the names, so a reader passes over such a
    /// member there.
    #[test]
    fn names_own_first_versions_name_nothing() {
        let body = json!({ "repository": "https://github.com/acme/shop", "component": "web" });
        for own in [PREDICATES, catalogue::OWN] {
            let read = read(
                &format!("{own}report/v1"),
                &json!({ "revision": COMMIT, "body": body }),
            )
            .unwrap();
            assert_eq!(read.names(), NamedRepository::NotSaid);
            assert_eq!(read.names_component(), Some(web()));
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

    /// The facts of a claim read the same with the names as without them.
    #[test]
    fn names_own_facts_read_as_without_them() {
        let held = include_str!("../tests/signed_before/promotion.json");
        let before = Claim::from_envelope(&Envelope::read(held.as_bytes()).unwrap()).unwrap();
        assert_eq!(before.names(), NamedRepository::NotSaid);
        let named = before.clone().naming(&shop(), None);
        assert_eq!(
            Promotion::of(&back(&named).unwrap()),
            Promotion::of(&before)
        );
        let held = include_str!("../tests/signed_before/fetch.json");
        let before = Claim::from_envelope(&Envelope::read(held.as_bytes()).unwrap()).unwrap();
        let named = back(&before.clone().naming(&Origin::NONE, None)).unwrap();
        assert_eq!(FetchBody::of(&named), FetchBody::of(&before));
        assert_eq!(named.revision, Revision::new(""));
        let held = include_str!("../tests/signed_before/policy_change.json");
        let before = Claim::from_envelope(&Envelope::read(held.as_bytes()).unwrap()).unwrap();
        let named = back(&before.clone().naming(&shop(), None)).unwrap();
        assert_eq!(PolicyChange::of(&named), PolicyChange::of(&before));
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

    /// A build record names its source and its component at SLSA's paths, in
    /// the form of before and in SLSA's layout, and an output's of before is
    /// still read as one of before.
    #[test]
    fn names_catalogued_build_record_has_slsas_places() {
        let before = Claim {
            build: Some(BuildId::new("b7e1")),
            ..made(ClaimKind::Provenance, json!({ "output": "web:package" }))
        };
        let stays = read(catalogue::PROVENANCE, &slsa()).unwrap();
        for claim in [before, stays] {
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

    /// The form of before stays the form of before with the names: its type,
    /// its revision and its build are its predicate's own.
    #[test]
    fn names_catalogued_body_of_before_reads_as_one_of_before() {
        for name in ["provenance", "provenance_notes", "link"] {
            let held = match name {
                "provenance" => include_str!("../tests/signed_before/provenance.json"),
                "provenance_notes" => include_str!("../tests/signed_before/provenance_notes.json"),
                _ => include_str!("../tests/signed_before/link.json"),
            };
            let before = Claim::from_envelope(&Envelope::read(held.as_bytes()).unwrap()).unwrap();
            let named = before.clone().naming(&shop(), Some(&web()));
            assert_eq!(predicate_type(&named), before.kind.predicate_type());
            let read = back(&named).unwrap();
            assert_eq!(read, named, "{name}");
            assert_eq!(
                (&read.revision, &read.build),
                (&before.revision, &before.build)
            );
            assert_eq!(
                read.names(),
                NamedRepository::At(shop().address.unwrap()),
                "{name}"
            );
            for (member, value) in before.body.as_object().unwrap() {
                assert_eq!(&read.body[member], value, "{name} {member}");
            }
            assert!(read.body.pointer("/buildDefinition/buildType").is_none());
            assert_eq!(Link::of(&read), Link::of(&before));
        }
    }

    /// A policy that a body of before names keeps its place beside the
    /// source.
    #[test]
    fn names_catalogued_policy_of_a_build_record_is_kept() {
        let policy = json!({ "name": "policy", "digest": { "sha256": "ab" } });
        let claim = made(
            ClaimKind::Provenance,
            json!({ "buildDefinition": { "resolvedDependencies": [policy] } }),
        )
        .naming(&shop(), Some(&web()));
        let entries = &claim.body["buildDefinition"]["resolvedDependencies"];
        assert_eq!(entries[0]["name"], "source");
        assert_eq!(entries[1], policy);
        assert_eq!(entries.as_array().unwrap().len(), 2);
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
        let stays = read(catalogue::LINK, &catalogue::link(&link)).unwrap();
        for claim in [link.claim(), stays] {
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
