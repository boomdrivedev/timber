//! Each claim held to what it is read for, over the fake signer: every
//! claim here is by one listed key, so what decides is its names alone.

use std::cell::Cell;

use serde_json::json;
use timber_fakes::form::{ran, run_for, signed_by};
use timber_fakes::FakeSigner;
use timber_seams::{
    Branch, BuildId, Check, Link, Origin, Outcome, RepositoryName, Revision, SignerId, Took,
};

use super::*;
use crate::told::{result_by, Recorded};

const SHOP: &str = "https://github.com/acme/shop";
const SITE: &str = "https://github.com/acme/site";
const STORE: &str = "https://github.com/acme/store";

fn address(text: &str) -> Address {
    Address::parse(text).unwrap()
}

fn at(text: &str) -> Origin {
    Origin {
        address: Some(address(text)),
        branch: Some(Branch::new("main")),
    }
}

fn web() -> ComponentName {
    ComponentName::new("web")
}

fn index() -> Digest {
    Digest::of(b"the index")
}

/// The kinds that `builder`'s listing may claim.
const KINDS: [ClaimKind; 9] = [
    ClaimKind::Provenance,
    ClaimKind::Link,
    ClaimKind::LayoutPolicy,
    ClaimKind::Promotion,
    ClaimKind::Report,
    ClaimKind::PolicyChange,
    ClaimKind::PolicyLanding,
    ClaimKind::Fetch,
    ClaimKind::Verdict,
];

fn builder() -> NamedSigner {
    let listed = json!({
        "id": "builder",
        "verified_by": "builder's key",
        "kinds": KINDS,
        "checks": ["test"],
    });
    serde_json::from_value(listed).unwrap()
}

/// A claim of `kind` whose maker has not named its repository.
fn claim(kind: ClaimKind) -> Claim {
    let revision = Revision::new("4f2a9c1");
    if kind == ClaimKind::Link {
        let link = Link {
            index: index(),
            revision,
            verdicts: vec![],
        };
        return link.claim();
    }
    // A build record of timber's own type, since another builder's is asked
    // no name.
    let body = match kind {
        ClaimKind::Provenance => json!({
            "buildDefinition": {
                "buildType": OUTPUT_BUILD,
                "resolvedDependencies": [timber_seams::catalogue::source(&revision)],
            },
        }),
        _ => json!({}),
    };
    Claim {
        subject: index(),
        kind,
        revision,
        build: None,
        body,
    }
}

/// A claim of `kind` of `web` that names `origin`. A move and a report hold
/// their component in their own bodies.
fn named(kind: ClaimKind, origin: &Origin, component: &str) -> Claim {
    let mut claim = claim(kind);
    if matches!(kind, ClaimKind::Promotion | ClaimKind::Report) {
        claim.body["component"] = json!(component);
    }
    claim.naming(origin, Some(&ComponentName::new(component)))
}

/// `claim` as `builder` signs it, and the signers bound.
fn signed(claim: &Claim) -> (Envelope, Vec<Box<dyn Signer>>) {
    let fake = FakeSigner::new();
    fake.naming(timber_fakes::Naming::Kept);
    fake.hold(&SignerId::new("builder"));
    let envelope = fake.sign(claim, &SignerId::new("builder")).unwrap();
    (envelope, vec![Box::new(fake)])
}

/// `claim`, by `builder`, told for the component `web` of `repository`.
fn told(claim: &Claim, repository: &dyn Repository) -> SeamResult<Told> {
    let (envelope, bound) = signed(claim);
    let web = web();
    let read_for = ReadFor {
        repository,
        component: Some(&web),
    };
    let told = tell_for(
        &bound,
        &[builder()],
        &claim.subject,
        &envelope,
        Some(claim.kind),
        &read_for,
    )?;
    Ok(told.0)
}

/// `acme/shop`, and a panic where its store is asked.
fn shop() -> Own<impl Asked> {
    Own::of((
        || Ok(Some(address(SHOP))),
        || panic!("the store is asked for a claim that names the present address"),
    ))
}

fn shop_that_holds(taken: Taken) -> Own<impl Asked> {
    Own::of((|| Ok(Some(address(SHOP))), move || Ok(taken.clone())))
}

/// What a store holds: `claims`, in order, under `acme/<root>`.
fn holds(root: &str, claims: &[&Claim]) -> Taken {
    let root = RepositoryName {
        owner: "acme".into(),
        name: root.into(),
    };
    let held: Vec<(ClaimKind, Envelope)> = claims.iter().map(|c| (c.kind, signed(c).0)).collect();
    Taken::of(held.iter().map(|(kind, envelope)| Took {
        root: &root,
        kind: *kind,
        envelope,
    }))
}

/// The kinds of timber's own signing that are held to their repository.
const HELD: [ClaimKind; 7] = [
    ClaimKind::Provenance,
    ClaimKind::Link,
    ClaimKind::LayoutPolicy,
    ClaimKind::Promotion,
    ClaimKind::Report,
    ClaimKind::PolicyChange,
    ClaimKind::PolicyLanding,
];

#[test]
fn a_claim_that_names_the_present_address_and_component_counts_and_asks_no_store() {
    for kind in HELD {
        let told = told(&named(kind, &at(SHOP), "web"), &shop()).unwrap();
        assert!(told.counts, "{kind:?}: {:?}", told.misnamed);
        assert_eq!(told.misnamed, None);
    }
}

#[test]
fn a_claim_for_another_repository_is_told_as_made_and_not_counted() {
    for kind in HELD {
        let claim = named(kind, &at(SITE), "web");
        let told = told(&claim, &shop_that_holds(Taken::default())).unwrap();
        assert!(!told.counts, "{kind:?}");
        assert_eq!(told.made_by, Some(SignerId::new("builder")));
        assert_eq!(
            told.misnamed,
            Some(Misnamed::Repository {
                named: address(SITE),
                read_for: SHOP.into(),
            })
        );
        let words = told.is_misnamed().unwrap().to_string();
        assert!(words.contains(told.envelope.as_str()), "{words}");
    }
}

#[test]
fn a_claim_for_another_component_counts_for_nothing() {
    for kind in HELD.into_iter().filter(|kind| has_a_component(*kind)) {
        let told = told(&named(kind, &at(SHOP), "lib"), &shop()).unwrap();
        assert!(!told.counts, "{kind:?}");
        assert_eq!(
            told.misnamed,
            Some(Misnamed::Component {
                named: ComponentName::new("lib"),
                read_for: web(),
            })
        );
    }
    let unsaid = claim(ClaimKind::Provenance).naming(&at(SHOP), None);
    let told = told(&unsaid, &shop()).unwrap();
    assert!(told.counts, "one that names no component names no other");
}

#[test]
fn a_claim_that_says_there_is_no_address_counts_only_where_there_is_none() {
    let trial = Own::of((|| Ok(None), || Ok(Taken::default())));
    for kind in HELD {
        let claim = named(kind, &Origin::NONE, "web");
        assert_eq!(
            told(&claim, &shop()).unwrap().misnamed,
            Some(Misnamed::NoAddress {
                read_for: SHOP.into(),
            }),
            "{kind:?}"
        );
        assert!(told(&claim, &trial).unwrap().counts, "{kind:?}");
    }
}

#[test]
fn a_claim_that_names_an_earlier_address_counts() {
    let renamed = |taken: Taken| Own::of((|| Ok(Some(address(STORE))), move || Ok(taken.clone())));
    let of_shop = named(ClaimKind::Promotion, &at(SHOP), "web");
    let of_site = named(ClaimKind::Promotion, &at(SITE), "web");
    let held = holds("shop", &[&of_shop]);
    assert!(told(&of_shop, &renamed(held.clone())).unwrap().counts);
    assert!(!told(&of_site, &renamed(held)).unwrap().counts);
    // A claim of another project that reached the store makes no address.
    let strayed = holds("shop", &[&of_site]);
    assert!(!told(&of_site, &renamed(strayed)).unwrap().counts);
}

#[test]
fn what_cannot_be_read_counts_nothing_and_refuses_nothing() {
    let out_of_reach = |what: &str| {
        SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            what,
            Some("the disk is gone".into()),
        )
    };
    let asked = Cell::new(0);
    let shop = Own::of((
        || Ok(Some(address(SHOP))),
        || {
            asked.set(asked.get() + 1);
            Err(out_of_reach("the addresses"))
        },
    ));
    let claim = named(ClaimKind::Promotion, &at(SITE), "web");
    for _ in 0..2 {
        let not = told(&claim, &shop).unwrap_err();
        assert!(matches!(not, SeamError::Unreadable(_)), "{not}");
        assert!(not.to_string().contains("the disk is gone"), "{not}");
    }
    assert_eq!(asked.get(), 2, "an answer that is none is asked again");
    let nowhere = Own::of((|| Err(out_of_reach("the address")), || Ok(Taken::default())));
    let claim = named(ClaimKind::Promotion, &at(SHOP), "web");
    assert!(told(&claim, &nowhere).is_err());
}

#[test]
fn the_store_is_asked_once_for_every_claim() {
    let asked = Cell::new(0);
    let shop = Own::of((
        || Ok(Some(address(SHOP))),
        || {
            asked.set(asked.get() + 1);
            Ok(Taken::default())
        },
    ));
    for _ in 0..3 {
        let of_site = named(ClaimKind::Report, &at(SITE), "web");
        assert!(!told(&of_site, &shop).unwrap().counts);
    }
    assert_eq!(asked.get(), 1);
}

#[test]
fn another_builders_build_record_and_a_fetch_are_held_to_no_name() {
    let mut theirs = claim(ClaimKind::Provenance);
    theirs.body = json!({ "buildDefinition": {
        "buildType": "https://actions.github.io/buildtypes/workflow/v1",
        "resolvedDependencies": [
            { "name": "source", "uri": format!("git+{SITE}@refs/heads/main") },
        ],
    } });
    assert!(told(&theirs, &shop()).unwrap().counts);
    for build in [OUTPUT_BUILD, NOTES_BUILD] {
        theirs.body["buildDefinition"]["buildType"] = json!(build);
        let own = shop_that_holds(Taken::default());
        assert!(!told(&theirs, &own).unwrap().counts, "{build}");
    }
    let fetch = claim(ClaimKind::Fetch).naming(&Origin::NONE, None);
    assert!(told(&fetch, &shop()).unwrap().counts);
}

/// A run that `builder` signed as the merge queue does, whose statement names
/// `origin`, or nothing where that is none, told for `repository`.
fn told_of_a_run(origin: Option<&Origin>, repository: &dyn Repository) -> Told {
    let fake = FakeSigner::new();
    fake.hold(&SignerId::new("builder"));
    let run = ran("4f2a9c1", "b7e1", &[("test", Outcome::Pass)]);
    let mut run = serde_json::from_slice(&run).unwrap();
    match origin {
        Some(origin) => run = run_for(origin.address.as_ref(), run),
        None => {
            let executor = &mut run["predicate"]["configuration"][1]["annotations"];
            executor.as_object_mut().unwrap().remove("repository");
        }
    }
    let envelope = signed_by("builder", serde_json::to_vec(&run).unwrap());
    result_by(
        &[Box::new(fake)],
        &[builder()],
        repository,
        Recorded {
            signer: &SignerId::new("builder"),
            check: &Check::new("test"),
            build: &BuildId::new("b7e1"),
            outcome: Outcome::Pass,
            envelope: &envelope,
            replays: &[],
        },
    )
    .unwrap()
}

/// A result counts only for a move that names the same address: an earlier
/// address of the repository, which counts in a move and a build record, is
/// none of a result's, but beside a move that names that same address.
#[test]
fn a_merge_queues_result_of_an_earlier_address_counts_beside_that_address_alone() {
    let mut moved = claim(ClaimKind::Promotion);
    moved = moved.naming(&at(SHOP), Some(&web()));
    let store = || Ok(holds("shop", &[&moved]));
    let renamed = Own::of((|| Ok(Some(address(STORE))), store));
    assert_eq!(renamed.has(&address(SHOP)), Ok(true));

    let told = told_of_a_run(Some(&at(SHOP)), &renamed);
    assert!(!told.counts);
    let another = |named: &str, read_for: &str| {
        Some(Misnamed::Repository {
            named: address(named),
            read_for: read_for.into(),
        })
    };
    assert_eq!(told.misnamed, another(SHOP, STORE));
    assert!(told_of_a_run(Some(&at(STORE)), &renamed).counts);

    let before = Beside::of(&renamed, NamedRepository::At(address(SHOP)));
    assert!(told_of_a_run(Some(&at(SHOP)), &before).counts);
    let told = told_of_a_run(Some(&at(STORE)), &before);
    assert_eq!(told.misnamed, another(STORE, SHOP));
    // A move that names another project takes no result with it.
    let foreign = Beside::of(&renamed, NamedRepository::At(address(SITE)));
    assert!(!told_of_a_run(Some(&at(SITE)), &foreign).counts);
}

#[test]
fn a_merge_queues_result_counts_for_its_own_repository_alone() {
    let own = shop_that_holds(Taken::default());
    let told = told_of_a_run(Some(&at("https://github.com/Acme/Shop")), &own);
    assert_eq!((told.counts, told.misnamed), (true, None));
    let read_for = || SHOP.to_string();
    for (origin, why) in [
        (
            Some(at(SITE)),
            Misnamed::Repository {
                named: address(SITE),
                read_for: read_for(),
            },
        ),
        (
            Some(Origin::NONE),
            Misnamed::NoAddress {
                read_for: read_for(),
            },
        ),
        (
            None,
            Misnamed::NotNamed {
                read_for: read_for(),
            },
        ),
    ] {
        let told = told_of_a_run(origin.as_ref(), &own);
        assert!(!told.counts, "{why:?}");
        assert_eq!(told.made_by, Some(SignerId::new("builder")));
        let words = told.is_misnamed().unwrap().to_string();
        assert!(words.contains("signed result"), "{words}");
        assert_eq!(told.misnamed, Some(why));
    }
}

/// A repository with no address, on a computer whose own merge queue signs as
/// this names.
struct Trial(&'static str);

impl Asked for Trial {
    fn address(&self) -> SeamResult<Option<Address>> {
        Ok(None)
    }

    fn taken(&self) -> SeamResult<Taken> {
        Ok(Taken::default())
    }

    fn signed_here(&self, result: &Envelope, _: timber_seams::SignedAs) -> SeamResult<bool> {
        Ok(result.sole().is_some_and(|s| s.signer.as_str() == self.0))
    }
}

/// A repository with no address counts the run that says so where this
/// computer's own key signed it, and still none that names no repository or
/// another.
#[test]
fn a_merge_queues_result_of_no_address_counts_by_this_computers_own_key_alone() {
    let none = Own::of(Trial("builder"));
    assert!(told_of_a_run(Some(&Origin::NONE), &none).counts);
    assert!(!told_of_a_run(None, &none).counts);
    assert!(!told_of_a_run(Some(&at(SITE)), &none).counts);

    for elsewhere in [Own::of(Trial("another")), Own::of(Trial(""))] {
        let told = told_of_a_run(Some(&Origin::NONE), &elsewhere);
        assert!(!told.counts);
        assert_eq!(told.misnamed, Some(Misnamed::NotSignedHere));
    }
    let untaught = Own::of((|| Ok(None), || Ok(Taken::default())));
    assert!(!told_of_a_run(Some(&Origin::NONE), &untaught).counts);
}

/// One whose signer the policy does not list is asked no name, so its words
/// say what is wrong with it first.
#[test]
fn a_claim_that_no_listed_signer_made_is_asked_no_name() {
    let claim = named(ClaimKind::Promotion, &at(SITE), "web");
    let (envelope, bound) = signed(&claim);
    let mut other = builder();
    other.id = SignerId::new("other");
    let (web, shop) = (web(), shop());
    let read_for = ReadFor {
        repository: &shop,
        component: Some(&web),
    };
    let (told, made) = tell_for(
        &bound,
        &[other],
        &claim.subject,
        &envelope,
        Some(claim.kind),
        &read_for,
    )
    .unwrap();
    assert!(!told.counts && made.is_none());
    assert_eq!(told.misnamed, None);
}

#[test]
fn a_refusal_names_the_claim_and_both_repositories() {
    let (envelope, _) = signed(&named(ClaimKind::Promotion, &at(SITE), "web"));
    let shop = shop_that_holds(Taken::default());
    let read_for = ReadFor {
        repository: &shop,
        component: None,
    };
    let words = held(&envelope, &read_for).unwrap_err().to_string();
    for named in [envelope.digest().as_str(), SHOP, SITE] {
        assert!(words.contains(named), "{words}");
    }
}
