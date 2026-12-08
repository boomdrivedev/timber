//! A channel's name moved in the store to the version the ledger's head
//! promotion is about, and a race lost on the name reported and repaired
//! from the ledger, never retried blind
//! (a-store-profile-declares-whether-its-names-take-a-condition,
//! a-name-moves-only-from-the-digest-it-is-expected-at). The chain is
//! read through the ledger seam and nothing is written to it, and a
//! chain the ledger answered as last read moves no name
//! (every-act-resolves-a-name-to-a-digest-first); the store name a
//! channel takes is the caller's.

use serde::Serialize;
use timber_seams::{
    ChannelId, Claim, ClaimKind, Digest, Envelope, Ledger, Name, Read, Seam, SeamError, SeamResult,
    Source, Store, Why,
};

use crate::BOUND;

/// What following the ledger's head answers.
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

/// The digest the head of `channel`'s chain is a promotion about:
/// absent for an empty chain and refused naming a fork, as the ledger
/// answers them
/// (a-promotion-is-appended-only-after-its-predecessor-is-the-head);
/// unreadable naming the head when it holds no promotion claim of
/// timber's form, and unreadable naming the chain, with the ledger's
/// words, when the ledger answered it as last read, whose head may be
/// behind the one held.
fn head(ledger: &dyn Ledger, channel: &ChannelId) -> SeamResult<Digest> {
    Ok(head_of(channel, &from_source(ledger, channel)?)?.1)
}

/// The claims of `channel`'s chain as the ledger's source holds them;
/// unreadable naming the chain, with the ledger's words, where the ledger
/// answered it as last read, whose head may be behind the one held; any
/// other answer as the ledger gives it.
pub(crate) fn from_source(ledger: &dyn Ledger, channel: &ChannelId) -> SeamResult<Vec<Envelope>> {
    let chain = ledger.chain(channel)?;
    if let Read::Kept { said, .. } = chain.read {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Ledger, BOUND),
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
            &Source::new(Seam::Ledger, BOUND),
            format!("chain of {channel}"),
        ));
    };
    match Claim::from_envelope(head) {
        Some(claim) if claim.kind == ClaimKind::Promotion => Ok((head.clone(), claim.subject)),
        _ => Err(SeamError::unreadable(
            &Source::new(Seam::Ledger, BOUND),
            format!("the head of the chain of {channel}, {}", head.digest()),
            Some(format!(
                "{} holds no promotion claim of timber's form",
                head.digest()
            )),
        )),
    }
}

/// `name`, the store name `channel` takes, moved from `expected` to the
/// digest the head of the channel's chain is about
/// (a-store-profile-declares-whether-its-names-take-a-condition). A
/// refusal naming that digest is the name already there; one naming any
/// other is a lost race, answered with where the name was found after
/// one move from there to the head's digest, whose own refusal is the
/// answer. The caller's move is never retried, and nothing is written to
/// the ledger.
pub fn follow(
    store: &dyn Store,
    ledger: &dyn Ledger,
    channel: &ChannelId,
    name: &Name,
    expected: Option<&Digest>,
) -> SeamResult<Followed> {
    let to = head(ledger, channel)?;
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
    use timber_fakes::{FakeLedger, FakeStore, StoreOp};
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

    /// A ledger whose chain of `stable` promotes `first`, then `head`.
    fn ledger(first: &Digest, head: &Digest) -> FakeLedger {
        let ledger = FakeLedger::new();
        let one = signed(first, ClaimKind::Promotion);
        ledger.append(&stable(), &one, None).unwrap();
        ledger
            .append(
                &stable(),
                &signed(head, ClaimKind::Promotion),
                Some(&one.digest()),
            )
            .unwrap();
        ledger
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
    fn the_name_moves_to_the_heads_digest() {
        let (before, head, _) = digests();
        let (store, ledger) = (FakeStore::new(), ledger(&before, &head));
        store.name(&channel_name(), &before, None).unwrap();
        assert_eq!(
            follow(&store, &ledger, &stable(), &channel_name(), Some(&before)),
            Ok(Followed::Moved { to: head.clone() })
        );
        assert_eq!(store.resolve(&channel_name()), Ok(head));
        assert_eq!(names(&store), 2);
    }

    #[test]
    fn an_empty_chain_is_absent_and_a_fork_refused_and_neither_writes_the_store() {
        let (before, head, other) = digests();
        let store = FakeStore::new();
        let empty = FakeLedger::new();
        assert!(matches!(
            follow(&store, &empty, &stable(), &channel_name(), None),
            Err(SeamError::Absent(a)) if a.what == "chain of stable"
        ));
        let forked = FakeLedger::new();
        let root = signed(&before, ClaimKind::Promotion);
        forked.append(&stable(), &root, None).unwrap();
        let (a, b) = (
            signed(&head, ClaimKind::Promotion),
            signed(&other, ClaimKind::Promotion),
        );
        forked.fork(&stable(), &a, &b);
        match follow(&store, &forked, &stable(), &channel_name(), Some(&before)) {
            Err(SeamError::Refused(r)) => assert_eq!(
                r.why,
                Why::Fork {
                    predecessor: Some(root.digest()),
                    claims: vec![a.digest(), b.digest()],
                }
            ),
            other => panic!("a forked chain answered {other:?}"),
        }
        assert_eq!(store.calls().len(), 0, "the store was asked something");
    }

    #[test]
    fn a_head_that_is_no_promotion_is_unreadable_naming_it() {
        let (_, head, _) = digests();
        let (store, ledger) = (FakeStore::new(), FakeLedger::new());
        let acceptance = signed(&head, ClaimKind::Acceptance);
        ledger.append(&stable(), &acceptance, None).unwrap();
        match follow(&store, &ledger, &stable(), &channel_name(), None) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains(acceptance.digest().as_str()), "{u:?}")
            }
            other => panic!("answered {other:?}"),
        }
        assert_eq!(names(&store), 0);
    }

    #[test]
    fn a_chain_read_as_last_read_is_unreadable_with_the_ledgers_words_and_the_store_asked_nothing()
    {
        let (before, head, _) = digests();
        let (store, ledger) = (FakeStore::new(), ledger(&before, &head));
        ledger.chain(&stable()).unwrap();
        ledger.unreachable("ref unreadable");
        match follow(&store, &ledger, &stable(), &channel_name(), Some(&before)) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source.seam, Seam::Ledger);
                assert_eq!(u.what, "the chain of stable");
                assert_eq!(u.said.as_deref(), Some("ref unreadable"));
            }
            other => panic!("a chain read as last read answered {other:?}"),
        }
        assert_eq!(store.calls().len(), 0, "the store was asked something");
    }

    #[test]
    fn a_name_already_at_the_heads_digest_is_answered_there() {
        let (before, head, _) = digests();
        let (store, ledger) = (FakeStore::new(), ledger(&before, &head));
        store.name(&channel_name(), &head, None).unwrap();
        assert_eq!(
            follow(&store, &ledger, &stable(), &channel_name(), Some(&before)),
            Ok(Followed::There { at: head.clone() })
        );
        assert_eq!(names(&store), 2, "more than the caller's move was asked");
        assert_eq!(store.resolve(&channel_name()), Ok(head));
    }

    #[test]
    fn another_writers_move_is_a_lost_race_repaired_with_two_moves_in_all() {
        let (before, head, other) = digests();
        let (store, ledger) = (FakeStore::new(), ledger(&before, &head));
        store.name(&channel_name(), &other, None).unwrap();
        let asked = names(&store);
        assert_eq!(
            follow(&store, &ledger, &stable(), &channel_name(), Some(&before)),
            Ok(Followed::LostRace {
                found: Some(other),
                to: head.clone()
            })
        );
        assert_eq!(names(&store) - asked, 2);
        assert_eq!(store.resolve(&channel_name()), Ok(head));
        assert_eq!(
            ledger.chain(&stable()).unwrap().claims.len(),
            2,
            "the chain changed"
        );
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
        let ledger = ledger(&before, &head);
        match follow(&store, &ledger, &stable(), &channel_name(), Some(&before)) {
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
