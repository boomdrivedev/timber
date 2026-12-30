//! What was signed for a version that an apply hands over, gathered into
//! one [`Proof`]: the version's index as its store holds it, the manifest of
//! each of its artifacts in the same way, every claim beside the index and
//! beside each of its artifacts, and the channel's moves since the version
//! that runs, or since the move that the deploy tool last took where that one
//! is older
//! (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version).
//!
//! The moves come from the chain that the head was judged from, read once,
//! so none that came after the judgment is among them
//! (a-channels-head-is-read-from-its-chain). Each envelope goes in as its
//! signer made it, whoever that is and whatever the policy asks for, and
//! nothing here is signed or judged
//! (a-carried-act-counts-only-by-its-makers-own-signature,
//! timber-signs-only-what-its-own-party-observed). A part that cannot be
//! read is the whole answer, never a proof that lacks it
//! (absent-refused-and-unreadable-are-three-answers).

use std::collections::{BTreeMap, BTreeSet};

use timber_seams::proof::Bytes;
use timber_seams::{
    ChannelId, Claim, Digest, Envelope, IndexMeta, Proof, SeamError, SeamResult, Store,
};
use timber_verify::check::promotion_of;

/// How far back the moves of a proof go.
#[derive(Clone, Copy)]
pub(crate) struct Since<'a> {
    /// The index that the installation runs, none where nothing says one.
    pub runs: Option<&'a Digest>,
    /// The move that the deploy tool last took, by its signed payload's
    /// digest, none where it names none; the answer in its place where the
    /// tool could not be asked.
    pub taken: Result<Option<&'a Digest>, &'a SeamError>,
}

/// The proof of the version whose index `store` holds under the digest
/// given, read as the index beside it: its manifests, its records, and those
/// of `chain`, the chain of `channel` up to the move that was judged, as far
/// back as `since` says.
pub(crate) fn gathered(
    store: &dyn Store,
    index: (&Digest, &IndexMeta),
    channel: &ChannelId,
    chain: &[Envelope],
    since: Since<'_>,
) -> SeamResult<Proof> {
    let moves = moves(channel, chain, since)?;
    let (digest, meta) = index;
    let bytes = Bytes(store.bytes_of(digest)?);
    let manifests = manifests(store, meta)?;
    let claims = claims(store, digest, meta)?;
    let indexes = BTreeMap::from([(digest.clone(), bytes)]);
    Ok(Proof::new(indexes, manifests, claims, moves))
}

/// Every move of `chain` that a proof may hold, whatever runs, for a target
/// that keeps them beside what it runs.
pub(crate) fn every_move(channel: &ChannelId, chain: &[Envelope]) -> SeamResult<Vec<Envelope>> {
    let nothing = Since {
        runs: None,
        taken: Ok(None),
    };
    moves(channel, chain, nothing)
}

/// The manifest of each artifact that `meta` names, as `store` holds it, by
/// its digest: it names the artifact's bytes by their own SHA-256.
fn manifests(store: &dyn Store, meta: &IndexMeta) -> SeamResult<BTreeMap<Digest, Bytes>> {
    let artifacts = meta.artifacts().iter().map(|artifact| &artifact.digest);
    artifacts
        .map(|digest| Ok((digest.clone(), Bytes(store.bytes_of(digest)?))))
        .collect()
}

/// The moves of `chain`, oldest first, from the first one to `runs` on, that
/// one among them. A channel can come back to a version, and which of its
/// moves to that version the reader last took is not known here: from the
/// first one on, the proof holds it whichever it is. Every move where
/// nothing runs and where none is to what runs.
///
/// A deploy tool that stopped between its deploy and its record of it runs a
/// version whose first move came after the one that it remembers, so the
/// moves begin with the one that it names where that is older, and are every
/// one where the chain lacks it or the tool could not be asked. What it names
/// makes the proof longer and never shorter.
///
/// None goes before the first move under the address that the last one names:
/// whoever reads a proof can't tell that an earlier address was the same
/// repository's, so after a rename they begin anew
/// (a-test-result-counts-only-for-a-move-that-names-the-same-address).
///
/// Unreadable naming the claim where one holds no promotion of timber's form, since it could be the one
/// to begin with.
fn moves(channel: &ChannelId, chain: &[Envelope], since: Since<'_>) -> SeamResult<Vec<Envelope>> {
    let mut start = 0;
    if let Some(runs) = since.runs {
        let mut to_it = None;
        for (at, envelope) in chain.iter().enumerate() {
            if promotion_of(channel, envelope)?.to.index == *runs {
                to_it = to_it.or(Some(at));
            }
        }
        start = to_it.unwrap_or(0);
    }
    let taken = match since.taken {
        Ok(None) => start,
        Ok(Some(taken)) => {
            let mut chain = chain.iter();
            let at = chain.position(|envelope| envelope.payload_digest() == *taken);
            at.unwrap_or(0)
        }
        Err(_) => 0,
    };
    let at = |envelope: &Envelope| Claim::from_envelope(envelope).map(|claim| claim.names());
    let last = chain.last().and_then(at);
    let of_another = chain
        .iter()
        .rposition(|envelope| at(envelope).is_some_and(|named| Some(named) != last));
    let start = start.min(taken).max(of_another.map_or(0, |of| of + 1));
    Ok(chain[start..].to_vec())
}

/// Every claim that `store` holds beside `index` and then beside each
/// artifact that `meta` names, in its order, each once.
fn claims(store: &dyn Store, index: &Digest, meta: &IndexMeta) -> SeamResult<Vec<Envelope>> {
    let artifacts = meta.artifacts().iter().map(|artifact| &artifact.digest);
    let mut asked = BTreeSet::new();
    let mut taken = BTreeSet::new();
    let mut claims = Vec::new();
    for digest in std::iter::once(index).chain(artifacts) {
        if !asked.insert(digest) {
            continue;
        }
        for claim in store.claims_of(digest)? {
            if taken.insert(claim.digest()) {
                claims.push(claim);
            }
        }
    }
    Ok(claims)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_fakes::{FakeStore, Fault, StoreOp, Times};
    use timber_seams::{
        Artifact, ArtifactMeta, Asker, ChannelName, Claim, ClaimKind, ComponentName, Ecosystem,
        EcosystemName, Manifest, Moved, Origin, Promotion, Revision, Satisfied, Signature,
        SignerId, Version, IN_TOTO,
    };

    use super::*;

    fn stable() -> ChannelId {
        ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("stable"))
    }

    fn revision() -> Revision {
        Revision::new("4f2a9c1")
    }

    /// `payload` with a signature by `signer`, which nothing here verifies.
    fn signed(payload: Vec<u8>, signer: &str) -> Envelope {
        let signature = Signature {
            signer: SignerId::new(signer),
            keyid: "k1".into(),
            sig: vec![7, 7],
            material: Some(json!({ "log": 42 })),
        };
        Envelope::signed(IN_TOTO, payload, signature)
    }

    fn claim(subject: &Digest, kind: ClaimKind, signer: &str) -> Envelope {
        let claim = Claim {
            subject: subject.clone(),
            kind,
            revision: revision(),
            build: None,
            body: json!({ "of": subject }),
        };
        signed(claim.payload(), signer)
    }

    fn index_of(version: &str) -> Digest {
        Digest::of(format!("the index of {version}").as_bytes())
    }

    const NOTHING: Since<'static> = Since {
        runs: None,
        taken: Ok(None),
    };

    fn running(runs: &Digest) -> Since<'_> {
        Since {
            runs: Some(runs),
            ..NOTHING
        }
    }

    // Requirement: The moves begin with the first one to the version that runs

    /// A chain that moved to each of `versions` in turn.
    fn chain(versions: &[&str]) -> Vec<Envelope> {
        chain_in(versions, |_| &Origin::NONE)
    }

    /// [`chain`], whose `nth` move names the repository that `origin` gives.
    fn chain_in<'a>(versions: &[&str], origin: impl Fn(usize) -> &'a Origin) -> Vec<Envelope> {
        let mut chain: Vec<Envelope> = Vec::new();
        let mut from = None;
        for (nth, version) in versions.iter().enumerate() {
            let to = Moved {
                version: Version::new(*version),
                index: index_of(version),
            };
            let promotion = Promotion {
                channel: stable().name,
                component: ComponentName::new("web"),
                to: to.clone(),
                from: from.replace(to),
                predecessor: chain.last().map(Envelope::digest),
                asker: Asker::Ci,
                cause: None,
                executor: None,
                policy: Satisfied {
                    revision: revision(),
                    claims: vec![],
                },
                at: 1_767_225_600 + nth as u64,
            };
            let claim = promotion.claim(revision()).naming(origin(nth), None);
            chain.push(signed(claim.payload(), "ci"));
        }
        chain
    }

    // Requirement: The moves begin anew under a new address

    /// The channel moved two times in `acme/store`, which then became
    /// `acme/shop`. The moves go back to the first one there and no further,
    /// whatever runs and whatever the tool remembers.
    #[test]
    fn moves_begin_with_the_first_one_under_the_address_of_the_last() {
        let at = |address: &str| Origin {
            address: timber_seams::Address::parse(address),
            branch: None,
        };
        // An address is one whatever its letters' case.
        let [store, shop, again] =
            ["store", "shop", "Shop"].map(|name| at(&format!("https://github.com/acme/{name}")));
        let versions = ["1.0.0", "1.1.0", "1.2.0", "1.3.0"];
        let chain = chain_in(&versions, |nth| match nth {
            0 | 1 => &store,
            2 => &shop,
            _ => &again,
        });
        let runs = index_of("1.1.0");
        for since in [NOTHING, running(&runs)] {
            assert_eq!(moves(&stable(), &chain, since).unwrap(), chain[2..]);
        }
        assert_eq!(every_move(&stable(), &chain).unwrap(), chain[2..]);
        // Up to the last move before the rename, they are the earlier one's.
        let before = &chain[..2];
        assert_eq!(moves(&stable(), before, NOTHING).unwrap(), *before);
    }

    #[test]
    fn moves_begin_with_the_first_one_to_the_version_that_runs() {
        let chain = chain(&["0.9.0", "1.0.0", "1.1.0", "1.2.0"]);
        let moves = moves(&stable(), &chain, running(&index_of("1.0.0")));
        assert_eq!(moves.unwrap(), chain[1..]);
    }

    #[test]
    fn moves_begin_with_the_first_one_to_a_version_that_the_channel_came_back_to() {
        let chain = chain(&["0.9.0", "1.0.0", "1.1.0", "1.0.0", "1.2.0"]);
        let moves = moves(&stable(), &chain, running(&index_of("1.0.0")));
        assert_eq!(moves.unwrap(), chain[1..]);
    }

    // Requirement: The moves go back to the one that the deploy tool names

    /// The tool deployed 1.2.0 and stopped before it kept that move: it
    /// remembers the one to 1.0.0, which 1.2.0 does not lead back to.
    #[test]
    fn moves_go_back_to_the_one_that_the_tool_last_took() {
        let chain = chain(&["0.9.0", "1.0.0", "1.1.0", "1.2.0"]);
        let runs = index_of("1.2.0");
        let from = |runs: &Digest, taken: SeamResult<Option<Digest>>| {
            let taken = taken.as_ref().map(Option::as_ref);
            let since = Since {
                taken,
                ..running(runs)
            };
            moves(&stable(), &chain, since).unwrap()
        };
        let named = |nth: usize| Ok(Some(chain[nth].payload_digest()));
        assert_eq!(from(&runs, Ok(None)), chain[3..]);
        assert_eq!(from(&runs, named(1)), chain[1..]);
        // One that is newer than what runs cuts nothing off.
        assert_eq!(from(&index_of("1.0.0"), named(3)), chain[1..]);
        // One that the chain lacks, and a tool that does not answer.
        assert_eq!(from(&runs, Ok(Some(index_of("no move")))), chain);
        let not = SeamError::unreadable(&timber_seams::Source::host("tool"), "it", None);
        assert_eq!(from(&runs, Err(not)), chain);
    }

    // Requirement: The proof holds every move where no start is known

    /// An installation that runs nothing and one whose state cannot be read
    /// give no index alike.
    #[test]
    fn moves_are_every_one_where_nothing_says_what_runs() {
        let chain = chain(&["1.0.0", "1.1.0", "1.2.0"]);
        assert_eq!(moves(&stable(), &chain, NOTHING).unwrap(), chain);
    }

    #[test]
    fn moves_are_every_one_where_none_is_to_what_runs() {
        let chain = chain(&["1.0.0", "1.1.0", "1.2.0"]);
        let another = index_of("a version of another channel");
        assert_eq!(moves(&stable(), &chain, running(&another)).unwrap(), chain);
    }

    #[test]
    fn moves_of_a_chain_with_a_claim_that_is_none_are_unreadable_naming_it() {
        let mut chain = chain(&["1.0.0", "1.1.0"]);
        let test = claim(&index_of("1.0.0"), ClaimKind::Test, "ci");
        chain.insert(0, test.clone());
        let Err(SeamError::Unreadable(not)) = moves(&stable(), &chain, running(&index_of("1.1.0")))
        else {
            panic!("the moves were answered");
        };
        assert!(not.what.contains(test.digest().as_str()), "{not:?}");
    }

    // Requirement: The proof holds the version's index as its store holds it
    // Requirement: The proof holds every claim of the version

    /// The version 1.2.0 of `web` with `worker` and `page`, in a store.
    struct Held {
        store: FakeStore,
        index: Digest,
        meta: IndexMeta,
        worker: Digest,
        page: Digest,
    }

    fn held() -> Held {
        let store = FakeStore::new();
        let version = Version::new("1.2.0");
        let artifact = |name: &str| {
            let (kind, name) = (Ecosystem::new("file"), EcosystemName::new(name));
            let meta = ArtifactMeta::new(kind, name.clone(), version.clone()).unwrap();
            let layers = vec![store.put_bytes(name.as_str().as_bytes()).unwrap().digest];
            let manifest = Manifest::Artifact {
                meta: meta.clone(),
                layers,
            };
            let digest = store.put_artifact(&manifest).unwrap().digest;
            Artifact { digest, meta }
        };
        let artifacts = vec![artifact("worker"), artifact("page")];
        let (worker, page) = (artifacts[0].digest.clone(), artifacts[1].digest.clone());
        let meta = IndexMeta::new(ComponentName::new("web"), version, artifacts).unwrap();
        let index = Manifest::Index(meta.clone());
        Held {
            index: store.put_artifact(&index).unwrap().digest,
            store,
            meta,
            worker,
            page,
        }
    }

    impl Held {
        fn proof(&self) -> SeamResult<Proof> {
            let index = (&self.index, &self.meta);
            gathered(&self.store, index, &stable(), &chain(&["1.2.0"]), NOTHING)
        }

        fn attach(&self, subject: &Digest, claim: &Envelope) {
            self.store.attach(subject, claim).unwrap();
        }
    }

    #[test]
    fn records_hold_the_versions_index_alone_in_bytes_of_its_digest() {
        let held = held();
        let proof = held.proof().unwrap();
        let [(digest, Bytes(bytes))] = proof.indexes.iter().collect::<Vec<_>>()[..] else {
            panic!("{:?}", proof.indexes);
        };
        assert_eq!((digest, &Digest::of(bytes)), (&held.index, &held.index));
        assert_eq!(proof.moves, chain(&["1.2.0"]));
    }

    // Requirement: The proof holds the manifest of each artifact

    #[test]
    fn records_hold_the_manifest_of_each_artifact_in_bytes_of_its_digest() {
        let held = held();
        let manifests = held.proof().unwrap().manifests;
        let digests: BTreeSet<&Digest> = manifests.keys().collect();
        assert_eq!(digests, BTreeSet::from([&held.worker, &held.page]));
        for (digest, Bytes(bytes)) in &manifests {
            assert_eq!(*digest, Digest::of(bytes));
        }
    }

    /// The index's come first and then each artifact's in the index's order,
    /// whoever signed them, of a kind that timber does not know too, and
    /// each as its signer made it.
    #[test]
    fn records_hold_every_claim_in_the_indexs_order_and_unaltered() {
        let held = held();
        let link = claim(&held.index, ClaimKind::Link, "ci");
        let page = claim(&held.page, ClaimKind::Provenance, "ci");
        let worker = claim(&held.worker, ClaimKind::Provenance, "ci");
        let stranger = claim(&held.worker, ClaimKind::Test, "a stranger");
        let unknown = signed(
            br#"{"predicateType":"https://later.example"}"#.to_vec(),
            "ci",
        );
        held.attach(&held.page, &page);
        held.attach(&held.worker, &worker);
        held.attach(&held.worker, &stranger);
        held.attach(&held.worker, &unknown);
        held.attach(&held.index, &link);
        let claims = held.proof().unwrap().claims;
        assert_eq!(claims, [link, worker, stranger, unknown, page]);
    }

    #[test]
    fn records_hold_a_claim_beside_two_digests_once() {
        let held = held();
        let both = claim(&held.index, ClaimKind::Link, "ci");
        for subject in [&held.index, &held.worker, &held.page] {
            held.attach(subject, &both);
        }
        assert_eq!(held.proof().unwrap().claims, [both]);
    }

    /// Claims, and then the index's bytes, not read, and a manifest not held:
    /// the store's answer is the whole answer.
    #[test]
    fn records_with_a_part_that_cannot_be_read_are_that_answer() {
        for op in [StoreOp::ClaimsOf, StoreOp::BytesOf] {
            let held = held();
            held.store
                .fault(op, Fault::Unreadable("503".into()), Times::Once);
            let Err(SeamError::Unreadable(not)) = held.proof() else {
                panic!("a proof that lacks {op:?} was answered");
            };
            assert_eq!(not.said.as_deref(), Some("503"));
            assert!(held.proof().is_ok());
        }
        let mut held = held();
        let lacks = Digest::of(b"never put");
        let meta = held.meta.artifacts()[1].meta.clone();
        let mut artifacts = held.meta.artifacts().to_vec();
        artifacts[1] = Artifact {
            digest: lacks.clone(),
            meta,
        };
        let (web, version) = (ComponentName::new("web"), Version::new("1.2.0"));
        held.meta = IndexMeta::new(web, version, artifacts).unwrap();
        let answer = held.proof();
        assert!(matches!(answer, Err(SeamError::Absent(_))), "{answer:?}");
    }
}
