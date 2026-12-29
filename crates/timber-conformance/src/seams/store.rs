//! The store's group: bytes and an artifact put, an attestation attached
//! and read back, a name moved and resolved, and bytes read by their
//! digest and never altered
//! (bytes-are-written-only-under-their-own-digest), and what must hold of
//! timber that a store's operations keep, the listing and removal of
//! cache entries among them
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed);
//! and a name made at an artifact, with no index, as a kept public
//! package's upstream name is
//! (timber-reads-public-packages-through-a-pull-through-cache).

use std::thread;
use std::time::Duration;

use serde_json::json;
use timber_fakes::FakeDriveStore;
use timber_seams::{
    cache_name, result_name, upstream_name, Artifact, ArtifactMeta, BuildId, ChannelId,
    ChannelName, Claim, ClaimKind, ComponentName, Digest, DriveStore, Ecosystem, EcosystemName,
    Envelope, Held, IndexMeta, Manifest, Name, Origin, Pushed, Revision, Seam, SeamError,
    SeamResult, Signature, SignerId, Store, Version, Why, IN_TOTO, REPOSITORY_COMPONENT,
};

use crate::seams::unreadable;
use crate::{not_applicable, ok, Rig, Scenario};

pub const GROUP: &str = "store";

/// The bytes the group puts, so a rig can stage what a scenario reads.
pub const BYTES: &[u8] = b"the bytes of an artifact";

/// Bytes the group never puts.
pub const NEVER_PUT: &[u8] = b"bytes no scenario puts";

/// A store, made new for each scenario.
pub trait StoreRig: Rig {
    fn store(&self) -> &dyn Store;

    /// Another store of the profile, holding nothing, which a scenario
    /// copies into.
    fn another(&self) -> Box<dyn Store>;

    /// The store made unreachable, every operation answering unreadable,
    /// and the words it answers with, which the profile carries
    /// unchanged.
    fn unreachable(&self) -> String;

    /// How long, after a move, the profile may still resolve the name to
    /// a place it was at, as the profile declares: zero for a store whose
    /// every read shows a move at once. Every rig declares it, so no
    /// profile passes the group without its bound
    /// (a-store-profile-declares-whether-its-names-take-a-condition).
    fn settles_within(&self) -> Duration;

    /// Whether the profile's names are conditional, as the profile
    /// declares: a move refused by the store itself unless the name is at
    /// the expected digest. A profile whose names take no condition, a
    /// registry's, refuses a move from a place the name has left only by
    /// best effort, and the group runs the repair from the promotion chain
    /// in place of that refusal
    /// (a-store-profile-declares-whether-its-names-take-a-condition).
    /// Every rig declares it, so no profile passes the group without
    /// saying which.
    fn names_conditional(&self) -> bool;

    /// `wait` let pass before the group reads a moved name again: the
    /// host's sleep, for a profile whose reads lag by real time. A rig
    /// whose store lags by reads alone lets it pass at once, so its test
    /// waits on no real clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn pause(&self, wait: Duration) {
        thread::sleep(wait);
    }

    /// The moment by the profile's clock, in seconds since the Unix
    /// epoch: the host's, where the profile keeps no clock of its own. A
    /// fake keeps its own, so a unit test reads no real clock
    /// (logic-is-tested-as-units-and-few-tests-run-the-binary).
    fn now(&self) -> u64 {
        super::host_now()
    }

    /// The profile's clock let pass to a later second: by the host's sleep,
    /// where the profile keeps no clock of its own.
    fn later(&self) {
        thread::sleep(Duration::from_millis(1_100));
    }
}

pub fn scenarios() -> Vec<Scenario<dyn StoreRig>> {
    vec![
        Scenario {
            name: "the same bytes put twice",
            plays: None,
            cites: &[1, 5, 66],
            run: the_same_bytes_put_twice,
        },
        Scenario {
            name: "an artifact read back",
            plays: None,
            cites: &[4, 67, 72],
            run: an_artifact_read_back,
        },
        Scenario {
            name: "two attestations on one digest",
            plays: None,
            cites: &[8, 10, 68, 69],
            run: two_attestations_on_one_digest,
        },
        Scenario {
            name: "a name moved from where it is not",
            plays: None,
            cites: &[70, 71],
            run: a_name_moved_from_where_it_is_not,
        },
        Scenario {
            name: "a name that names nothing",
            plays: None,
            cites: &[71],
            run: a_name_that_names_nothing,
        },
        Scenario {
            name: "bytes read back",
            plays: None,
            cites: &[1, 72, 73],
            run: bytes_read_back,
        },
        Scenario {
            name: "a store that cannot be reached",
            plays: None,
            cites: &[58, 59, 72],
            run: a_store_that_cannot_be_reached,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
        Scenario {
            name: "a name moved from a stale place, repaired from the promotion chain",
            plays: None,
            cites: &[70, 109],
            run: a_name_moved_from_a_stale_place_repaired_from_the_promotion_chain,
        },
        Scenario {
            name: "a name's versions listed",
            plays: None,
            cites: &[138],
            run: a_names_versions_listed,
        },
        Scenario {
            name: "a cache entry listed with when it was pushed",
            plays: None,
            cites: &[145, 52],
            run: a_cache_entry_listed_with_when_it_was_pushed,
        },
        Scenario {
            name: "a cache entry removed, its bytes' other names left",
            plays: None,
            cites: &[145, 54, 100],
            run: a_cache_entry_removed_its_bytes_other_names_left,
        },
        Scenario {
            name: "a cache entry's removal from where it is not",
            plays: None,
            cites: &[145],
            run: a_cache_entrys_removal_from_where_it_is_not,
        },
        Scenario {
            name: "a removal of no cache entry",
            plays: None,
            cites: &[145],
            run: a_removal_of_no_cache_entry,
        },
        Scenario {
            name: "an upstream name at an artifact",
            plays: None,
            cites: &[3, 8],
            run: an_upstream_name_at_an_artifact,
        },
        Scenario {
            name: "a manifest put as a copy at its digest",
            plays: None,
            cites: &[1, 67],
            run: a_manifest_put_as_a_copy_at_its_digest,
        },
        Scenario {
            name: "a manifest put as a copy at a digest that is no form's",
            plays: None,
            cites: &[1, 67],
            run: a_manifest_put_as_a_copy_at_a_digest_that_is_no_forms,
        },
        Scenario {
            name: "the bytes of what was put",
            plays: None,
            cites: &[1, 2, 72],
            run: the_bytes_of_what_was_put,
        },
        Scenario {
            name: "a signed result read back by its name",
            plays: None,
            cites: &[1, 72],
            run: a_signed_result_read_back_by_its_name,
        },
        Scenario {
            name: "a signed result listed under its own name",
            plays: None,
            cites: &[145],
            run: a_signed_result_listed_under_its_own_name,
        },
        Scenario {
            name: "a signed result removed as it was listed",
            plays: None,
            cites: &[145, 54],
            run: a_signed_result_removed_as_it_was_listed,
        },
        Scenario {
            name: "a cache entry named again where it is",
            plays: None,
            cites: &[145],
            run: a_cache_entry_named_again_where_it_is,
        },
        Scenario {
            name: "a cache entry pushed again and removed as it was listed",
            plays: None,
            cites: &[145, 54, 100],
            run: a_cache_entry_pushed_again_and_removed_as_it_was_listed,
        },
    ]
}

/// Metadata in an ecosystem the store need not know.
fn meta(version: &str) -> ArtifactMeta {
    ArtifactMeta::new(
        Ecosystem::new("file"),
        EcosystemName::new("site"),
        Version::new(version),
    )
    .expect("the metadata names all three")
}

/// An artifact of `version` over `BYTES`, put, and its digest.
fn artifact(store: &dyn Store, version: &str) -> Digest {
    let bytes = ok(store.put_bytes(BYTES), "put-bytes").digest;
    ok(
        store.put_artifact(&Manifest::Artifact {
            meta: meta(version),
            layers: vec![bytes],
        }),
        "put-artifact",
    )
    .digest
}

/// An attestation about `subject`, as a signer would make it.
fn attestation(subject: &Digest, says: &str) -> Envelope {
    let claim = Claim {
        subject: subject.clone(),
        kind: ClaimKind::Test,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({ "says": says }),
    };
    let payload = claim.payload();
    let sig = Digest::of(&payload).as_str().as_bytes().to_vec();
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new("a tester"),
            keyid: String::new(),
            sig,
            material: None,
        },
    )
}

fn is_absent<T: std::fmt::Debug>(answer: &SeamResult<T>) -> bool {
    matches!(answer, Err(SeamError::Absent(a)) if a.source.seam == Seam::Store)
}

/// What `name`, moved to `to`, resolves to in `store` once it settles:
/// read again after growing waits, each let pass by `pause`, while it
/// answers a place it was at, one of `was` (nothing among them where it
/// was made from nothing), until the waits add up to `within`, the bound
/// the profile declares. Any other answer is answered at once, so a
/// digest the name was never at fails without a wait, and a profile that
/// declares no bound is read once. It reads no clock: the time it counts
/// is the waits it asks for. A profile's own tests read a moved name
/// through it as the group does.
pub fn settled(
    store: &dyn Store,
    within: Duration,
    pause: &dyn Fn(Duration),
    name: &Name,
    to: &Digest,
    was: &[Option<&Digest>],
) -> SeamResult<Digest> {
    let mut waited = Duration::ZERO;
    let mut wait = Duration::from_millis(250);
    loop {
        let answer = store.resolve(name);
        let former = match &answer {
            Ok(at) => at != to && was.contains(&Some(at)),
            absent => is_absent(absent) && was.contains(&None),
        };
        let left = within.saturating_sub(waited);
        if !former || left.is_zero() {
            return answer;
        }
        let this = wait.min(left);
        pause(this);
        waited += this;
        wait *= 2;
    }
}

fn the_same_bytes_put_twice(rig: &dyn StoreRig) {
    let store = rig.store();
    let digest = Digest::of(BYTES);
    let first = ok(store.put_bytes(BYTES), "the first put");
    let second = ok(store.put_bytes(BYTES), "the second put");
    assert_eq!(
        first.digest, digest,
        "the first put answered {first:?}, not the bytes' own digest"
    );
    assert_eq!(
        second.digest, digest,
        "the second put answered {second:?}, not the bytes' own digest"
    );
    assert!(
        second.held_already,
        "the second put answered {second:?}, not held already"
    );
    match ok(store.read(&digest), "read") {
        Held::Bytes(bytes) => assert!(
            bytes == BYTES,
            "read of the bytes put answered {:?}",
            String::from_utf8_lossy(&bytes)
        ),
        held => panic!("read of bytes put answered {held:?}"),
    }
}

fn the_bytes_of_what_was_put(rig: &dyn StoreRig) {
    let store = rig.store();
    let bytes = Digest::of(BYTES);
    let artifact = artifact(store, "1.0.0");
    let index = IndexMeta::new(
        ComponentName::new(REPOSITORY_COMPONENT),
        Version::new("1.0.0"),
        vec![Artifact {
            digest: artifact.clone(),
            meta: meta("1.0.0"),
        }],
    );
    let index = Manifest::Index(index.expect("an index of one artifact"));
    let index = ok(store.put_artifact(&index), "put-artifact of an index").digest;
    for (what, digest) in [("bytes", bytes), ("artifact", artifact), ("index", index)] {
        let answered = ok(store.bytes_of(&digest), "bytes-of");
        assert_eq!(
            Digest::of(&answered),
            digest,
            "bytes-of the {what} put answered bytes of another digest"
        );
    }
    let absent = store.bytes_of(&Digest::of(NEVER_PUT));
    assert!(
        is_absent(&absent),
        "bytes-of a digest never put answered {absent:?}"
    );
}

fn an_artifact_read_back(rig: &dyn StoreRig) {
    let store = rig.store();
    let bytes = ok(store.put_bytes(BYTES), "put-bytes").digest;
    let manifest = Manifest::Artifact {
        meta: meta("1.0.0"),
        layers: vec![bytes.clone()],
    };
    let put = ok(store.put_artifact(&manifest), "put-artifact");
    match ok(store.read(&put.digest), "read of the artifact") {
        Held::Manifest(Manifest::Artifact { meta: held, layers }) => {
            assert_eq!(held.ecosystem(), &Ecosystem::new("file"), "{held:?}");
            assert_eq!(held.name(), &EcosystemName::new("site"), "{held:?}");
            assert_eq!(held.version(), &Version::new("1.0.0"), "{held:?}");
            assert_eq!(layers, [bytes], "the artifact names other bytes");
        }
        held => panic!("read of an artifact answered {held:?}"),
    }
    let again = ok(store.put_artifact(&manifest), "put-artifact again");
    assert_eq!(
        again.digest, put.digest,
        "the artifact is named by another digest the second time"
    );
}

fn two_attestations_on_one_digest(rig: &dyn StoreRig) {
    let store = rig.store();
    let subject = artifact(store, "1.0.0");
    let (first, second) = (
        attestation(&subject, "it passed"),
        attestation(&subject, "it passed again"),
    );
    let put = ok(store.attach(&subject, &first), "the first attach");
    assert_eq!(put.digest, first.digest(), "attach answered {put:?}");
    ok(store.attach(&subject, &second), "the second attach");
    let held = ok(store.claims_of(&subject), "claims-of");
    assert_eq!(held.len(), 2, "claims-of answered {held:?}");
    for attached in [&first, &second] {
        assert!(
            held.contains(attached),
            "claims-of answered {held:?}, without {attached:?} as attached"
        );
    }
    let elsewhere = Digest::of(NEVER_PUT);
    let answer = store.claims_of(&elsewhere);
    assert!(
        is_absent(&answer),
        "claims-of a digest not held answered {answer:?}"
    );
    let answer = store.attach(&elsewhere, &attestation(&elsewhere, "nothing"));
    assert!(
        is_absent(&answer),
        "an attestation was held where its digest is not: {answer:?}"
    );
    let held = ok(store.claims_of(&subject), "claims-of again");
    assert!(
        held.contains(&first) && held.contains(&second),
        "an attestation was not kept: {held:?}"
    );
}

fn a_name_moved_from_where_it_is_not(rig: &dyn StoreRig) {
    if !rig.names_conditional() {
        not_applicable(
            "the profile's names take no condition, so it refuses a move from a place the name \
             has left only by best effort, and the group repairs the name from the promotion \
             chain in its stead (C.1)",
        );
    }
    let store = rig.store();
    let (at, other, elsewhere) = (
        artifact(store, "1.0.0"),
        artifact(store, "1.1.0"),
        artifact(store, "1.2.0"),
    );
    let name = Name::new("site-v1");
    ok(store.name(&name, &at, None), "a name made from nothing");
    let refused = |answer: SeamResult<()>, asked: &str| match answer {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NameAt {
                at: Some(at.clone())
            },
            "{asked} was refused naming another digest"
        ),
        other => panic!("{asked} answered {other:?}, not refused"),
    };
    refused(
        store.name(&name, &other, Some(&elsewhere)),
        "a move from where the name is not",
    );
    refused(
        store.name(&name, &other, None),
        "a move from nothing of a name made",
    );
    assert_eq!(
        ok(
            settled(
                store,
                rig.settles_within(),
                &|wait| rig.pause(wait),
                &name,
                &at,
                &[None]
            ),
            "resolve"
        ),
        at,
        "a refused move moved the name"
    );
    ok(
        store.name(&name, &other, Some(&at)),
        "a move from where the name is",
    );
    assert_eq!(
        ok(
            settled(
                store,
                rig.settles_within(),
                &|wait| rig.pause(wait),
                &name,
                &other,
                &[None, Some(&at)]
            ),
            "resolve"
        ),
        other,
        "the name did not move"
    );
}

fn a_name_that_names_nothing(rig: &dyn StoreRig) {
    let answer = rig.store().resolve(&Name::new("never-made"));
    assert!(
        is_absent(&answer),
        "a name never made resolved to {answer:?}"
    );
}

fn bytes_read_back(rig: &dyn StoreRig) {
    let store = rig.store();
    let digest = ok(store.put_bytes(BYTES), "put-bytes").digest;
    for read in ["the first read", "the second read"] {
        match ok(store.read(&digest), read) {
            Held::Bytes(bytes) => {
                assert_eq!(
                    Digest::of(&bytes),
                    digest,
                    "{read} answered bytes whose digest is {}, under {digest}",
                    Digest::of(&bytes)
                );
                assert!(
                    bytes == BYTES,
                    "{read} answered {:?}",
                    String::from_utf8_lossy(&bytes)
                );
            }
            held => panic!("{read} of bytes put answered {held:?}"),
        }
    }
    let answer = store.read(&Digest::of(NEVER_PUT));
    assert!(
        is_absent(&answer),
        "read of a digest never put answered {answer:?}"
    );
}

fn a_store_that_cannot_be_reached(rig: &dyn StoreRig) {
    let digest = ok(rig.store().put_bytes(BYTES), "put-bytes").digest;
    let words = rig.unreachable();
    let store = rig.store();
    unreadable(store.read(&digest), Seam::Store, &words, "read");
    unreadable(store.bytes_of(&digest), Seam::Store, &words, "bytes-of");
    unreadable(store.claims_of(&digest), Seam::Store, &words, "claims-of");
    unreadable(
        store.resolve(&Name::new("site-v1")),
        Seam::Store,
        &words,
        "resolve",
    );
    unreadable(store.put_bytes(BYTES), Seam::Store, &words, "put-bytes");
    let manifest = Manifest::Artifact {
        meta: meta("1.0.0"),
        layers: vec![],
    };
    unreadable(
        store.put_copy(&manifest, &digest),
        Seam::Store,
        &words,
        "put-copy",
    );
}

/// An artifact and an index that put-artifact held in one store, each read
/// there and put as a copy in another at the digest it has: held at that
/// digest, not already, and already the second time, and read back the same
/// (bytes-are-written-only-under-their-own-digest).
fn a_manifest_put_as_a_copy_at_its_digest(rig: &dyn StoreRig) {
    let (from, to) = (rig.store(), rig.another());
    let artifact = artifact(from, "1.0.0");
    let index = IndexMeta::new(
        ComponentName::new(REPOSITORY_COMPONENT),
        Version::new("1.0.0"),
        vec![Artifact {
            digest: artifact.clone(),
            meta: meta("1.0.0"),
        }],
    )
    .expect("the index names its artifact");
    let index = ok(from.put_artifact(&Manifest::Index(index)), "put-artifact").digest;
    ok(to.put_bytes(BYTES), "put-bytes");
    for digest in [artifact, index] {
        let Held::Manifest(manifest) = ok(from.read(&digest), "read") else {
            panic!("read of the manifest put at {digest} answered bytes")
        };
        for held_already in [false, true] {
            let put = ok(to.put_copy(&manifest, &digest), "put-copy");
            assert_eq!(put.digest, digest, "put-copy named another digest");
            assert_eq!(put.held_already, held_already, "put-copy answered {put:?}");
        }
        assert_eq!(
            ok(to.read(&digest), "read of the copy"),
            Held::Manifest(manifest)
        );
    }
}

/// A manifest put as a copy at the digest of other bytes: refused naming
/// that digest and the one the store writes the manifest under, and neither
/// is held (bytes-are-written-only-under-their-own-digest).
fn a_manifest_put_as_a_copy_at_a_digest_that_is_no_forms(rig: &dyn StoreRig) {
    let store = rig.another();
    let manifest = Manifest::Artifact {
        meta: meta("1.0.0"),
        layers: vec![ok(store.put_bytes(BYTES), "put-bytes").digest],
    };
    let other = Digest::of(NEVER_PUT);
    let answered = match store.put_copy(&manifest, &other) {
        Err(SeamError::Refused(refused)) => match refused.why {
            Why::OtherBytes { expected, answered } => {
                assert_eq!(refused.source.seam, Seam::Store);
                assert_eq!(expected, other, "the refusal names another digest");
                answered
            }
            why => panic!("put-copy at another digest was refused for {why:?}"),
        },
        answer => panic!("put-copy at another digest answered {answer:?}"),
    };
    for digest in [&other, &answered] {
        let read = store.read(digest);
        assert!(is_absent(&read), "read of {digest} answered {read:?}");
    }
    let put = ok(store.put_artifact(&manifest), "put-artifact");
    assert_eq!(
        put.digest, answered,
        "the refusal names no digest of the store's"
    );
}

/// A promotion of `subject` to the channel `stable`, as the gate signs
/// one.
fn promotion(subject: &Digest) -> Envelope {
    let claim = Claim {
        subject: subject.clone(),
        kind: ClaimKind::Promotion,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({ "channel": "stable" }),
    };
    let claim = claim.naming(&Origin::NONE, None);
    let payload = claim.payload();
    let sig = Digest::of(&payload).as_str().as_bytes().to_vec();
    Envelope::signed(
        IN_TOTO,
        payload,
        Signature {
            signer: SignerId::new("a gate"),
            keyid: String::new(),
            sig,
            material: None,
        },
    )
}

/// An index named by three artifact names, two of one name at two
/// versions and one of a name sharing its prefix; the versions of the
/// first are its two and no other, each resolving to the index, and a
/// name never named lists none, neither absent nor refused
/// (an-artifacts-name-points-at-its-versions-index).
fn a_names_versions_listed(rig: &dyn StoreRig) {
    let store = rig.store();
    let eco = Ecosystem::new("eco");
    let artifact = artifact(store, "1.0.0");
    let index = timber_seams::IndexMeta::new(
        timber_seams::ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        Version::new("1.0.0"),
        vec![timber_seams::Artifact {
            digest: artifact,
            meta: meta("1.0.0"),
        }],
    )
    .expect("an index of one artifact at its version");
    let index = ok(store.put_artifact(&Manifest::Index(index)), "put-artifact").digest;
    let named = |name: &str, version: &str| {
        timber_seams::artifact_name(&eco, &EcosystemName::new(name), &Version::new(version))
    };
    let names = [
        named("@acme/site", "1.0.0"),
        named("@acme/site", "1.1.0+b.1"),
        named("@acme/site-cli", "1.0.0"),
    ];
    for name in &names {
        ok(store.name(name, &index, None), "name");
    }
    for name in &names {
        assert_eq!(
            settled(
                store,
                rig.settles_within(),
                &|wait| rig.pause(wait),
                name,
                &index,
                &[None]
            )
            .as_ref(),
            Ok(&index),
            "{name} does not resolve to the index"
        );
    }
    let mut listed = ok(
        store.versions(&eco, &EcosystemName::new("@acme/site")),
        "versions",
    );
    listed.sort();
    assert_eq!(
        listed,
        [Version::new("1.0.0"), Version::new("1.1.0+b.1")],
        "the versions of @acme/site are others"
    );
    assert_eq!(
        store.versions(&eco, &EcosystemName::new("never-named")),
        Ok(vec![]),
        "a name never named lists something, or is not answered"
    );
}

/// On a profile whose names take no condition, a move from a place the
/// name has left is refused only when the check before the put reads
/// where the name is, so the scenario takes either answer and asks the
/// name's safety of the promotion chain: written before the name moves
/// (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved),
/// and the name repaired from it, wherever the stale move left it
/// (a-store-profile-declares-whether-its-names-take-a-condition).
fn a_name_moved_from_a_stale_place_repaired_from_the_promotion_chain(rig: &dyn StoreRig) {
    if rig.names_conditional() {
        not_applicable(
            "the profile's names are conditional, so it refuses a move from a place the name has \
             left, which `a name moved from where it is not` proves in place of the repair (C.1)",
        );
    }
    let (store, within) = (rig.store(), rig.settles_within());
    let (left, head, stale) = (
        artifact(store, "1.0.0"),
        artifact(store, "1.1.0"),
        artifact(store, "1.2.0"),
    );
    let (channel, name) = (
        ChannelId::new(None, ChannelName::new("stable")),
        Name::new("stable"),
    );
    ok(store.name(&name, &left, None), "a name made from nothing");
    assert_eq!(
        ok(
            settled(
                store,
                within,
                &|wait| rig.pause(wait),
                &name,
                &left,
                &[None]
            ),
            "resolve"
        ),
        left,
        "the name was not made"
    );
    let drive_store = FakeDriveStore::new();
    ok(
        drive_store.append(&channel, &promotion(&head), None),
        "the promotion's append",
    );
    ok(
        store.name(&name, &head, Some(&left)),
        "a move from where the name is",
    );
    assert_eq!(
        ok(
            settled(
                store,
                within,
                &|wait| rig.pause(wait),
                &name,
                &head,
                &[None, Some(&left)]
            ),
            "resolve"
        ),
        head,
        "the name did not move"
    );

    let was = [None, Some(&left), Some(&head)];
    let now = match store.name(&name, &stale, Some(&left)) {
        Ok(()) => &stale,
        Err(SeamError::Refused(r)) => match &r.why {
            Why::NameAt { at } if was.contains(&at.as_ref()) => &head,
            _ => panic!("a move from a place the name has left was refused naming {r:?}"),
        },
        answer => panic!("a move from a place the name has left answered {answer:?}"),
    };
    // What the registry shows of the stale move, read until it settles
    // before the repair reads it; where it settles is the repair's to find.
    let _ = settled(
        store,
        within,
        &|wait| rig.pause(wait),
        &name,
        now,
        &[None, Some(&left), Some(&head), Some(&stale)],
    );

    let chain = ok(drive_store.chain(&channel), "the promotion chain").claims;
    let to = chain.last().and_then(Claim::from_envelope);
    let to = to.expect("the chain's head is a claim").subject;
    assert_eq!(to, head, "the chain's head is about another digest");
    // One move from where the name is expected and, where the store tells
    // another place, one from there.
    match store.name(&name, &to, Some(&head)) {
        Ok(()) => {}
        Err(SeamError::Refused(r)) => match r.why {
            Why::NameAt { at } if at.as_ref() == Some(&to) => {}
            Why::NameAt { at } => ok(
                store.name(&name, &to, at.as_ref()),
                "the repair from the promotion chain",
            ),
            why => panic!("the repair from the promotion chain was refused {why:?}"),
        },
        answer => panic!("the repair from the promotion chain answered {answer:?}"),
    }
    assert_eq!(
        ok(
            settled(
                store,
                within,
                &|wait| rig.pause(wait),
                &name,
                &head,
                &[None, Some(&left), Some(&stale)]
            ),
            "resolve"
        ),
        head,
        "the repair did not put the name where the chain's head says"
    );
}

/// The cache entry of `build` made from nothing at `BYTES`, put first,
/// and the bytes' digest, once its name resolves there.
fn cache_entry(rig: &dyn StoreRig, build: &BuildId) -> Digest {
    let bytes = ok(rig.store().put_bytes(BYTES), "put-bytes").digest;
    named(rig, &cache_name(build), &bytes);
    bytes
}

/// `name` made from nothing at `bytes`, which the store holds, once it
/// resolves there.
fn named(rig: &dyn StoreRig, name: &Name, bytes: &Digest) {
    let store = rig.store();
    ok(store.name(name, bytes, None), "name");
    assert_eq!(
        settled(
            store,
            rig.settles_within(),
            &|wait| rig.pause(wait),
            name,
            bytes,
            &[None]
        )
        .as_ref(),
        Ok(bytes),
        "{name} does not resolve to its bytes"
    );
}

/// The signed result of a run is found by the digest of its bytes alone.
fn a_signed_result_read_back_by_its_name(rig: &dyn StoreRig) {
    let store = rig.store();
    let digest = ok(store.put_bytes(BYTES), "put-bytes").digest;
    let name = result_name(&digest);
    named(rig, &name, &digest);
    let held = ok(store.read(&digest), "read of the signed result");
    assert!(
        matches!(&held, Held::Bytes(bytes) if Digest::of(bytes) == digest),
        "{name} reads back as {held:?}"
    );
}

/// A store holding the entry of `b7e1` and a signed result, both at `BYTES`:
/// the bytes' digest, and what the result is listed as.
fn an_entry_and_a_result(rig: &dyn StoreRig) -> (BuildId, Digest, BuildId) {
    let build = BuildId::new("b7e1");
    let bytes = cache_entry(rig, &build);
    named(rig, &result_name(&bytes), &bytes);
    let result = BuildId::new(format!("runs/sha256-{}", bytes.hex()));
    (build, bytes, result)
}

/// A signed result is listed beside a build's entry, under `runs/` and its
/// digest, with its push moment.
fn a_signed_result_listed_under_its_own_name(rig: &dyn StoreRig) {
    let before = rig.now();
    let (build, bytes, result) = an_entry_and_a_result(rig);
    let after = rig.now();
    let entries = ok(rig.store().cache_entries(), "cache-entries");
    assert_eq!(entries.len(), 2, "one entry and one result: {entries:?}");
    for of in [&build, &result] {
        let pushed = ok(listed(rig.store(), of), "the listed entry");
        assert_eq!(pushed.digest, bytes, "{of} is listed at other bytes");
        assert!(
            pushed.at.is_some_and(|at| before <= at && at <= after),
            "{of} is listed pushed at {:?}, not between {before} and {after}",
            pushed.at
        );
    }
}

/// A signed result removed as it was listed names nothing, and the entry of
/// the same bytes still resolves.
fn a_signed_result_removed_as_it_was_listed(rig: &dyn StoreRig) {
    let store = rig.store();
    let (build, bytes, result) = an_entry_and_a_result(rig);
    let pushed = ok(listed(store, &result), "the listed result");
    ok(
        store.remove_cache_entry(&result, &pushed),
        "remove-cache-entry of the result",
    );
    let name = result_name(&bytes);
    let gone = settled(
        store,
        rig.settles_within(),
        &|wait| rig.pause(wait),
        &name,
        &Digest::of(NEVER_PUT),
        &[Some(&bytes)],
    );
    assert!(
        is_absent(&gone),
        "{name} resolves after its removal: {gone:?}"
    );
    assert_eq!(
        store.resolve(&cache_name(&build)).as_ref(),
        Ok(&bytes),
        "the build's entry went with it"
    );
}

/// An entry named again where it is, after it was listed, is not removed as
/// it was listed: the removal is refused naming the later moment, and the
/// entry stays
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn a_cache_entry_pushed_again_and_removed_as_it_was_listed(rig: &dyn StoreRig) {
    let store = rig.store();
    let build = BuildId::new("b7e1");
    let bytes = cache_entry(rig, &build);
    let first = ok(listed(store, &build), "the entry");
    rig.later();
    ok(
        store.name(&cache_name(&build), &bytes, Some(&bytes)),
        "the entry named again",
    );
    let again = ok(listed(store, &build), "the entry named again");
    match store.remove_cache_entry(&build, &first) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::PushedAgain { at: again.at },
            "the removal was refused naming another moment"
        ),
        other => panic!("a removal of an entry pushed again answered {other:?}"),
    }
    assert_eq!(
        listed(store, &build),
        Ok(again),
        "the entry is not listed as it was pushed again"
    );
}

/// A cache entry named at the digest that it is at starts its keeping time
/// again, and stays one entry
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn a_cache_entry_named_again_where_it_is(rig: &dyn StoreRig) {
    let store = rig.store();
    let build = BuildId::new("b7e1");
    let bytes = cache_entry(rig, &build);
    let first = ok(listed(store, &build), "the entry").at;
    rig.later();
    ok(
        store.name(&cache_name(&build), &bytes, Some(&bytes)),
        "the entry named again",
    );
    let again = ok(listed(store, &build), "the entry named again");
    assert_eq!(again.digest, bytes);
    assert!(
        first.is_some() && again.at > first,
        "the entry was pushed at {first:?}, and named again later at {:?}",
        again.at
    );
    let entries = ok(store.cache_entries(), "cache-entries");
    assert_eq!(entries.len(), 1, "one entry became {entries:?}");
}

/// The entry of `build` as the store lists it; panics where it is not
/// listed.
fn listed(store: &dyn Store, build: &BuildId) -> SeamResult<Pushed> {
    let entries = ok(store.cache_entries(), "cache-entries");
    entries
        .into_iter()
        .find(|(listed, _)| listed == build)
        .map(|(_, entry)| entry)
        .unwrap_or_else(|| panic!("the cache entry {build} is not listed"))
}

/// An entry made at bytes is listed by its build identity, at the bytes'
/// digest, with a push moment from between the moments before and after
/// it was made
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn a_cache_entry_listed_with_when_it_was_pushed(rig: &dyn StoreRig) {
    let store = rig.store();
    let build = BuildId::new("b7e1");
    let before = rig.now();
    let bytes = cache_entry(rig, &build);
    let after = rig.now();
    let pushed = listed(store, &build)
        .unwrap_or_else(|not| panic!("the cache entry {build} was listed {not:?}"));
    assert_eq!(
        pushed.digest, bytes,
        "the cache entry is listed at other bytes"
    );
    let at = pushed
        .at
        .unwrap_or_else(|| panic!("the cache entry {build} is listed with no push moment"));
    assert!(
        before <= at && at <= after,
        "the cache entry is listed pushed at {at}, not between {before} and {after}"
    );
}

/// An entry removed at the digest it is at is gone, while another entry
/// of the same bytes still resolves, and an artifact holding those
/// bytes still reads, its bytes with it
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
/// The bytes read after the removal are those the store held before it:
/// whether they are the bytes put is `bytes read back`'s to say, so a
/// store holding other bytes under a digest fails there and not here.
fn a_cache_entry_removed_its_bytes_other_names_left(rig: &dyn StoreRig) {
    let store = rig.store();
    let artifact = artifact(store, "1.0.0");
    let (removed, kept) = (BuildId::new("b7e1"), BuildId::new("c9d2"));
    let bytes = cache_entry(rig, &removed);
    assert_eq!(cache_entry(rig, &kept), bytes);
    let before = match ok(store.read(&bytes), "read of the bytes before the removal") {
        Held::Bytes(held) => held,
        held => panic!("read of the bytes before the removal answered {held:?}"),
    };
    let pushed = ok(listed(store, &removed), "the listed entry");
    ok(
        store.remove_cache_entry(&removed, &pushed),
        "remove-cache-entry",
    );
    let name = cache_name(&removed);
    let gone = settled(
        store,
        rig.settles_within(),
        &|wait| rig.pause(wait),
        &name,
        &Digest::of(NEVER_PUT),
        &[Some(&bytes)],
    );
    assert!(
        is_absent(&gone),
        "{name} resolves after its removal: {gone:?}"
    );
    let entries = ok(store.cache_entries(), "cache-entries");
    assert!(
        entries.iter().all(|(listed, _)| *listed != removed),
        "the removed entry is still listed: {entries:?}"
    );
    assert_eq!(
        store.resolve(&cache_name(&kept)).as_ref(),
        Ok(&bytes),
        "another entry of the same bytes went with it"
    );
    match ok(store.read(&bytes), "read of the bytes") {
        Held::Bytes(held) => assert!(
            held == before,
            "the bytes read back after the removal are others than before it"
        ),
        held => panic!("read of the bytes answered {held:?}"),
    }
    match ok(store.read(&artifact), "read of the artifact") {
        Held::Manifest(Manifest::Artifact { layers, .. }) => {
            assert_eq!(layers, [bytes], "the artifact names other bytes")
        }
        held => panic!("read of the artifact answered {held:?}"),
    }
}

/// A removal naming a digest the entry is not at is refused naming
/// where it is, and the entry stays listed
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn a_cache_entrys_removal_from_where_it_is_not(rig: &dyn StoreRig) {
    let store = rig.store();
    let build = BuildId::new("b7e1");
    let bytes = cache_entry(rig, &build);
    let elsewhere = Pushed {
        digest: Digest::of(NEVER_PUT),
        ..ok(listed(store, &build), "the listed entry")
    };
    match store.remove_cache_entry(&build, &elsewhere) {
        Err(SeamError::Refused(r)) => assert_eq!(
            r.why,
            Why::NameAt {
                at: Some(bytes.clone())
            },
            "the removal was refused naming another place"
        ),
        other => panic!("a removal from where the entry is not answered {other:?}"),
    }
    assert_eq!(
        listed(store, &build).map(|p| p.digest).as_ref(),
        Ok(&bytes),
        "the entry is not listed where it was"
    );
}

/// A removal of a build identity the store holds no entry for is absent
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn a_removal_of_no_cache_entry(rig: &dyn StoreRig) {
    let store = rig.store();
    let pushed = Pushed {
        digest: Digest::of(BYTES),
        at: None,
    };
    let answer = store.remove_cache_entry(&BuildId::new("never-made"), &pushed);
    assert!(
        is_absent(&answer),
        "a removal of no cache entry answered {answer:?}"
    );
}

/// An artifact's bytes and manifest put, a claim attached to it, and
/// `upstream/eco/site@1.0.0` made at it from nothing, with no index: the
/// name resolves to the artifact, and the artifact, its bytes and the
/// claim are read through it byte for byte
/// (timber-reads-public-packages-through-a-pull-through-cache).
fn an_upstream_name_at_an_artifact(rig: &dyn StoreRig) {
    let store = rig.store();
    let bytes = ok(store.put_bytes(BYTES), "put-bytes").digest;
    let meta = ArtifactMeta::new(
        Ecosystem::new("eco"),
        EcosystemName::new("site"),
        Version::new("1.0.0"),
    )
    .expect("the metadata names all three");
    let manifest = Manifest::Artifact {
        meta: meta.clone(),
        layers: vec![bytes.clone()],
    };
    let artifact = ok(store.put_artifact(&manifest), "put-artifact").digest;
    let claim = attestation(&artifact, "it was fetched");
    ok(store.attach(&artifact, &claim), "attach");
    let name = upstream_name(meta.ecosystem(), meta.name(), meta.version());
    assert_eq!(name.as_str(), "upstream/eco/site@1.0.0");
    ok(store.name(&name, &artifact, None), "the make of the name");
    let at = ok(
        settled(
            store,
            rig.settles_within(),
            &|wait| rig.pause(wait),
            &name,
            &artifact,
            &[None],
        ),
        "resolve of the name",
    );
    assert_eq!(
        at, artifact,
        "the name resolves elsewhere than the artifact"
    );
    match ok(store.read(&at), "read of the artifact through the name") {
        Held::Manifest(held) => assert_eq!(held, manifest, "the artifact read back otherwise"),
        held => panic!("read of the artifact through the name answered {held:?}"),
    }
    match ok(store.read(&bytes), "read of the artifact's bytes") {
        Held::Bytes(held) => assert!(
            held == BYTES,
            "the artifact's bytes read back as {:?}",
            String::from_utf8_lossy(&held)
        ),
        held => panic!("read of the artifact's bytes answered {held:?}"),
    }
    let claims = ok(
        store.claims_of(&at),
        "claims-of the artifact through the name",
    );
    assert_eq!(
        claims,
        [claim],
        "the claim read back otherwise than attached"
    );
}
