//! A channel's name moved in the store to the version that the chain's
//! checked head is about, and a race lost on the name reported and repaired
//! from the drive store, never retried blind
//! (a-store-profile-declares-whether-its-names-take-a-condition,
//! a-name-moves-only-from-the-digest-it-is-expected-at). A chain is
//! read through the drive store and nothing is written to it, and one
//! that the drive store answered as last read is no source of a head
//! (every-act-resolves-a-name-to-a-digest-first); the store name a
//! channel takes is the caller's.

use serde::Serialize;
use timber_seams::{
    ChannelId, Claim, ClaimKind, Digest, DriveStore, Envelope, Name, Read, Seam, SeamError,
    SeamResult, Source, Store, Why,
};

use crate::BOUND;

/// What following the chain's head answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "followed", rename_all = "snake_case")]
pub enum Followed {
    /// The name moved from where the caller expected it to `to`, the
    /// digest the head promotion is about.
    Moved { to: Digest },
    /// The name was at `at`, the digest the head promotion is about,
    /// already, and nothing was written.
    There { at: Digest },
    /// Another writer had moved the name to `found`, or away from every
    /// digest; the name was moved once from there to `to`, the digest
    /// the head promotion is about
    /// (a-store-profile-declares-whether-its-names-take-a-condition).
    LostRace { found: Option<Digest>, to: Digest },
}

/// The claims of `channel`'s chain as the drive store's source holds them;
/// unreadable naming the chain, with the drive store's words, where the drive store
/// answered it as last read, whose head may be behind the one held; any
/// other answer as the drive store gives it.
pub(crate) fn from_source(
    drive_store: &dyn DriveStore,
    channel: &ChannelId,
) -> SeamResult<Vec<Envelope>> {
    let chain = drive_store.chain(channel)?;
    if let Read::Kept { said, .. } = chain.read {
        return Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            format!("the chain of {channel}"),
            Some(said),
        ));
    }
    Ok(chain.claims)
}

/// The claim at the head of `claims`, `channel`'s chain, and the digest
/// it is a promotion about: absent for an empty chain; unreadable
/// naming the head where it holds no promotion claim of timber's form.
pub(crate) fn head_of(channel: &ChannelId, claims: &[Envelope]) -> SeamResult<(Envelope, Digest)> {
    let Some(head) = claims.last() else {
        return Err(SeamError::absent(
            &Source::new(Seam::DriveStore, BOUND),
            format!("chain of {channel}"),
        ));
    };
    match Claim::from_envelope(head) {
        Some(claim) if claim.kind == ClaimKind::Promotion => Ok((head.clone(), claim.subject)),
        _ => Err(SeamError::unreadable(
            &Source::new(Seam::DriveStore, BOUND),
            format!("the head of the chain of {channel}, {}", head.digest()),
            Some(format!(
                "{} holds no promotion claim of timber's form",
                head.digest()
            )),
        )),
    }
}

/// `name`, the store name a channel takes, moved from `expected` to `to`,
/// the index of a head that the caller read and checked: nothing of a chain
/// is read here, and the core moves a channel's name through
/// [`mirror`](crate::promotion::mirror), which checks the head first
/// (each-apply-checks-the-whole-move-it-runs,
/// a-store-profile-declares-whether-its-names-take-a-condition). A refusal
/// naming `to` is the name already there; one naming any other is a lost
/// race, answered with where the name was found after one move from there
/// to `to`, whose own refusal is the answer. The caller's move is never
/// retried.
pub(crate) fn brought(
    store: &dyn Store,
    name: &Name,
    to: Digest,
    expected: Option<&Digest>,
) -> SeamResult<Followed> {
    let found = match store.name(name, &to, expected) {
        Ok(()) => return Ok(Followed::Moved { to }),
        Err(SeamError::Refused(r)) => match &r.why {
            Why::NameAt { at: Some(at) } if *at == to => return Ok(Followed::There { at: to }),
            Why::NameAt { at } => at.clone(),
            _ => return Err(SeamError::Refused(r)),
        },
        Err(not) => return Err(not),
    };
    store.name(name, &to, found.as_ref())?;
    Ok(Followed::LostRace { found, to })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use serde_json::json;
    use timber_fakes::{FakeDriveStore, FakeStore, StoreOp};
    use timber_seams::{
        ChannelName, Envelope, Held, Manifest, Put, Revision, Signature, SignerId, IN_TOTO,
    };

    use super::*;

    fn stable() -> ChannelId {
        ChannelId::new(None, ChannelName::new("stable"))
    }

    fn channel_name() -> Name {
        Name::new("stable")
    }

    fn signed(subject: &Digest, kind: ClaimKind) -> Envelope {
        let claim = Claim {
            subject: subject.clone(),
            kind,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({ "channel": "stable" }),
        };
        Envelope::signed(
            IN_TOTO,
            claim.payload(),
            Signature {
                signer: SignerId::new("gate"),
                keyid: String::new(),
                sig: vec![9],
                material: None,
            },
        )
    }

    /// A drive store whose chain of `stable` promotes `first`, then `head`.
    fn drive_store(first: &Digest, head: &Digest) -> FakeDriveStore {
        let drive_store = FakeDriveStore::new();
        let one = signed(first, ClaimKind::Promotion);
        drive_store.append(&stable(), &one, None).unwrap();
        drive_store
            .append(
                &stable(),
                &signed(head, ClaimKind::Promotion),
                Some(&one.digest()),
            )
            .unwrap();
        drive_store
    }

    fn names(store: &FakeStore) -> usize {
        store
            .calls()
            .iter()
            .filter(|c| c.op == StoreOp::Name)
            .count()
    }

    fn digests() -> (Digest, Digest, Digest) {
        (
            Digest::of(b"the version before"),
            Digest::of(b"the head's version"),
            Digest::of(b"another writer's version"),
        )
    }

    #[test]
    fn a_head_that_is_no_promotion_is_unreadable_naming_it() {
        let (_, head, _) = digests();
        let acceptance = signed(&head, ClaimKind::Acceptance);
        match head_of(&stable(), std::slice::from_ref(&acceptance)) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains(acceptance.digest().as_str()), "{u:?}")
            }
            other => panic!("answered {other:?}"),
        }
    }

    #[test]
    fn a_chain_read_as_last_read_is_unreadable_with_the_drive_stores_words() {
        let (before, head, _) = digests();
        let drive_store = drive_store(&before, &head);
        drive_store.chain(&stable()).unwrap();
        drive_store.unreachable("ref unreadable");
        match from_source(&drive_store, &stable()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source.seam, Seam::DriveStore);
                assert_eq!(u.what, "the chain of stable");
                assert_eq!(u.said.as_deref(), Some("ref unreadable"));
            }
            other => panic!("a chain read as last read answered {other:?}"),
        }
    }

    #[test]
    fn a_name_already_at_the_heads_digest_is_answered_there() {
        let (before, head, _) = digests();
        let store = FakeStore::new();
        store.name(&channel_name(), &head, None).unwrap();
        assert_eq!(
            brought(&store, &channel_name(), head.clone(), Some(&before)),
            Ok(Followed::There { at: head.clone() })
        );
        assert_eq!(names(&store), 2, "more than the caller's move was asked");
        assert_eq!(store.resolve(&channel_name()), Ok(head));
    }

    /// A store a second writer moves the name in once, to `then`, right
    /// after the first move it is asked.
    struct Racing {
        inner: FakeStore,
        then: Digest,
        asked: Cell<usize>,
    }

    impl Store for Racing {
        fn put_bytes(&self, bytes: &[u8]) -> SeamResult<Put> {
            self.inner.put_bytes(bytes)
        }
        fn put_artifact(&self, manifest: &Manifest) -> SeamResult<Put> {
            self.inner.put_artifact(manifest)
        }
        fn put_copy(&self, manifest: &Manifest, digest: &Digest) -> SeamResult<Put> {
            self.inner.put_copy(manifest, digest)
        }
        fn attach(&self, subject: &Digest, attestation: &Envelope) -> SeamResult<Put> {
            self.inner.attach(subject, attestation)
        }
        fn claims_of(&self, digest: &Digest) -> SeamResult<Vec<Envelope>> {
            self.inner.claims_of(digest)
        }
        fn name(&self, name: &Name, to: &Digest, expected: Option<&Digest>) -> SeamResult<()> {
            self.asked.set(self.asked.get() + 1);
            let answer = self.inner.name(name, to, expected);
            if self.asked.get() == 1 {
                let at = self.inner.resolve(name).ok();
                self.inner.name(name, &self.then, at.as_ref()).unwrap();
            }
            answer
        }
        fn resolve(&self, name: &Name) -> SeamResult<Digest> {
            self.inner.resolve(name)
        }
        fn read(&self, digest: &Digest) -> SeamResult<Held> {
            self.inner.read(digest)
        }
        fn versions(
            &self,
            ecosystem: &timber_seams::Ecosystem,
            name: &timber_seams::EcosystemName,
        ) -> SeamResult<Vec<timber_seams::Version>> {
            self.inner.versions(ecosystem, name)
        }
        fn cache_entries(
            &self,
        ) -> SeamResult<Vec<(timber_seams::BuildId, SeamResult<timber_seams::Pushed>)>> {
            self.inner.cache_entries()
        }
        fn remove_cache_entry(
            &self,
            build: &timber_seams::BuildId,
            at: &timber_seams::Digest,
        ) -> SeamResult<()> {
            self.inner.remove_cache_entry(build, at)
        }
    }

    #[test]
    fn a_repair_refused_in_turn_is_the_answer_and_nothing_is_retried() {
        let (before, head, other) = digests();
        let again = Digest::of(b"a third writer's version");
        let store = Racing {
            inner: FakeStore::new(),
            then: again.clone(),
            asked: Cell::new(0),
        };
        store.inner.name(&channel_name(), &other, None).unwrap();
        match brought(&store, &channel_name(), head, Some(&before)) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::NameAt {
                    at: Some(again.clone())
                }
            ),
            other => panic!("a repair refused answered {other:?}"),
        }
        assert_eq!(store.asked.get(), 2, "a move was retried");
        assert_eq!(store.resolve(&channel_name()), Ok(again));
    }
}
