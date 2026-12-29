//! The keys' group: who holds a key, held, revoked and never held; how a
//! person's act stands, for good, waiting, revoked and never held, and
//! with no place, and that a head of another tree than the store's holds no
//! act; and a domain that the host holds no ledger of, which is
//! unreadable naming it and never answered as one that holds no key
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation,
//! 57, 58, 59).
//!
//! The rig writes one ledger, which only its own store's writer can: two
//! keys registered, a head of a store, and then the revocation of the
//! second key, where the rig can write one. The group reads it through the
//! seam alone.

use serde::de::DeserializeOwned;
use serde::Serialize;
use timber_fakes::{all_own, none_own, SoftKey, SoftType};
use timber_seams::domain::KeyLine;
use timber_seams::keys::{Holder, LedgerKeys, Place, PrincipalKind, Standing};
use timber_seams::{Digest, Seam, SeamError, SeamResult};

use crate::{ok, Rig, Scenario};

pub const GROUP: &str = "keys";

/// A key that the rig's ledger registered: its line, its principal's id
/// and kind, and the number of the entry that registered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registered {
    pub key: KeyLine,
    pub principal: Digest,
    pub kind: PrincipalKind,
    pub entry: u64,
}

/// The ledger the rig wrote: its domain's digest, a key that stands, a key
/// revoked at the entry `revocation`, and, between that key's registration
/// and its revocation, the head at the entry `head`, which holds the act
/// at `held` and neither that at `waiting` nor that at `late`. There is no
/// `revocation` in an account's ledger, where a member signs each with a
/// touch and no test makes one (no-gate-task-signs-with-a-persons-key): the
/// second key stands there too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub domain: Digest,
    pub stands: Registered,
    pub revoked: Registered,
    pub revocation: Option<u64>,
    pub head: u64,
    /// The place of an act of either key that the head holds.
    pub held: Place,
    /// The place of an act of the key that stands, past the head.
    pub waiting: Place,
    /// The place of an act of the key revoked, past the head.
    pub late: Place,
}

impl Written {
    /// How an act of the key `revoked` stands that no head holds.
    fn past_the_head(&self) -> Standing {
        self.revocation
            .map_or(Standing::Waits, |entry| Standing::Revoked { entry })
    }
}

/// The keys of a host that holds one ledger, made new for each scenario.
pub trait KeysRig: Rig {
    fn keys(&self) -> &dyn LedgerKeys;

    /// The ledger that the host holds.
    fn written(&self) -> Written;
}

pub fn scenarios() -> Vec<Scenario<dyn KeysRig>> {
    vec![
        Scenario {
            name: "a key held, revoked and never held",
            plays: None,
            cites: &[57, 58],
            run: a_key_held_revoked_and_never_held,
        },
        Scenario {
            name: "an act for good, waiting, revoked and never held",
            plays: None,
            cites: &[57, 58],
            run: an_act_for_good_waiting_revoked_and_never_held,
        },
        Scenario {
            name: "a head of another tree holds no act",
            plays: None,
            cites: &[57, 58],
            run: a_head_of_another_tree_holds_no_act,
        },
        Scenario {
            name: "an act with no place",
            plays: None,
            cites: &[58],
            run: an_act_with_no_place,
        },
        Scenario {
            name: "a domain the host holds no ledger of",
            plays: None,
            cites: &[58, 59],
            run: a_domain_with_no_ledger_here,
        },
        // Below this line a later unit adds its scenarios; nothing above it changes.
    ]
}

/// The key that no ledger of a rig registers.
fn stranger() -> KeyLine {
    SoftKey::new(SoftType::Plain, 200).line()
}

/// What `asked` answered, which reads back from its JSON as the same value.
fn read_back<T>(answer: SeamResult<T>, asked: &str) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let answer = ok(answer, asked);
    let written = serde_json::to_string(&answer).expect("an answer is plain data");
    let again: T = serde_json::from_str(&written)
        .unwrap_or_else(|error| panic!("{asked} answered {written}, which does not read: {error}"));
    assert_eq!(again, answer, "{asked} does not read back as answered");
    answer
}

fn a_key_held_revoked_and_never_held(rig: &dyn KeysRig) {
    let (keys, ledger) = (rig.keys(), rig.written());
    let held = |registered: &Registered, revoked| Holder::Held {
        principal: registered.principal.clone(),
        kind: registered.kind,
        registered: registered.entry,
        revoked,
    };
    let holder = |key: &KeyLine, asked: &str| read_back(keys.holder(&ledger.domain, key), asked);
    assert_eq!(
        holder(&ledger.stands.key, "the holder of a key that stands"),
        held(&ledger.stands, None)
    );
    assert_eq!(
        holder(&ledger.revoked.key, "the holder of a key revoked"),
        held(&ledger.revoked, ledger.revocation)
    );
    assert_eq!(
        holder(&stranger(), "the holder of a key never held"),
        Holder::Never
    );
}

fn an_act_for_good_waiting_revoked_and_never_held(rig: &dyn KeysRig) {
    let (keys, ledger) = (rig.keys(), rig.written());
    let standing = |key: &KeyLine, principal: &Digest, place: &Place, asked: &str| {
        read_back(
            keys.standing(&ledger.domain, key, principal, Some(place), &all_own),
            asked,
        )
    };
    let (stands, revoked) = (&ledger.stands, &ledger.revoked);
    let for_good = Standing::ForGood { entry: ledger.head };
    assert_eq!(
        standing(
            &stands.key,
            &stands.principal,
            &ledger.held,
            "an act the head holds"
        ),
        for_good
    );
    assert_eq!(
        standing(
            &revoked.key,
            &revoked.principal,
            &ledger.held,
            "an act the head holds, whose key was revoked after it"
        ),
        for_good
    );
    assert_eq!(
        standing(
            &stands.key,
            &stands.principal,
            &ledger.waiting,
            "an act no head holds, whose key stands"
        ),
        Standing::Waits
    );
    assert_eq!(
        standing(
            &revoked.key,
            &revoked.principal,
            &ledger.late,
            "an act no head holds, whose key was revoked"
        ),
        ledger.past_the_head()
    );
    assert_eq!(
        standing(
            &stranger(),
            &stands.principal,
            &ledger.late,
            "an act of a key never held"
        ),
        Standing::NeverHeld
    );
    assert_eq!(
        standing(
            &revoked.key,
            &Digest::of(b"another principal"),
            &ledger.late,
            "an act of a key held by another principal"
        ),
        Standing::NeverHeld
    );
}

fn a_head_of_another_tree_holds_no_act(rig: &dyn KeysRig) {
    let (keys, ledger) = (rig.keys(), rig.written());
    let standing = |registered: &Registered, asked: &str| {
        let (key, principal) = (&registered.key, &registered.principal);
        read_back(
            keys.standing(
                &ledger.domain,
                key,
                principal,
                Some(&ledger.held),
                &none_own,
            ),
            asked,
        )
    };
    assert_eq!(
        standing(
            &ledger.stands,
            "an act that a head of another tree reaches, whose key stands"
        ),
        Standing::Waits
    );
    assert_eq!(
        standing(
            &ledger.revoked,
            "an act that a head of another tree reaches, whose key was revoked"
        ),
        ledger.past_the_head()
    );
}

fn an_act_with_no_place(rig: &dyn KeysRig) {
    let (keys, ledger) = (rig.keys(), rig.written());
    let standing = |key: &KeyLine, principal: &Digest, asked: &str| {
        read_back(
            keys.standing(&ledger.domain, key, principal, None, &all_own),
            asked,
        )
    };
    assert_eq!(
        standing(
            &ledger.stands.key,
            &ledger.stands.principal,
            "an act with no place, whose key stands"
        ),
        Standing::Waits
    );
    assert_eq!(
        standing(
            &ledger.revoked.key,
            &ledger.revoked.principal,
            "an act with no place, whose key was revoked"
        ),
        ledger.past_the_head()
    );
    assert_eq!(
        standing(
            &stranger(),
            &ledger.stands.principal,
            "an act with no place, of a key never held"
        ),
        Standing::NeverHeld
    );
}

fn a_domain_with_no_ledger_here(rig: &dyn KeysRig) {
    let (keys, ledger) = (rig.keys(), rig.written());
    let other = Digest::of(b"the first entry of a ledger this host holds no copy of");
    let unread = |answer: Result<String, SeamError>, asked: &str| match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, Seam::Domain, "{asked} answered {u:?}");
            assert!(
                u.what.contains(other.as_str()),
                "{asked} answered {u:?}, naming no domain"
            );
        }
        answer => panic!("{asked} answered {answer:?}, not unreadable"),
    };
    let (key, principal) = (&ledger.stands.key, &ledger.stands.principal);
    unread(
        keys.holder(&other, key).map(|held| format!("{held:?}")),
        "the holder of a key in a domain with no ledger here",
    );
    unread(
        keys.standing(&other, key, principal, Some(&ledger.held), &all_own)
            .map(|standing| format!("{standing:?}")),
        "the standing of an act in a domain with no ledger here",
    );
}
