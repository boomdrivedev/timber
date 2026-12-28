//! How a person's act stands, over the fakes: each of the ledger's four
//! answers and what a record and a gate make of it, an act with no place
//! yet, one its store never held, and a ledger that cannot be read
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).

use timber_core::standing::{stands, Stands};
use timber_fakes::{fake_root, person, Fakes, KeysOp};
use timber_seams::keys::{HeldHead, Standing};
use timber_seams::{
    ChannelId, ChannelName, Claim, ClaimKind, Digest, DriveStore as _, Envelope, Made, Member,
    NamedSigner, Revision, SeamError, Signer as _, SignerId, Why,
};

use crate::world::{acme, chuck, CHUCK, MEMBER};

/// The fakes with `chuck` a member whose key `acme`'s ledger holds.
struct Acts {
    fakes: Fakes,
    member: Member,
}

impl Acts {
    fn new() -> Acts {
        let fakes = Fakes::new();
        let member = person(MEMBER);
        fakes.member(&SignerId::new(CHUCK), &member, &acme());
        Acts { fakes, member }
    }

    /// A promotion that `chuck` signed, saying `says`, held nowhere yet.
    fn signed(&self, says: &str) -> Envelope {
        let chuck = SignerId::new(CHUCK);
        self.fakes.signer.hold(&chuck);
        self.fakes
            .signer
            .sign(
                &Claim {
                    subject: Digest::of(b"0.2.0's index"),
                    kind: ClaimKind::Promotion,
                    revision: Revision::new("4f2a9c1"),
                    build: None,
                    body: serde_json::json!({ "says": says }),
                },
                &chuck,
            )
            .unwrap()
    }

    /// [`Acts::signed`], recorded as the first move of `stable`.
    fn recorded(&self) -> Envelope {
        let act = self.signed("a move");
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        self.fakes.drive_store.append(&stable, &act, None).unwrap();
        act
    }

    fn made(&self) -> Made {
        Made {
            signer: SignerId::new(CHUCK),
            expired: false,
            ran: None,
            member: Some(self.member.clone()),
        }
    }

    fn stands(&self, act: &Envelope) -> Stands {
        stands(&self.fakes.seams(), &[chuck()], &self.made(), &act.digest()).unwrap()
    }

    fn fingerprint(&self) -> String {
        timber_core::domain::fingerprint(&self.member.key)
    }
}

fn why(answer: Result<impl std::fmt::Debug, SeamError>) -> Why {
    match answer {
        Err(SeamError::Refused(r)) => r.why,
        other => panic!("answered {other:?}, not refused"),
    }
}

/// A head that holds the act before any revocation: a record and a gate
/// count it, at the ledger's entry.
#[test]
fn an_act_whose_head_entered_first_counts_for_good_at_its_entry() {
    let acts = Acts::new();
    let act = acts.recorded();
    acts.fakes
        .keys
        .stands(&act.digest(), Standing::ForGood { entry: 30 });
    let stands = acts.stands(&act);
    assert_eq!(stands.standing, Standing::ForGood { entry: 30 });
    assert_eq!(stands.counts(), Ok(()));
    assert_eq!(stands.for_good(), Ok(30));
    assert_eq!(stands.key, acts.fingerprint());
    assert!(stands.to_string().contains("entry 30"), "{stands}");
}

/// No head holds the act: a record counts it, and a gate refuses it naming
/// the store's head it waits for.
#[test]
fn an_act_that_waits_counts_on_its_host_and_at_no_gate() {
    let acts = Acts::new();
    let act = acts.recorded();
    acts.fakes.keys.stands(&act.digest(), Standing::Waits);
    let stands = acts.stands(&act);
    assert_eq!(stands.counts(), Ok(()));
    match why(stands.for_good()) {
        Why::ActWaits {
            signer,
            act: named,
            store,
            drive,
        } => {
            assert_eq!((signer.as_str(), named), (CHUCK, act.digest()));
            assert_eq!((Some(store), Some(drive)), (stands.store, stands.drive));
        }
        other => panic!("refused for {other:?}"),
    }
}

/// The key revoked before a head held the act, and a key the ledger never
/// held: both refused by a record and by a gate, naming the fingerprint.
#[test]
fn an_act_of_a_key_revoked_first_or_never_held_counts_for_nothing() {
    let acts = Acts::new();
    let act = acts.recorded();
    let (signer, key) = (SignerId::new(CHUCK), acts.fingerprint());
    for (standing, expected) in [
        (
            Standing::Revoked { entry: 28 },
            Why::KeyRevoked {
                signer: signer.clone(),
                key: key.clone(),
                entry: 28,
            },
        ),
        (Standing::NeverHeld, Why::KeyNeverHeld { signer, key }),
    ] {
        acts.fakes.keys.stands(&act.digest(), standing);
        let stands = acts.stands(&act);
        assert_eq!(why(stands.counts()), expected);
        assert_eq!(why(stands.for_good()), expected);
        assert!(stands.to_string().contains("for nothing"), "{stands}");
    }
}

/// A move that its store's object has not yet taken has no place, and
/// waits whatever head the ledger holds; once it is placed, the ledger
/// answers for the place.
#[test]
fn a_move_with_no_place_yet_waits_and_its_key_answers_for_it() {
    let acts = Acts::new();
    let act = acts.recorded();
    acts.fakes.drive_store.no_place_yet(&act.digest());
    let stands = acts.stands(&act);
    assert_eq!(stands.standing, Standing::Waits);
    assert!(matches!(why(stands.for_good()), Why::ActWaits { .. }));
    let asked = |at: usize| acts.fakes.keys.calls()[at].given["place"].clone();
    assert!(asked(0).is_null(), "{:?}", asked(0));
    acts.fakes.drive_store.placed_now(&act.digest());
    assert!(acts.stands(&act).for_good().is_ok());
    assert!(!asked(1).is_null());
    acts.fakes.drive_store.no_place_yet(&act.digest());
    acts.fakes
        .keys
        .revokes(&acme().domain, &acts.member.key, 35);
    assert_eq!(acts.stands(&act).standing, Standing::Revoked { entry: 35 });
}

/// An act that the drive's store holds not is answered by its key at the
/// last head, and counts at no gate.
#[test]
fn an_act_the_store_holds_not_is_answered_by_its_key() {
    let acts = Acts::new();
    let act = acts.signed("never recorded");
    let stands = acts.stands(&act);
    assert_eq!((&stands.store, stands.standing), (&None, Standing::Waits));
    assert_eq!(stands.counts(), Ok(()));
    assert!(matches!(stands.for_good(), Err(SeamError::Absent(_))));
}

/// An act is asked of the domain that its signer's root pins, for the
/// principal who holds its key.
#[test]
fn an_act_is_asked_of_the_domain_its_signers_root_pins() {
    let acts = Acts::new();
    acts.stands(&acts.recorded());
    let calls = acts.fakes.keys.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].op, KeysOp::Standing);
    assert_eq!(calls[0].given["domain"], acme().domain.as_str());
    assert_eq!(calls[0].given["principal"], MEMBER);
}

/// A domain that the host holds no ledger of: unreadable naming the
/// signer, the root and the domain; and a signature that no member made is
/// refused, asking nothing.
#[test]
fn a_ledger_the_host_lacks_is_unreadable_and_a_hosts_key_is_no_persons() {
    let acts = Acts::new();
    let act = acts.recorded();
    let mut elsewhere = chuck();
    let domain = Digest::of(b"another account's first entry");
    elsewhere.root.as_mut().unwrap().domain = domain.clone();
    match stands(
        &acts.fakes.seams(),
        &[elsewhere],
        &acts.made(),
        &act.digest(),
    ) {
        Err(SeamError::Unreadable(u)) => {
            for part in [CHUCK, "acme", domain.as_str()] {
                assert!(u.what.contains(part), "{}", u.what);
            }
        }
        other => panic!("answered {other:?}"),
    }
    let asked = acts.fakes.keys.calls().len();
    let desk = NamedSigner {
        id: SignerId::new("desk"),
        root: None,
        ..chuck()
    };
    let made = Made {
        signer: desk.id.clone(),
        member: None,
        ..acts.made()
    };
    assert_eq!(
        why(stands(&acts.fakes.seams(), &[desk], &made, &act.digest())),
        Why::Said
    );
    assert_eq!(acts.fakes.keys.calls().len(), asked);
}

/// act-standing: A head of another tree holds no act. The store was deleted
/// and begun anew after the ledger took a head of it, and the key was
/// revoked after that head: a move recorded now counts for nothing, the
/// refusal says which head holds nothing, and a head of the store's own
/// tree, after the revocation, changes nothing of it.
#[test]
fn a_move_in_a_store_begun_anew_is_held_by_no_head_of_the_store_before() {
    let acts = Acts::new();
    let before = HeldHead {
        entry: 7,
        size: 500,
        root: fake_root(500),
        unlisted: None,
    };
    let heads = |heads: &[&HeldHead]| {
        let heads = heads.iter().map(|head| (*head).clone()).collect();
        acts.fakes.keys.holds_heads(&acme().domain, heads);
    };
    heads(&[&before]);
    acts.fakes
        .keys
        .revokes(&acme().domain, &acts.member.key, 20);
    acts.fakes.drive_store.rebuilt();
    let act = acts.recorded();
    let stood = acts.stands(&act);
    assert_eq!(stood.standing, Standing::Revoked { entry: 20 });
    assert_eq!(stood.other_tree.as_ref(), Some(&before));
    for said in [stood.to_string(), stood.for_good().unwrap_err().to_string()] {
        assert!(
            said.contains("the ledger's head at the entry 7, over 500 events")
                && said.contains("holds nothing"),
            "{said}"
        );
    }
    let own = HeldHead {
        entry: 21,
        size: 1,
        root: acts.fakes.drive_store.tree().unwrap().root,
        unlisted: None,
    };
    heads(&[&before, &own]);
    assert_eq!(acts.stands(&act).standing, Standing::Revoked { entry: 20 });
}

/// act-standing: A head by a key that the cloud does not list. It holds no
/// act, and the answer names the key by its fingerprint.
#[test]
fn a_head_by_an_unlisted_key_holds_no_act_and_its_key_is_named() {
    let acts = Acts::new();
    let act = acts.recorded();
    let head = HeldHead {
        entry: 7,
        size: 500,
        root: timber_seams::domain::Root::new(""),
        unlisted: Some("1a2b3c4d".into()),
    };
    acts.fakes
        .keys
        .holds_heads(&acme().domain, vec![head.clone()]);
    let stood = acts.stands(&act);
    assert_eq!(stood.standing, Standing::Waits);
    assert_eq!(stood.other_tree.as_ref(), Some(&head));
    let said = stood.to_string();
    assert!(
        said.contains("the ledger's head at the entry 7")
            && said.contains("the key 1a2b3c4d")
            && said.contains("holds nothing"),
        "{said}"
    );
}

/// act-standing: A key registered after a head of another tree. Its act
/// waits, saying which head holds nothing, and counts for good at the head
/// of the store's own tree.
#[test]
fn an_act_of_a_later_key_counts_by_the_head_of_the_stores_own_tree() {
    let acts = Acts::new();
    acts.fakes.keys.holds(&acme().domain, &acts.member, 10);
    let before = HeldHead {
        entry: 7,
        size: 500,
        root: fake_root(500),
        unlisted: None,
    };
    acts.fakes
        .keys
        .holds_heads(&acme().domain, vec![before.clone()]);
    acts.fakes.drive_store.rebuilt();
    let act = acts.recorded();
    let stood = acts.stands(&act);
    assert_eq!(stood.standing, Standing::Waits);
    match stood.for_good() {
        Err(SeamError::Refused(r)) => {
            assert!(matches!(r.why, Why::ActWaits { .. }), "{:?}", r.why);
            assert!(r.said.unwrap_or_default().contains("another tree"));
        }
        other => panic!("answered {other:?}"),
    }
    let own = HeldHead {
        entry: 11,
        size: 1,
        root: acts.fakes.drive_store.tree().unwrap().root,
        unlisted: None,
    };
    acts.fakes
        .keys
        .holds_heads(&acme().domain, vec![before, own]);
    assert_eq!(acts.stands(&act).standing, Standing::ForGood { entry: 11 });
}
