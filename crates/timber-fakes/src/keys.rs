//! The fake of the keys of the host's ledgers: the domains a test sets,
//! each with its keys, who holds each, the entry that registered it and
//! the entry that revoked it, and how each act a test names stands, by its
//! envelope or by its place. An act a test says nothing of counts for good
//! where its key is held and not revoked. A domain no test set is
//! unreadable naming it, as one the host holds no ledger of. Every call is
//! recorded (a-fake-is-proved-by-its-seams-suite-alone).

use std::collections::BTreeMap;

use serde_json::json;
use timber_seams::domain::KeyLine;
use timber_seams::keys::{
    first_own, HeldHead, Holder, LedgerKeys, OwnTree, Place, PrincipalKind, Standing,
};
use timber_seams::{Digest, Member, Seam, SeamError, SeamResult, Source};

use crate::{Fake, FakeDriveStore};

/// Why the fake host holds no ledger of a domain that no test set.
const NO_LEDGER: &str = "no ledger of this host opens with that entry";

/// The fake keys' operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeysOp {
    Unheld,
    Holder,
    Standing,
}

/// A key as a test set it held.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HeldKey {
    principal: Digest,
    kind: PrincipalKind,
    registered: u64,
    revoked: Option<u64>,
}

/// The keys of each domain set, by the domain's digest and the key's line;
/// the acts scripted, by envelope and by place; and the drive store whose
/// numbers tell which envelope a place holds.
pub struct KeysState {
    domains: BTreeMap<Digest, BTreeMap<String, HeldKey>>,
    envelopes: BTreeMap<Digest, Standing>,
    places: BTreeMap<Place, Standing>,
    heads: BTreeMap<Digest, Vec<HeldHead>>,
    drive_store: FakeDriveStore,
}

/// What `own` answers of a test's heads, where each is of the store's own
/// tree.
pub fn all_own(heads: &[HeldHead]) -> SeamResult<Vec<bool>> {
    Ok(vec![true; heads.len()])
}

/// What `own` answers of a test's heads, where none is of the store's own
/// tree.
pub fn none_own(heads: &[HeldHead]) -> SeamResult<Vec<bool>> {
    Ok(vec![false; heads.len()])
}

impl HeldKey {
    /// How an act of the key stands by `head`, the entry of the first head
    /// that holds it, none where no head does.
    fn at(&self, head: Option<u64>) -> Standing {
        let before = |entry: u64| head.is_none_or(|head| entry < head);
        match (before(self.registered), self.revoked, head) {
            (false, _, _) => Standing::NeverHeld,
            (true, Some(entry), _) if before(entry) => Standing::Revoked { entry },
            (true, _, Some(entry)) => Standing::ForGood { entry },
            (true, _, None) => Standing::Waits,
        }
    }
}

impl KeysState {
    /// The keys of `domain`: unreadable naming it where no test set it.
    fn keys(&self, domain: &Digest, source: &Source) -> SeamResult<&BTreeMap<String, HeldKey>> {
        self.domains.get(domain).ok_or_else(|| {
            SeamError::unreadable(
                source,
                format!("the ledger of the domain {domain}"),
                Some(NO_LEDGER.into()),
            )
        })
    }
}

/// The keys of the host's ledgers in memory.
pub type FakeKeys = Fake<KeysState, KeysOp>;

impl FakeKeys {
    /// The keys of a host that holds no ledger, whose acts are held in
    /// `drive_store`.
    pub fn new(drive_store: &FakeDriveStore) -> Self {
        Fake::with(
            Seam::Domain,
            KeysState {
                domains: BTreeMap::new(),
                envelopes: BTreeMap::new(),
                places: BTreeMap::new(),
                heads: BTreeMap::new(),
                drive_store: drive_store.clone(),
            },
        )
    }

    /// The host holds a ledger of `domain`, which holds no key a test did
    /// not name.
    pub fn domain(&self, domain: &Digest) {
        self.state().domains.entry(domain.clone()).or_default();
    }

    /// `member`'s key registered for their principal in `domain` at the
    /// ledger's entry `registered`, and standing.
    pub fn holds(&self, domain: &Digest, member: &Member, registered: u64) {
        self.holds_as(domain, member, PrincipalKind::Member, registered);
    }

    /// `held`'s key registered in `domain` at the ledger's entry
    /// `registered` for a principal of the kind `kind`, and standing.
    pub fn holds_as(&self, domain: &Digest, held: &Member, kind: PrincipalKind, registered: u64) {
        self.state()
            .domains
            .entry(domain.clone())
            .or_default()
            .insert(
                held.key.as_str().to_string(),
                HeldKey {
                    principal: held.principal.clone(),
                    kind,
                    registered,
                    revoked: None,
                },
            );
    }

    /// `key`, held in `domain`, revoked at the ledger's entry `at`: an act
    /// of it that a test says nothing of counts for nothing from now.
    pub fn revokes(&self, domain: &Digest, key: &KeyLine, at: u64) {
        self.state()
            .domains
            .get_mut(domain)
            .and_then(|keys| keys.get_mut(key.as_str()))
            .expect("a key is revoked once it is held")
            .revoked = Some(at);
    }

    /// The act whose envelope's digest is `envelope` stands as `standing`,
    /// whatever its key.
    pub fn stands(&self, envelope: &Digest, standing: Standing) {
        self.state().envelopes.insert(envelope.clone(), standing);
    }

    /// The ledger of `domain` holds `heads` of the drive's store, in its
    /// order, from now: each act that a test scripts not stands by the first
    /// of them that reaches it and is of the store's own tree, and by its
    /// key's entries.
    pub fn holds_heads(&self, domain: &Digest, heads: Vec<HeldHead>) {
        self.state().heads.insert(domain.clone(), heads);
    }

    /// The act held at `place` stands as `standing`, whatever its key.
    pub fn stands_at(&self, place: &Place, standing: Standing) {
        self.state().places.insert(place.clone(), standing);
    }
}

impl LedgerKeys for FakeKeys {
    /// Held where a test set the domain.
    fn unheld(&self, domain: &Digest) -> SeamResult<Option<String>> {
        self.ask(
            KeysOp::Unheld,
            json!({ "domain": domain }),
            format!("the ledger of the domain {domain}"),
            |s, _| {
                let held = s.domains.contains_key(domain);
                Ok((!held).then(|| NO_LEDGER.to_string()))
            },
        )
    }

    fn holder(&self, domain: &Digest, key: &KeyLine) -> SeamResult<Holder> {
        self.ask(
            KeysOp::Holder,
            json!({ "domain": domain, "key": key }),
            format!("the ledger of the domain {domain}"),
            |s, source| {
                Ok(match s.keys(domain, source)?.get(key.as_str()) {
                    Some(held) => Holder::Held {
                        principal: held.principal.clone(),
                        kind: held.kind,
                        registered: held.registered,
                        revoked: held.revoked,
                    },
                    None => Holder::Never,
                })
            },
        )
    }

    /// As a test scripts the act, by its place or by the envelope that the
    /// fake drive store holds at it; else by the heads that a test set; else
    /// by its key: never held, revoked,
    /// waiting where it has no place, and for good, at the entry after the
    /// key's registration, where it has one.
    fn standing(
        &self,
        domain: &Digest,
        key: &KeyLine,
        principal: &Digest,
        place: Option<&Place>,
        own: &OwnTree,
    ) -> SeamResult<Standing> {
        // The store is asked before the fake's own state is held, since the
        // fake drive store may be asked within.
        let head = {
            let state = self.state();
            let heads = state.heads.get(domain).cloned();
            drop(state);
            match heads {
                Some(heads) => {
                    let reaching: Vec<HeldHead> = heads
                        .into_iter()
                        .filter(|head| place.is_some_and(|place| head.size >= place.number))
                        .collect();
                    Some(first_own(&reaching, own)?.map(|head| head.entry))
                }
                None => None,
            }
        };
        self.ask(
            KeysOp::Standing,
            json!({ "domain": domain, "key": key, "principal": principal, "place": place }),
            format!("the ledger of the domain {domain}"),
            |s, source| {
                let held = s
                    .keys(domain, source)?
                    .get(key.as_str())
                    .filter(|held| held.principal == *principal);
                let scripted = place.and_then(|place| {
                    s.places.get(place).or_else(|| {
                        let envelope = s.drive_store.envelope_at(place.number)?;
                        s.envelopes.get(&envelope)
                    })
                });
                Ok(match (scripted, held) {
                    (Some(standing), _) => *standing,
                    (None, None) => Standing::NeverHeld,
                    (None, Some(held)) if head.is_some() => held.at(head.flatten()),
                    (
                        None,
                        Some(HeldKey {
                            revoked: Some(entry),
                            ..
                        }),
                    ) => Standing::Revoked { entry: *entry },
                    (None, Some(_)) if place.is_none() => Standing::Waits,
                    (None, Some(held)) => Standing::ForGood {
                        entry: held.registered + 1,
                    },
                })
            },
        )
    }
}

/// What the fake keys do that the group of the keys' seam does not play:
/// the script of one act, the answer of an act told nothing of, and a
/// domain no test set (seam-fakes: The fake keys answer what a test sets).
#[cfg(test)]
mod tests {
    use timber_seams::{ChannelId, ChannelName, DriveStore, Envelope, Placed};

    use super::*;
    use crate::{person, Fault, Times};

    const CASEY: &str = "sha256:7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f7c2f";

    fn acme() -> Digest {
        Digest::of(b"acme's first entry")
    }

    /// A move held in a fake drive store, its place, and keys that hold
    /// `casey`'s at the entry 12 of `acme`.
    fn held() -> (Envelope, Place, Member, FakeKeys) {
        let drive_store = FakeDriveStore::new();
        let envelope = Envelope::signed(
            timber_seams::IN_TOTO,
            b"casey's move".to_vec(),
            timber_seams::Signature {
                signer: timber_seams::SignerId::new("casey"),
                keyid: String::new(),
                sig: vec![1],
                material: None,
            },
        );
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        drive_store.append(&beta, &envelope, None).unwrap();
        let Ok(Placed::At(place)) = drive_store.place(&envelope.digest()) else {
            panic!("the move has no place");
        };
        let (casey, keys) = (person(CASEY), FakeKeys::new(&drive_store));
        keys.holds(&acme(), &casey, 12);
        (envelope, place, casey, keys)
    }

    /// seam-fakes: An act scripted to wait, by its envelope and by its
    /// place.
    #[test]
    fn an_act_scripted_to_wait_waits_and_the_calls_name_what_was_asked() {
        let (envelope, place, casey, keys) = held();
        let standing = || {
            keys.standing(
                &acme(),
                &casey.key,
                &casey.principal,
                Some(&place),
                &all_own,
            )
        };
        keys.stands(&envelope.digest(), Standing::Waits);
        assert_eq!(standing(), Ok(Standing::Waits));
        let call = keys.calls().pop().unwrap();
        assert_eq!(call.op, KeysOp::Standing);
        assert_eq!(
            call.given,
            json!({
                "domain": acme(), "key": casey.key, "principal": casey.principal, "place": place
            })
        );
        keys.stands_at(&place, Standing::Revoked { entry: 28 });
        assert_eq!(standing(), Ok(Standing::Revoked { entry: 28 }));
    }

    /// seam-fakes: An act told nothing of; and with no place it waits, and
    /// once its key is revoked it counts for nothing.
    #[test]
    fn an_act_told_nothing_of_stands_as_its_key_does() {
        let (_, place, casey, keys) = held();
        let standing =
            |place| keys.standing(&acme(), &casey.key, &casey.principal, place, &all_own);
        assert_eq!(standing(Some(&place)), Ok(Standing::ForGood { entry: 13 }));
        assert_eq!(standing(None), Ok(Standing::Waits));
        let another = Digest::of(b"another principal");
        assert_eq!(
            keys.standing(&acme(), &casey.key, &another, Some(&place), &all_own),
            Ok(Standing::NeverHeld)
        );
        keys.revokes(&acme(), &casey.key, 28);
        assert_eq!(standing(Some(&place)), Ok(Standing::Revoked { entry: 28 }));
        assert_eq!(
            keys.holder(&acme(), &casey.key),
            Ok(Holder::Held {
                principal: casey.principal.clone(),
                kind: PrincipalKind::Member,
                registered: 12,
                revoked: Some(28),
            })
        );
        assert_eq!(
            keys.holder(&acme(), &person(another.as_str()).key),
            Ok(Holder::Never)
        );
    }

    /// seam-fakes: A domain no test set; and an answer a test scripts
    /// unreadable.
    #[test]
    fn a_domain_no_test_set_is_unreadable_naming_it() {
        let (_, _, casey, keys) = held();
        let other = Digest::of(b"another domain's first entry");
        match keys.holder(&other, &casey.key) {
            Err(SeamError::Unreadable(u)) => {
                assert!(u.what.contains(other.as_str()), "{}", u.what);
            }
            answer => panic!("a domain no test set answered {answer:?}"),
        }
        keys.domain(&other);
        assert_eq!(keys.holder(&other, &casey.key), Ok(Holder::Never));
        keys.fault(
            KeysOp::Holder,
            Fault::Unreadable("the head is refused".into()),
            Times::Once,
        );
        assert!(matches!(
            keys.holder(&acme(), &casey.key),
            Err(SeamError::Unreadable(u)) if u.said.as_deref() == Some("the head is refused")
        ));
    }
}
