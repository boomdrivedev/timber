//! The layouts' group: a checkout's layouts rendered from the store with
//! the versions its lockfiles pin, each under a stacked policy, the
//! consumer's written layout line, else its publisher's, else the given,
//! each claim read through the signers the consumer's file names for it,
//! else through the signers the host trusts, holding only what the policy
//! admits, a laptop's lockfile's versions among them; a refusal answered
//! naming the claim found wanting, a layout that cannot be refreshed
//! answering what it holds, and the host's record of each layout, rebuilt
//! when deleted (a-layout-holds-only-versions-its-policy-satisfies,
//! every-record-is-readable-with-no-timber-process-running,
//! a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim,
//! the-host-binds-its-seams-in-one-file); a manifest's range held at the
//! newest admitted version within it, and what each held version requires
//! held through every level
//! (the-core-closes-a-layout-through-the-projection-and-the-store); and a
//! version a served layout lacks rendered into it on the request under
//! the same policy, at the served address the core spells
//! (one-serving-process-answers-a-host,
//! an-address-a-client-records-names-no-host-and-no-owner); and a pin
//! neither name holds read through the host's pull-through cache, fetched
//! once from the upstream it binds, kept as one artifact with its fetch
//! claim before its upstream name, and judged under the policy for
//! upstream packages
//! (timber-reads-public-packages-through-a-pull-through-cache).

use std::fs;
use std::path::Path;

use serde_json::{json, Value};
use timber_core::render::{Kept, Refreshed};
use timber_core::{
    layout_address, layout_policy_body, miss, CheckoutSynced, HeldPin, MissAsk, PinAnswer,
    PolicyOf, RangeAnswer, Refresh, RepositoryName, Under,
};
use timber_fakes::{Fault, StoreOp, Times};
use timber_seams::{
    upstream_name, Artifact, AskedOf, Asker, Audience, Checksum, ClaimKind, Digest, Ecosystem,
    EcosystemName, NamedSigner, Pinned, Range, Required, RequiredClaim, Requirement, Revision,
    SeamError, SeamResult, SignerId, Store, Upstream, Version, Why,
};

use crate::world::{chuck, FakeWorld, CHUCK, FILE, HOST};
use crate::{ok, Scenario};

pub const GROUP: &str = "layouts";

pub fn scenarios() -> Vec<Scenario<FakeWorld>> {
    vec![
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a lockfile's versions and no other",
            plays: Some("S4"),
            cites: &[50],
            run: a_lockfiles_versions_and_no_other,
        },
        Scenario {
            name: "no lockfile, no layout",
            plays: None,
            cites: &[50],
            run: no_lockfile_no_layout,
        },
        Scenario {
            name: "a pin the store does not name",
            plays: None,
            cites: &[51],
            run: a_pin_the_store_does_not_name,
        },
        Scenario {
            name: "the consumer's written line at its landed revision",
            plays: None,
            cites: &[113],
            run: the_consumers_written_line_at_its_landed_revision,
        },
        Scenario {
            name: "the publisher's policy through the host's trust",
            plays: None,
            cites: &[113],
            run: the_publishers_policy_through_the_hosts_trust,
        },
        Scenario {
            name: "the publisher's above the consumer's given",
            plays: None,
            cites: &[113],
            run: the_publishers_above_the_consumers_given,
        },
        Scenario {
            name: "the given where neither writes one",
            plays: None,
            cites: &[47, 113],
            run: the_given_where_neither_writes_one,
        },
        Scenario {
            name: "the given admits what a counted move reached",
            plays: None,
            cites: &[47, 113],
            run: the_given_admits_what_a_counted_move_reached,
        },
        Scenario {
            name: "a version refused naming its claim",
            plays: None,
            cites: &[47, 99],
            run: a_version_refused_naming_its_claim,
        },
        Scenario {
            name: "a version refused after it was held",
            plays: None,
            cites: &[47],
            run: a_version_refused_after_it_was_held,
        },
        Scenario {
            name: "a layout that cannot be refreshed",
            plays: None,
            cites: &[51],
            run: a_layout_that_cannot_be_refreshed,
        },
        Scenario {
            name: "the record deleted and rebuilt",
            plays: None,
            cites: &[61, 62, 63],
            run: the_record_deleted_and_rebuilt,
        },
        Scenario {
            name: "a consumer's file reads under its own signers alone",
            plays: None,
            cites: &[47, 113],
            run: a_consumers_file_reads_under_its_own_signers_alone,
        },
        Scenario {
            name: "a claim the file names no signer for read through the host's trust",
            plays: None,
            cites: &[47, 113, 118],
            run: a_claim_the_file_names_no_signer_for_read_through_the_hosts_trust,
        },
        Scenario {
            name: "the newest admitted within a range",
            plays: None,
            cites: &[137],
            run: the_newest_admitted_within_a_range,
        },
        Scenario {
            name: "a pinned version's dependencies, two levels down",
            plays: None,
            cites: &[137],
            run: a_pinned_versions_dependencies_two_levels_down,
        },
        Scenario {
            name: "a miss rendered beside what the layout holds",
            plays: None,
            cites: &[115, 50, 47],
            run: a_miss_rendered_beside_what_the_layout_holds,
        },
        Scenario {
            name: "a refused miss",
            plays: None,
            cites: &[99, 115],
            run: a_refused_miss,
        },
        Scenario {
            name: "the served address",
            plays: None,
            cites: &[114, 49],
            run: the_served_address,
        },
        Scenario {
            name: "a promotion that names no kind over the fakes",
            plays: None,
            cites: &[47, 9],
            run: a_promotion_that_names_no_kind_over_the_fakes,
        },
        Scenario {
            name: "a ci promotion counted as its move over the fakes",
            plays: None,
            cites: &[47, 9],
            run: a_ci_promotion_counted_as_its_move_over_the_fakes,
        },
        Scenario {
            name: "a person promotion counted as its move over the fakes",
            plays: None,
            cites: &[47, 9],
            run: a_person_promotion_counted_as_its_move_over_the_fakes,
        },
        Scenario {
            name: "a first fetch over the fakes",
            plays: None,
            cites: &[3, 4, 47],
            run: a_first_fetch_over_the_fakes,
        },
        Scenario {
            name: "a kept package over the fakes",
            plays: None,
            cites: &[3],
            run: a_kept_package_over_the_fakes,
        },
        Scenario {
            name: "the owner's name first over the fakes",
            plays: None,
            cites: &[51],
            run: the_owners_name_first_over_the_fakes,
        },
        Scenario {
            name: "no upstream bound over the fakes",
            plays: None,
            cites: &[51],
            run: no_upstream_bound_over_the_fakes,
        },
    ]
}

/// The signer of main's CI job, whose promotion, attached to the index a
/// counted move reached, the layouts' policies require.
const MAIN: &str = "main";

/// `id` named for `kinds`, verified by its own key.
fn named(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
    NamedSigner {
        id: SignerId::new(id),
        verified_by: format!("{id}'s key"),
        kinds: kinds.to_vec(),
        checks: vec![],
        root: None,
        installations: None,
        machines: None,
    }
}

/// A promotion by main's CI job's signer.
fn promotion() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(MAIN, &[ClaimKind::Promotion])],
        asked_of: AskedOf::Every,
    }
}

/// Provenance by the host's signer.
fn provenance() -> RequiredClaim {
    RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![named(HOST, &[ClaimKind::Provenance])],
        asked_of: AskedOf::Every,
    }
}

/// The signers a host trusts, its own among them, each with no claim of
/// its own to make: the consumer allows each the claim it reads through
/// it.
fn trusts(ids: &[&str]) -> Vec<NamedSigner> {
    ids.iter().map(|id| named(id, &[])).collect()
}

/// The world's head landed with no verdict, and the consumer's file
/// writing at it a layout line requiring `claims`, where it has one.
fn landed(world: &FakeWorld, claims: Option<Vec<RequiredClaim>>) -> Revision {
    world.land(&world.head, &[]);
    if let Some(claims) = claims {
        world.fakes.policy.require_at(
            &world.head,
            Audience::Layout,
            Required::Layout {
                claims,
                given: false,
                signers: vec![],
            },
        );
    }
    world.head.clone()
}

/// The consumer's file at `revision` naming `signers` and writing no
/// layout line, so the policy answers its given, requiring `claims`.
fn given_at(
    world: &FakeWorld,
    revision: &Revision,
    claims: Vec<RequiredClaim>,
    signers: Vec<NamedSigner>,
) {
    world.fakes.policy.require_at(
        revision,
        Audience::Layout,
        Required::Layout {
            claims,
            given: true,
            signers,
        },
    );
}

/// `version` of `site` held in the store under its `artifact/` name; and,
/// where `moved`, main's promotion attached to its index, a move each
/// apply counts (a-given-layout-admits-what-a-counted-move-reached).
fn site(world: &FakeWorld, version: &str, moved: bool) -> (Digest, Artifact) {
    let (index, artifact) = world.artifact(FILE, "site", version);
    if moved {
        world.attach_counted_promotion(&index, version, MAIN);
    }
    (index, artifact)
}

/// The publisher's layout policy requiring `claims`, by `signer`,
/// attached to `index`.
fn publishers(world: &FakeWorld, index: &Digest, claims: &[RequiredClaim], signer: &str) {
    world.attach(
        index,
        ClaimKind::LayoutPolicy,
        layout_policy_body(claims),
        signer,
    );
}

/// The clone synced for `revision` at `when` on a host trusting `trusted`.
fn synced(
    world: &FakeWorld,
    revision: &Revision,
    when: u64,
    trusted: &[NamedSigner],
) -> CheckoutSynced {
    ok(world.sync_checkout(revision, when, trusted), "the sync")
}

/// The one layout of `synced`, the file projection's, rendered now.
fn refreshed(synced: &CheckoutSynced) -> &Refreshed {
    match synced.layouts.as_slice() {
        [(ecosystem, Ok(Refresh::Refreshed(layout)))] if ecosystem.as_str() == FILE => layout,
        other => panic!("the sync answered the layouts {other:?}, not one rendered"),
    }
}

/// The one layout of `synced`, left as it was.
fn kept(synced: &CheckoutSynced) -> &Kept {
    match synced.layouts.as_slice() {
        [(_, Ok(Refresh::Kept(layout)))] => layout,
        other => panic!("the sync answered the layouts {other:?}, not one left as it was"),
    }
}

/// The pin of `site` at `version` in `layout`.
fn pin<'a>(layout: &'a Refreshed, version: &str) -> &'a PinAnswer {
    layout
        .pins
        .iter()
        .find(|p| p.pin.version.as_str() == version)
        .unwrap_or_else(|| panic!("the layout names no pin of {version}: {layout:?}"))
}

/// The claim `pin` was found wanting and the signers it was checked
/// against.
fn wanting(pin: &PinAnswer) -> (RequiredClaim, Vec<SignerId>) {
    match &pin.answer {
        Err(SeamError::Refused(r)) => match &r.why {
            Why::VersionWanting {
                wanting, checked, ..
            } => (wanting.clone(), checked.clone()),
            other => panic!("{:?} was refused for {other:?}", pin.pin),
        },
        other => panic!("{:?} answered {other:?}, not refused", pin.pin),
    }
}

/// The artifacts each render of the file projection was given, by digest,
/// one list per render, in order.
fn renders(world: &FakeWorld) -> Vec<Vec<Digest>> {
    world.fakes.projections[&Ecosystem::new(FILE)]
        .renders()
        .into_iter()
        .map(|(_, artifacts)| artifacts.into_iter().map(|a| a.digest).collect())
        .collect()
}

fn a_lockfiles_versions_and_no_other(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let one = site(world, "1.0.0", true);
    let two = site(world, "1.1.0", true);
    let three = site(world, "1.2.0", true);
    world.lockfile(FILE, &[("site", "1.0.0"), ("site", "1.1.0")]);
    let since = world.fakes.store.calls().len();
    let synced = synced(world, &revision, 1, &[]);

    let layout = refreshed(&synced);
    for (version, (index, artifact)) in [("1.0.0", &one), ("1.1.0", &two)] {
        let held = pin(layout, version)
            .answer
            .as_ref()
            .unwrap_or_else(|not| panic!("site {version} answered {not:?}, not held"));
        assert_eq!(
            (held.index.as_ref(), &held.artifact),
            (Some(index), &artifact.digest),
            "site {version} is held at other digests than its name resolves to"
        );
    }
    assert_eq!(
        renders(world).last(),
        Some(&vec![one.1.digest.clone(), two.1.digest.clone()]),
        "the layout holds other versions than the lockfile pins"
    );
    let asked: String = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.given.to_string())
        .collect();
    for about in ["1.2.0", three.0.as_str(), three.1.digest.as_str()] {
        assert!(
            !asked.contains(about),
            "the store was asked about the version no lockfile pins: {about}"
        );
    }
    let relative = Path::new(&layout.at)
        .strip_prefix(&world.repo().path)
        .unwrap_or_else(|_| panic!("the layout at {} is outside the checkout", layout.at));
    assert_eq!(
        relative,
        Path::new(".timber/layouts/file"),
        "the layout's place names more than the checkout"
    );
    assert_eq!(
        world.repo().changes(),
        Vec::<String>::new(),
        "the layout shows in the checkout's status"
    );
}

fn no_lockfile_no_layout(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    site(world, "1.0.0", true);
    let synced = synced(world, &revision, 1, &[]);
    assert_eq!(
        synced.layouts,
        [],
        "a projection with no lockfile has a layout"
    );
    assert_eq!(world.fakes.policy.calls(), [], "the policy was asked");
    assert_eq!(renders(world), Vec::<Vec<Digest>>::new());
    assert!(
        !world.layouts().path(&Ecosystem::new(FILE)).exists(),
        "a layout of no lockfile was recorded"
    );
}

fn a_pin_the_store_does_not_name(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    site(world, "1.0.0", true);
    world.lockfile(FILE, &[("site", "1.0.0"), ("left-pad", "1.3.0")]);
    let synced = synced(world, &revision, 1, &[]);
    let layout = refreshed(&synced);
    assert!(
        pin(layout, "1.0.0").answer.is_ok(),
        "the family version answered {:?}",
        pin(layout, "1.0.0").answer
    );
    match &pin(layout, "1.3.0").answer {
        Err(SeamError::Absent(a)) => assert!(
            a.what.contains("artifact/file/left-pad@1.3.0"),
            "the third-party pin's absence names {:?}",
            a.what
        ),
        other => panic!("the third-party pin answered {other:?}, not absent"),
    }
    assert!(
        !layout
            .pins
            .iter()
            .any(|p| matches!(p.answer, Err(SeamError::Refused(_)))),
        "a pin was refused: {layout:?}"
    );
}

fn the_consumers_written_line_at_its_landed_revision(world: &FakeWorld) {
    world.fakes.policy.require(
        Audience::Layout,
        Required::Layout {
            claims: vec![],
            given: false,
            signers: vec![],
        },
    );
    let revision = landed(world, Some(vec![promotion()]));
    let (index, _) = site(world, "1.0.0", false);
    publishers(world, &index, &[], MAIN);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    let synced = synced(world, &revision, 1, &trusts(&[MAIN]));

    let layout = refreshed(&synced);
    assert_eq!(
        layout.policy,
        Under::Own {
            revision: revision.clone()
        }
    );
    let refused = pin(layout, "1.0.0");
    assert_eq!(
        refused.policy,
        Some(PolicyOf::Own {
            revision: revision.clone()
        }),
        "the version was judged under another policy than the consumer's line"
    );
    assert_eq!(wanting(refused).0, promotion());
    let asked: Vec<_> = world
        .fakes
        .policy
        .calls()
        .into_iter()
        .map(|c| (c.given["revision"].clone(), c.given["audience"].clone()))
        .collect();
    assert_eq!(
        asked,
        [(json!(revision), json!("layout"))],
        "the policy was asked other than once for layouts at the landed revision"
    );
}

fn the_publishers_policy_through_the_hosts_trust(world: &FakeWorld) {
    let revision = landed(world, None);
    let main_or_box = RequiredClaim {
        kind: ClaimKind::Promotion,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![
            named(MAIN, &[ClaimKind::Promotion]),
            named("box", &[ClaimKind::Promotion]),
        ],
        asked_of: AskedOf::Every,
    };
    let (by_main, _) = site(world, "1.0.0", true);
    publishers(world, &by_main, std::slice::from_ref(&main_or_box), MAIN);
    publishers(world, &by_main, &[], "stranger");
    let (by_box, _) = site(world, "1.1.0", false);
    publishers(world, &by_box, std::slice::from_ref(&main_or_box), MAIN);
    world.attach_promotion(&by_box, "1.1.0", Some(Asker::Ci), "box");
    world.lockfile(FILE, &[("site", "1.0.0"), ("site", "1.1.0")]);
    let synced = synced(world, &revision, 1, &trusts(&[MAIN]));

    let layout = refreshed(&synced);
    let held = pin(layout, "1.0.0");
    assert!(
        held.answer.is_ok(),
        "the version under its trusted publisher's policy answered {:?}",
        held.answer
    );
    assert_eq!(
        held.policy,
        Some(PolicyOf::Publisher {
            revision: world.start.clone()
        }),
        "the version was judged under another policy than its trusted publisher's"
    );
    let (claim, checked) = wanting(pin(layout, "1.1.0"));
    assert_eq!(claim.kind, ClaimKind::Promotion);
    assert_eq!(
        checked,
        [SignerId::new(MAIN)],
        "a required claim counted through a signer the host does not trust"
    );
    let strangers = world
        .fakes
        .store
        .claims_of(&by_main)
        .expect("the index's claims")
        .iter()
        .filter(|e| e.sole().is_some_and(|s| s.signer.as_str() == "stranger"))
        .count();
    assert_eq!(strangers, 1, "the untrusted signer's claim was not kept");
}

fn the_publishers_above_the_consumers_given(world: &FakeWorld) {
    let revision = landed(world, None);
    given_at(world, &revision, vec![promotion()], promotion().signers);
    let (published, artifact) = site(world, "1.0.0", false);
    publishers(world, &published, &[provenance()], MAIN);
    world.attach(&artifact.digest, ClaimKind::Provenance, json!({}), HOST);
    site(world, "1.1.0", true);
    world.lockfile(FILE, &[("site", "1.0.0"), ("site", "1.1.0")]);
    let synced = synced(world, &revision, 1, &trusts(&[MAIN, HOST]));

    let layout = refreshed(&synced);
    assert_eq!(
        layout.policy,
        Under::Publisher,
        "the consumer's given was read as a layout line it writes"
    );
    let publishers = pin(layout, "1.0.0");
    assert!(
        publishers.answer.is_ok(),
        "the version under its trusted publisher's policy answered {:?}",
        publishers.answer
    );
    assert_eq!(
        publishers.policy,
        Some(PolicyOf::Publisher {
            revision: world.start.clone()
        }),
        "the consumer's given was laid above its publisher's policy"
    );
    let givens = pin(layout, "1.1.0");
    assert!(
        givens.answer.is_ok(),
        "the version under the consumer's given answered {:?}",
        givens.answer
    );
    assert_eq!(
        givens.policy,
        Some(PolicyOf::Given {
            revision: Some(revision)
        }),
        "a version with no publisher's policy was judged under another than the consumer's given"
    );
}

fn the_given_where_neither_writes_one(world: &FakeWorld) {
    let revision = landed(world, None);
    let (index, _) = site(world, "1.0.0", true);
    world.lockfile(FILE, &[("site", "1.0.0")]);

    let trusting = synced(world, &revision, 1, &trusts(&[MAIN]));
    let held = pin(refreshed(&trusting), "1.0.0");
    assert!(
        held.answer.is_ok(),
        "the version a move its host trusts reached answered {:?}",
        held.answer
    );
    assert_eq!(
        held.policy,
        Some(PolicyOf::Given { revision: None }),
        "the version was judged under another policy than the given"
    );
    let path = world.layouts().path(&Ecosystem::new(FILE));
    let text = fs::read_to_string(&path).expect("the record is a file a reader opens");
    let record: Value = serde_json::from_str(&text).expect("the record is JSON");
    assert_eq!(record["held"][0]["index"], json!(index));
    assert_eq!(
        record["held"][0]["policy"],
        json!({ "given": { "revision": null } }),
        "the record names another policy than the given with no revision"
    );

    let trusting_none = synced(world, &revision, 2, &[]);
    let (claim, checked) = wanting(pin(refreshed(&trusting_none), "1.0.0"));
    assert_eq!(
        (claim.kind, claim.check),
        (ClaimKind::Promotion, None),
        "a host that trusts no signer refused naming another claim than the promotion"
    );
    assert_eq!(checked, [], "a host that trusts no signer checked one");
    assert_eq!(
        renders(world).last(),
        Some(&vec![]),
        "a version no signer the host trusts moved was rendered"
    );
}

/// The given policy for layouts requiring a promotion by `ci`: a version
/// a move by `ci` reached is held, and one carrying only an acceptance by
/// `ci` is refused naming the promotion, the acceptance counting for
/// nothing (a-given-layout-admits-what-a-counted-move-reached).
fn the_given_admits_what_a_counted_move_reached(world: &FakeWorld) {
    let revision = landed(world, None);
    let ci = named("ci", &[ClaimKind::Promotion]);
    let by_ci = RequiredClaim {
        signers: vec![ci.clone()],
        ..promotion()
    };
    given_at(world, &revision, vec![by_ci.clone()], vec![ci]);
    let (moved, artifact) = site(world, "1.0.0", false);
    world.attach_counted_promotion(&moved, "1.0.0", "ci");
    let (accepted, _) = site(world, "1.1.0", false);
    world.attach(&accepted, ClaimKind::Acceptance, Value::Null, "ci");
    world.lockfile(FILE, &[("site", "1.0.0"), ("site", "1.1.0")]);
    let synced = synced(world, &revision, 1, &[]);
    let layout = refreshed(&synced);

    let held = pin(layout, "1.0.0");
    assert!(
        held.answer.is_ok(),
        "the version a move by ci reached answered {:?}",
        held.answer
    );
    assert_eq!(
        held.policy,
        Some(PolicyOf::Given {
            revision: Some(revision.clone())
        }),
        "the version was judged under another policy than the consumer's given"
    );
    let (claim, checked) = wanting(pin(layout, "1.1.0"));
    assert_eq!(
        claim, by_ci,
        "the version an acceptance alone reached was refused naming another claim"
    );
    assert_eq!(
        checked,
        [SignerId::new("ci")],
        "the promotion was checked against another signer than ci"
    );
    assert_eq!(
        renders(world),
        [vec![artifact.digest]],
        "the render was given other than the version a move reached"
    );
}

fn a_version_refused_naming_its_claim(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion(), provenance()]));
    let (index, artifact) = site(world, "1.0.0", false);
    world.attach(&artifact.digest, ClaimKind::Provenance, json!({}), HOST);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    let synced = synced(world, &revision, 1, &[]);
    match &pin(refreshed(&synced), "1.0.0").answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::VersionWanting {
                version: artifact.meta.clone(),
                index,
                wanting: promotion(),
                checked: vec![SignerId::new(MAIN)],
            },
            "the refusal names another version, index, claim or signers"
        ),
        other => panic!("the version lacking a promotion answered {other:?}"),
    }
    assert_eq!(
        renders(world),
        [Vec::<Digest>::new()],
        "the render was given the refused version"
    );
}

fn a_version_refused_after_it_was_held(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let (_, artifact) = site(world, "1.0.0", true);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    let first = synced(world, &revision, 1, &[]);
    assert!(pin(refreshed(&first), "1.0.0").answer.is_ok());

    let since = world
        .repo()
        .commit(&[("site/index.html", "<p>again</p>")], "fix: again");
    world.repo().push();
    world.land(&since, &[]);
    world.fakes.policy.require_at(
        &since,
        Audience::Layout,
        Required::Layout {
            claims: vec![promotion(), provenance()],
            given: false,
            signers: vec![],
        },
    );
    let again = synced(world, &since, 2, &[]);
    assert_eq!(wanting(pin(refreshed(&again), "1.0.0")).0, provenance());
    assert_eq!(
        renders(world),
        [vec![artifact.digest], vec![]],
        "the version refused now stayed in the layout"
    );
}

fn a_layout_that_cannot_be_refreshed(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let (index, _) = site(world, "1.0.0", true);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    synced(world, &revision, 1_767_225_600, &[]);
    world.fakes.store.fault(
        StoreOp::Resolve,
        Fault::Unreadable("connection refused".into()),
        Times::UntilHealed,
    );
    let synced = synced(world, &revision, 1_767_312_000, &[]);

    let layout = kept(&synced);
    let holds: Vec<(&str, &Digest)> = layout
        .holds
        .iter()
        .filter_map(|h| Some((h.version.as_str(), h.index.as_ref()?)))
        .collect();
    assert_eq!(
        holds,
        [("1.0.0", &index)],
        "the answer names other versions"
    );
    assert_eq!(layout.rendered_at, Some(1_767_225_600));
    assert_eq!(layout.policy, Some(Under::Own { revision }));
    assert!(
        matches!(&layout.because, SeamError::Unreadable(u) if u.said.as_deref() == Some("connection refused")),
        "the answer carries other words than the store's: {:?}",
        layout.because
    );
    assert_eq!(
        renders(world).len(),
        1,
        "the projection was asked to render"
    );
    let answer = serde_json::to_string(&synced).expect("the answer is JSON");
    assert!(
        !answer.contains("\"refused\""),
        "an unreachable store's answer names a refusal: {answer}"
    );
}

fn the_record_deleted_and_rebuilt(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let (held, _) = site(world, "1.0.0", true);
    let (refused, _) = site(world, "1.1.0", false);
    world.lockfile(FILE, &[("site", "1.0.0"), ("site", "1.1.0")]);
    synced(world, &revision, 1, &[]);

    let layouts = world.layouts();
    let path = layouts.path(&Ecosystem::new(FILE));
    assert!(
        path.starts_with(world.history().git_dir()),
        "the record at {} is outside the checkout's git directory",
        path.display()
    );
    let read = || -> Value {
        let text = fs::read_to_string(&path).expect("the record is a file a reader opens");
        serde_json::from_str(&text).expect("the record is JSON")
    };
    let mut first = read();
    assert_eq!(first["held"][0]["index"], json!(held));
    assert_eq!(first["refused"][0]["index"], json!(refused));
    assert_eq!(first["refused"][0]["wanting"], json!(promotion()));
    assert_eq!(first["policy"], json!({ "own": { "revision": revision } }));
    assert_eq!(first["rendered_at"], 1);

    fs::remove_dir_all(layouts.dir()).expect("the record is deleted");
    synced(world, &revision, 2, &[]);
    let mut again = read();
    assert_eq!(
        (first["rendered_at"].take(), again["rendered_at"].take()),
        (json!(1), json!(2))
    );
    assert_eq!(again, first, "the record was rebuilt to another state");
    let renders = renders(world);
    assert_eq!(
        renders[0], renders[1],
        "the layout was rebuilt to other files"
    );
}

/// A consumer whose file names signers reads under its file alone, the
/// host's trusted signers read for no claim its file names one for.
fn a_consumers_file_reads_under_its_own_signers_alone(world: &FakeWorld) {
    let revision = landed(world, None);
    let main = named(MAIN, &[ClaimKind::Promotion]);
    let curator = named("curator", &[ClaimKind::LayoutPolicy]);
    given_at(
        world,
        &revision,
        vec![promotion()],
        vec![main.clone(), curator.clone()],
    );
    let (by_box, _) = site(world, "1.0.0", false);
    world.attach_promotion(&by_box, "1.0.0", Some(Asker::Ci), "box");
    let (by_main, _) = site(world, "1.1.0", true);
    publishers(world, &by_main, &[provenance()], "box");
    let (curated, artifact) = site(world, "1.2.0", false);
    let host_or_box = RequiredClaim {
        kind: ClaimKind::Provenance,
        check: None,
        installation: None,
        suite: None,
        soak_time: None,
        signers: vec![
            named(HOST, &[ClaimKind::Provenance]),
            named("box", &[ClaimKind::Provenance]),
        ],
        asked_of: AskedOf::Every,
    };
    publishers(world, &curated, &[host_or_box], "curator");
    world.attach(&artifact.digest, ClaimKind::Provenance, json!({}), HOST);
    world.lockfile(
        FILE,
        &[("site", "1.0.0"), ("site", "1.1.0"), ("site", "1.2.0")],
    );
    let synced = synced(world, &revision, 1, &trusts(&["box"]));
    let layout = refreshed(&synced);

    let (claim, checked) = wanting(pin(layout, "1.0.0"));
    assert_eq!(claim.kind, ClaimKind::Promotion);
    assert_eq!(
        checked,
        [SignerId::new(MAIN)],
        "the promotion was read through the host's trust beside the signer the file names"
    );
    let held = pin(layout, "1.1.0");
    assert!(
        held.answer.is_ok(),
        "the version a move by the file's signer reached answered {:?}",
        held.answer
    );
    assert_eq!(
        held.policy,
        Some(PolicyOf::Given {
            revision: Some(revision.clone())
        }),
        "a layout-policy claim by a signer the file does not name for one counted"
    );
    let curated = pin(layout, "1.2.0");
    assert_eq!(
        curated.policy,
        Some(PolicyOf::Publisher {
            revision: world.start.clone()
        }),
        "the layout-policy claim by the signer the file names for one did not count"
    );
    let (claim, checked) = wanting(curated);
    assert_eq!(claim.kind, ClaimKind::Provenance);
    assert_eq!(
        checked,
        [SignerId::new("box")],
        "provenance, which the file names no signer for, was read through another than the host's trust"
    );
}

/// A claim the consumer's file names no signer for is read through the
/// host's trusted signers, its own among them, so a host consumes what
/// it published and moved itself, in a run of its workflow or by a key of its
/// own; a signer the file lets claim provenance
/// alone reads no promotion (the-host-binds-its-seams-in-one-file).
fn a_claim_the_file_names_no_signer_for_read_through_the_hosts_trust(world: &FakeWorld) {
    let revision = landed(world, None);
    let laptop = named("laptop", &[ClaimKind::Provenance]);
    given_at(
        world,
        &revision,
        vec![RequiredClaim {
            kind: ClaimKind::Promotion,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![],
            asked_of: AskedOf::Every,
        }],
        vec![laptop],
    );
    let (by_laptop, _) = site(world, "1.0.0", false);
    world.attach_promotion(&by_laptop, "1.0.0", Some(Asker::Ci), "laptop");
    let (by_host, _) = site(world, "1.1.0", false);
    world.attach_counted_promotion(&by_host, "1.1.0", HOST);
    // The computer's version is of this repository, which landed its revision.
    world.fakes.landing.land(&world.main, &world.start);
    world.by_key("studio");
    let (by_key, artifact) = site(world, "1.2.0", false);
    world.attach_promotion_made_in(&by_key, "1.2.0", Some(Asker::Ci), "studio", None);
    world.attach_provenance_made_in(&artifact.digest, "studio", None);
    world.lockfile(
        FILE,
        &[("site", "1.0.0"), ("site", "1.1.0"), ("site", "1.2.0")],
    );
    let synced = synced(world, &revision, 1, &trusts(&[HOST, MAIN, "studio"]));
    let layout = refreshed(&synced);

    let (claim, checked) = wanting(pin(layout, "1.0.0"));
    assert_eq!(
        (claim.kind, checked),
        (
            ClaimKind::Promotion,
            vec![
                SignerId::new(HOST),
                SignerId::new(MAIN),
                SignerId::new("studio")
            ]
        ),
        "the promotion was read through the file's one publisher, not the host's trust"
    );
    for version in ["1.1.0", "1.2.0"] {
        let held = pin(layout, version);
        assert!(
            held.answer.is_ok(),
            "{version}, which the host moved itself, answered {:?}",
            held.answer
        );
        assert_eq!(
            held.policy,
            Some(PolicyOf::Given {
                revision: Some(revision.clone())
            })
        );
    }
}

/// `name` by `range`, as a manifest declares it and a held version's
/// manifest requires it.
fn requirement(name: &str, range: &str) -> Requirement {
    Requirement {
        name: EcosystemName::new(name),
        range: Range::new(range),
    }
}

/// `version` of `name` held in the store under its `artifact/` name, the
/// main's promotion attached to its index where `moved`, a move each
/// apply counts.
fn family(world: &FakeWorld, name: &str, version: &str, moved: bool) -> (Digest, Artifact) {
    let (index, artifact) = world.artifact(FILE, name, version);
    if moved {
        world.attach_counted_promotion(&index, version, MAIN);
    }
    (index, artifact)
}

/// The clone's manifest declares `ranges` for names no lockfile pins, so
/// the file projection's pinned answers them
/// (the-core-closes-a-layout-through-the-projection-and-the-store).
fn declares(world: &FakeWorld, ranges: &[Requirement]) {
    world.fakes.projections[&Ecosystem::new(FILE)]
        .ranges(&world.repo().path.display().to_string(), ranges);
}

/// A range is held at the newest version within it the policy admits,
/// the store's listing read and the projection answering which of it is
/// within the range, newest first; a newer version within it the policy
/// refuses is answered with its claim, and a version outside it is never
/// judged
/// (the-core-closes-a-layout-through-the-projection-and-the-store,
/// an-artifacts-name-points-at-its-versions-index,
/// a-layout-holds-only-versions-its-policy-satisfies).
fn the_newest_admitted_within_a_range(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    site(world, "1.0.0", true);
    let (_, held) = site(world, "1.1.0", true);
    site(world, "1.2.0", false);
    let outside = site(world, "2.0.0", true);
    declares(world, &[requirement("site", "1")]);
    let since = world.fakes.store.calls().len();
    let synced = synced(world, &revision, 1, &[]);

    let layout = refreshed(&synced);
    assert_eq!(
        renders(world).last(),
        Some(&vec![held.digest.clone()]),
        "the layout holds other versions than the newest admitted within the range"
    );
    assert_eq!(
        layout.ranges,
        [RangeAnswer {
            range: requirement("site", "1"),
            by: None,
            answer: Ok(Some(Version::new("1.1.0"))),
        }],
        "the answer names the range otherwise than held at 1.1.0 from the manifest"
    );
    let refused = layout
        .asked
        .iter()
        .find(|a| a.pin.version.as_str() == "1.2.0")
        .unwrap_or_else(|| panic!("the answer names no 1.2.0 judged: {layout:?}"));
    assert_eq!(wanting(refused).0, promotion());
    let asked: String = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.given.to_string())
        .collect();
    for about in ["site@2.0.0", outside.0.as_str(), outside.1.digest.as_str()] {
        assert!(
            !asked.contains(about),
            "the version outside the range was judged: {about}"
        );
    }
    assert!(
        !layout
            .asked
            .iter()
            .any(|a| a.pin.version.as_str() == "2.0.0"),
        "the answer names the version outside the range as judged"
    );
}

/// What a pinned version requires is held by the same rule, and what
/// that one requires in turn, each range answered with the held version
/// that required it
/// (the-core-closes-a-layout-through-the-projection-and-the-store).
fn a_pinned_versions_dependencies_two_levels_down(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let projection = &world.fakes.projections[&Ecosystem::new(FILE)];
    let (_, app) = family(world, "app", "1.0.0", true);
    family(world, "lib", "1.0.0", true);
    let (_, lib) = family(world, "lib", "1.1.0", true);
    let (_, base) = family(world, "base", "0.3.0", true);
    projection.manifest(&app.digest, &[requirement("lib", "^1")]);
    projection.manifest(&lib.digest, &[requirement("base", "0.3")]);
    world.lockfile(FILE, &[("app", "1.0.0")]);
    let synced = synced(world, &revision, 1, &[]);

    let layout = refreshed(&synced);
    assert_eq!(
        renders(world).last(),
        Some(&vec![app.digest, lib.digest, base.digest]),
        "the layout holds other versions than the pin and what it requires, two levels down"
    );
    let by = |name: &str, version: &str| {
        Some(Pinned {
            name: EcosystemName::new(name),
            version: Version::new(version),
        })
    };
    assert_eq!(
        layout.ranges,
        [
            RangeAnswer {
                range: requirement("lib", "^1"),
                by: by("app", "1.0.0"),
                answer: Ok(Some(Version::new("1.1.0"))),
            },
            RangeAnswer {
                range: requirement("base", "0.3"),
                by: by("lib", "1.1.0"),
                answer: Ok(Some(Version::new("0.3.0"))),
            },
        ],
        "the answer names a range otherwise than with the version that required it"
    );
}

/// The world's file layout asked by a served layout's client for `site`
/// at `version`, on `revision`, at `when`, on a host trusting none.
fn missed(world: &FakeWorld, revision: &Revision, version: &str, when: u64) -> SeamResult<HeldPin> {
    let ask = MissAsk {
        branch: world.main.clone(),
        revision: revision.clone(),
        ecosystem: Ecosystem::new(FILE),
        tree: world.repo().path.clone(),
        pin: Pinned {
            name: EcosystemName::new("site"),
            version: Version::new(version),
        },
        trusted: vec![],
        when,
        upstreams: Default::default(),
        fetcher: None,
    };
    miss(&world.seams(), &world.history(), &world.layouts(), &ask)
}

/// The versions the world's file layout's record holds, in its order.
fn recorded(world: &FakeWorld) -> Vec<String> {
    ok(world.layouts().read(&Ecosystem::new(FILE)), "the record")
        .held
        .iter()
        .map(|h| h.version.to_string())
        .collect()
}

fn a_miss_rendered_beside_what_the_layout_holds(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let one = site(world, "1.0.0", true);
    let two = site(world, "1.1.0", true);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    synced(world, &revision, 1, &[]);
    let since = world.fakes.store.calls().len();

    let held = ok(missed(world, &revision, "1.1.0", 2), "the miss");
    assert_eq!(
        (held.index.as_ref(), &held.artifact),
        (Some(&two.0), &two.1.digest),
        "the miss held site 1.1.0 at other digests than its name resolves to"
    );
    assert_eq!(
        renders(world).last(),
        Some(&vec![one.1.digest.clone(), two.1.digest.clone()]),
        "the projection was not asked to render both versions"
    );
    assert_eq!(recorded(world), ["1.0.0", "1.1.0"]);
    let asked: String = world.fakes.store.calls()[since..]
        .iter()
        .map(|c| c.given.to_string())
        .collect();
    for about in ["1.0.0", one.0.as_str(), one.1.digest.as_str()] {
        assert!(
            !asked.contains(about),
            "the miss asked the store about the version the layout holds: {about}"
        );
    }
}

fn a_refused_miss(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    site(world, "1.0.0", true);
    site(world, "1.2.0", false);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    synced(world, &revision, 1, &[]);
    let record = fs::read(world.layouts().path(&Ecosystem::new(FILE))).expect("the record");
    let rendered = renders(world).len();

    match missed(world, &revision, "1.2.0", 2) {
        Err(SeamError::Refused(r)) => match &r.why {
            Why::VersionWanting { wanting, .. } => assert_eq!(
                wanting,
                &promotion(),
                "the miss named another claim as wanting"
            ),
            other => panic!("the miss was refused for {other:?}"),
        },
        other => panic!("a miss whose index lacks a promotion answered {other:?}"),
    }
    assert_eq!(
        renders(world).len(),
        rendered,
        "the projection was asked to render a refused miss"
    );
    assert_eq!(
        fs::read(world.layouts().path(&Ecosystem::new(FILE))).expect("the record"),
        record,
        "a refused miss wrote the record"
    );
}

fn the_served_address(world: &FakeWorld) {
    let ecosystem = Ecosystem::new(FILE);
    let addresses: Vec<String> = [
        "https://example.com/agentplot/consumer.git",
        "git@example.com:agentplot/consumer",
    ]
    .into_iter()
    .map(|remote| {
        let repository = RepositoryName::from_remote(remote)
            .unwrap_or_else(|| panic!("{remote} names no owner and name"));
        layout_address(&repository, &ecosystem)
    })
    .collect();
    let address = format!("http://127.0.0.1:7420/agentplot/consumer/{FILE}/");
    assert_eq!(addresses, [address.clone(), address.clone()]);

    let revision = landed(world, Some(vec![promotion()]));
    site(world, "1.0.0", true);
    world.lockfile(FILE, &[("site", "1.0.0")]);
    let synced = synced(world, &revision, 1, &[]);
    assert_eq!(
        synced.served.get(&ecosystem),
        Some(&Ok(address)),
        "the sync named its served layout at another address"
    );
}

/// The given policy for layouts requiring a promotion by `ci`: of three
/// versions, the one whose promotion names `ci` as its asker's kind is
/// held, and the ones whose promotion by `ci` names no kind, or whose
/// claim of the promotion's kind is no promotion's, are each refused
/// naming the promotion (offering-is-never-trusting).
fn a_promotion_that_names_no_kind_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, None);
    let ci = named("ci", &[ClaimKind::Promotion]);
    let by_ci = RequiredClaim {
        signers: vec![ci.clone()],
        ..promotion()
    };
    given_at(world, &revision, vec![by_ci.clone()], vec![ci]);
    let (named_ci, artifact) = site(world, "1.0.0", false);
    world.attach_counted_promotion(&named_ci, "1.0.0", "ci");
    let (kindless, _) = site(world, "1.1.0", false);
    let no_kind = world.attach_promotion(&kindless, "1.1.0", None, "ci");
    let (bodiless, _) = site(world, "1.2.0", false);
    world.attach(&bodiless, ClaimKind::Promotion, Value::Null, "ci");
    world.lockfile(
        FILE,
        &[("site", "1.0.0"), ("site", "1.1.0"), ("site", "1.2.0")],
    );
    let synced = synced(world, &revision, 1, &[]);
    let layout = refreshed(&synced);

    let held = pin(layout, "1.0.0");
    assert!(
        held.answer.is_ok(),
        "the version a promotion naming ci reached answered {:?}",
        held.answer
    );
    assert_eq!(
        held.policy,
        Some(PolicyOf::Given {
            revision: Some(revision.clone())
        }),
        "the version was judged under another policy than the consumer's given"
    );
    for version in ["1.1.0", "1.2.0"] {
        let (claim, checked) = wanting(pin(layout, version));
        assert_eq!(
            (claim, checked),
            (by_ci.clone(), vec![SignerId::new("ci")]),
            "{version} was refused naming another claim or signers"
        );
    }
    match &pin(layout, "1.1.0").answer {
        Err(SeamError::Refused(r)) => assert!(
            r.said
                .as_deref()
                .is_some_and(|words| words.contains(no_kind.digest().as_str())
                    && words.contains("names no asker's kind")),
            "the refusal does not name the promotion that names no kind: {:?}",
            r.said
        ),
        other => panic!("the version a kindless promotion reached answered {other:?}"),
    }
    assert_eq!(
        renders(world),
        [vec![artifact.digest]],
        "the render was given other than the version a promotion naming ci reached"
    );
}

/// The words beside `pin`'s refusal, none where it has none.
fn said(pin: &PinAnswer) -> String {
    match &pin.answer {
        Err(SeamError::Refused(r)) => r.said.clone().unwrap_or_default(),
        other => panic!("{:?} answered {other:?}, not refused", pin.pin),
    }
}

/// The given policy for layouts requiring a promotion by `main`, the
/// clone synced for `main`: of four versions whose indexes carry a
/// promotion by `main` naming `ci`, the one made in a run on `main` whose
/// artifact carries `main`'s provenance made in that run is held; the
/// same move with its artifact carrying no such provenance, one made in
/// no run, and one made in a run on `dev` are each refused naming the
/// promotion, the words naming why, as the check of a move words it
/// (a-given-layout-admits-what-a-counted-move-reached,
/// a-channel-move-is-signed-by-whoever-makes-it).
fn a_ci_promotion_counted_as_its_move_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, None);
    given_at(
        world,
        &revision,
        vec![promotion()],
        vec![named(MAIN, &[ClaimKind::Promotion])],
    );
    let on_main = world.on_main();
    let on_dev = timber_seams::Ran {
        branch: Some(timber_seams::Branch::new("dev")),
        revision: world.start.clone(),
    };
    let (_, held) = site(world, "1.0.0", true);
    let (unbuilt, unbuilt_artifact) = site(world, "1.1.0", false);
    world.attach_promotion_made_in(&unbuilt, "1.1.0", Some(Asker::Ci), MAIN, Some(&on_main));
    for (version, ran) in [("1.2.0", None), ("1.3.0", Some(&on_dev))] {
        let (index, artifact) = site(world, version, false);
        world.attach_promotion_made_in(&index, version, Some(Asker::Ci), MAIN, ran);
        world.attach_provenance_made_in(&artifact.digest, MAIN, Some(&on_main));
    }
    world.lockfile(
        FILE,
        &[
            ("site", "1.0.0"),
            ("site", "1.1.0"),
            ("site", "1.2.0"),
            ("site", "1.3.0"),
        ],
    );
    let synced = synced(world, &revision, 1, &[]);
    let layout = refreshed(&synced);

    let counted = pin(layout, "1.0.0");
    assert!(
        counted.answer.is_ok(),
        "the version main's workflow moved in a run on main with its build record answered {:?}",
        counted.answer
    );
    assert_eq!(
        counted.policy,
        Some(PolicyOf::Given {
            revision: Some(revision.clone())
        })
    );
    for (version, why) in [
        (
            "1.1.0",
            format!(
                "the artifact {} has no build record made in a run on main",
                unbuilt_artifact.digest
            ),
        ),
        ("1.2.0", "main's move was made in no run".to_string()),
        ("1.3.0", "main's move was made in a run on dev".to_string()),
    ] {
        let refused = pin(layout, version);
        let (claim, checked) = wanting(refused);
        assert_eq!(
            (claim.kind, checked),
            (ClaimKind::Promotion, vec![SignerId::new(MAIN)]),
            "{version} was refused naming another claim or signers"
        );
        let words = said(refused);
        assert!(
            words.contains(&why),
            "{version}'s refusal does not say {why}: {words}"
        );
    }
    assert_eq!(
        renders(world),
        [vec![held.digest]],
        "the render was given other than the version a counted move reached"
    );
}

/// The given policy for layouts whose file names `chuck`, a member under
/// `acme`, and `desk`, listed by a host key, for promotion: of two
/// versions whose indexes carry a promotion naming `person`, neither
/// artifact carrying a provenance made in a run, the one `chuck` signed
/// is held, and the one `desk` signed is refused naming the promotion,
/// the words naming `desk` and that a person's move is signed by a member
/// (a-given-layout-admits-what-a-counted-move-reached,
/// offering-is-never-trusting).
fn a_person_promotion_counted_as_its_move_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, None);
    let desk = NamedSigner {
        verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv desk@laptop".into(),
        ..named("desk", &[ClaimKind::Promotion])
    };
    let by_the_file = RequiredClaim {
        signers: vec![],
        ..promotion()
    };
    given_at(world, &revision, vec![by_the_file], vec![chuck(), desk]);
    let (by_chuck, held) = site(world, "1.0.0", false);
    world.attach_promotion_made_in(&by_chuck, "1.0.0", Some(Asker::Person), CHUCK, None);
    let (by_desk, _) = site(world, "1.1.0", false);
    world.attach_promotion_made_in(&by_desk, "1.1.0", Some(Asker::Person), "desk", None);
    world.lockfile(FILE, &[("site", "1.0.0"), ("site", "1.1.0")]);
    let synced = synced(world, &revision, 1, &[]);
    let layout = refreshed(&synced);

    let counted = pin(layout, "1.0.0");
    assert!(
        counted.answer.is_ok(),
        "the version a member's yes moved answered {:?}",
        counted.answer
    );
    let refused = pin(layout, "1.1.0");
    let (claim, checked) = wanting(refused);
    assert_eq!(
        (claim.kind, checked),
        (
            ClaimKind::Promotion,
            vec![SignerId::new(CHUCK), SignerId::new("desk")]
        ),
        "the host key's move was refused naming another claim or signers"
    );
    let words = said(refused);
    assert!(
        words.contains("desk signed a person's move")
            && words.contains("a person's move is signed by a member"),
        "the refusal does not name desk as no member: {words}"
    );
    assert_eq!(
        renders(world),
        [vec![held.digest]],
        "the render was given other than the version a member's yes moved"
    );
}

/// The upstream the host binds for the file projection's ecosystem.
const UPSTREAM: &str = "https://upstream.test/registry";

/// `name` `version` set to be served by [`UPSTREAM`] as `bytes`, with their
/// own checksum; the pin.
fn served(world: &FakeWorld, name: &str, version: &str, bytes: &[u8]) -> Pinned {
    let pinned = Pinned {
        name: EcosystemName::new(name),
        version: Version::new(version),
    };
    world.fakes.projections[&Ecosystem::new(FILE)].upstream_serves(
        &Upstream::new(UPSTREAM),
        &pinned,
        bytes,
        &format!("{UPSTREAM}/{name}/{version}"),
        Checksum::Sha256(Digest::of(bytes).hex().to_string()),
    );
    pinned
}

/// Every fetch the file projection was asked, in order.
fn fetches(world: &FakeWorld) -> Vec<(Upstream, Pinned)> {
    world.fakes.projections[&Ecosystem::new(FILE)].fetches()
}

/// The clone synced for `revision` at `when` on a host binding
/// [`UPSTREAM`] for the file projection's ecosystem and trusting its own
/// signer.
fn pulled(world: &FakeWorld, revision: &Revision, when: u64) -> CheckoutSynced {
    ok(
        world.sync_pulling(
            revision,
            when,
            &trusts(&[HOST]),
            FILE,
            &Upstream::new(UPSTREAM),
        ),
        "the sync",
    )
}

/// A host binding an upstream syncs a pin the store holds under neither
/// name: the projection is asked to fetch it once, the store puts its
/// bytes, its artifact and its fetch claim before the upstream name is
/// made, and the pin is held under the given for upstream packages
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn a_first_fetch_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let left_pad = served(world, "left-pad", "1.3.0", b"left-pad 1.3.0");
    world.lockfile(FILE, &[("left-pad", "1.3.0")]);
    let since = world.fakes.store.calls().len();
    let synced = pulled(world, &revision, 1);
    let layout = refreshed(&synced);
    let answer = pin(layout, "1.3.0");
    let held = answer
        .answer
        .as_ref()
        .unwrap_or_else(|not| panic!("left-pad 1.3.0 answered {not:?}, not held"));
    assert_eq!(
        answer.policy,
        Some(PolicyOf::UpstreamGiven {
            revision: Some(revision.clone())
        }),
        "the public package was judged under another policy"
    );
    assert_eq!(answer.fetched, Some(Upstream::new(UPSTREAM)));
    assert_eq!(
        fetches(world),
        [(Upstream::new(UPSTREAM), left_pad.clone())],
        "the projection was not asked once to fetch left-pad 1.3.0"
    );
    let name = upstream_name(&Ecosystem::new(FILE), &left_pad.name, &left_pad.version);
    let writes: Vec<(StoreOp, Value)> = world.fakes.store.calls()[since..]
        .iter()
        .filter(|c| {
            matches!(
                c.op,
                StoreOp::PutBytes
                    | StoreOp::PutArtifact
                    | StoreOp::PutCopy
                    | StoreOp::Attach
                    | StoreOp::Name
            )
        })
        .map(|c| (c.op, c.given["name"].clone()))
        .collect();
    assert_eq!(
        writes,
        [
            (StoreOp::PutBytes, Value::Null),
            (StoreOp::PutArtifact, Value::Null),
            (StoreOp::Attach, Value::Null),
            (StoreOp::Name, json!(name)),
        ],
        "the fetch kept its package in another order"
    );
    assert_eq!(
        world.fakes.store.resolve(&name),
        Ok(held.artifact.clone()),
        "the upstream name is not at the kept artifact"
    );
    assert_eq!(held.upstream, Some(name));
    assert_eq!(
        held.index, None,
        "a public package was held through an index"
    );
}

/// The same checkout synced again reads the pin through its upstream
/// name, and the projection is asked to fetch nothing
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn a_kept_package_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    served(world, "left-pad", "1.3.0", b"left-pad 1.3.0");
    world.lockfile(FILE, &[("left-pad", "1.3.0")]);
    let first = pulled(world, &revision, 1);
    let kept = pin(refreshed(&first), "1.3.0").answer.clone();
    let asked = fetches(world).len();
    let again = pulled(world, &revision, 2);
    let answer = pin(refreshed(&again), "1.3.0");
    assert_eq!(answer.answer, kept, "the kept package was read otherwise");
    assert_eq!(answer.fetched, None, "the second sync fetched");
    assert_eq!(
        fetches(world).len(),
        asked,
        "the projection was asked to fetch a kept package"
    );
}

/// A pin the store holds under the owner's name is judged through its
/// index, its upstream name unresolved and the projection asked to fetch
/// nothing, though the host binds an upstream that serves it
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn the_owners_name_first_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    let (index, artifact) = site(world, "1.0.0", true);
    let ours = served(world, "site", "1.0.0", b"a public site 1.0.0");
    world.lockfile(FILE, &[("site", "1.0.0")]);
    let since = world.fakes.store.calls().len();
    let synced = pulled(world, &revision, 1);
    let held = pin(refreshed(&synced), "1.0.0")
        .answer
        .clone()
        .unwrap_or_else(|not| panic!("site 1.0.0 answered {not:?}, not held"));
    assert_eq!(
        (held.index.as_ref(), &held.artifact, held.upstream.as_ref()),
        (Some(&index), &artifact.digest, None),
        "the owner's package was not held through its index"
    );
    let name = upstream_name(&Ecosystem::new(FILE), &ours.name, &ours.version);
    assert!(
        !world.fakes.store.calls()[since..]
            .iter()
            .any(|c| c.op == StoreOp::Resolve && c.given["name"] == json!(name)),
        "the upstream name of an owner's package was resolved"
    );
    assert_eq!(fetches(world), [], "the projection was asked to fetch");
}

/// A host binding no upstream syncs a pin the store holds under neither
/// name: it is absent, the projection asked to fetch nothing, and the sync
/// answers no refusal
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn no_upstream_bound_over_the_fakes(world: &FakeWorld) {
    let revision = landed(world, Some(vec![promotion()]));
    served(world, "left-pad", "1.3.0", b"left-pad 1.3.0");
    world.lockfile(FILE, &[("left-pad", "1.3.0")]);
    let synced = synced(world, &revision, 1, &trusts(&[HOST]));
    let layout = refreshed(&synced);
    assert!(
        matches!(pin(layout, "1.3.0").answer, Err(SeamError::Absent(_))),
        "left-pad 1.3.0 answered {:?}, not absent",
        pin(layout, "1.3.0").answer
    );
    assert_eq!(fetches(world), [], "the projection was asked to fetch");
    assert!(
        !layout
            .pins
            .iter()
            .any(|p| matches!(p.answer, Err(SeamError::Refused(_)))),
        "a pin was refused: {layout:?}"
    );
}
