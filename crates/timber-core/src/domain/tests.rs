//! What the ledger decides once the check of a signature has answered. The
//! check is a fake, whose answer each signature's text gives, so a touch that
//! no person made is signed by no key
//! (logic-is-tested-as-units-and-few-tests-run-the-binary,
//! no-gate-task-signs-with-a-persons-key).

use timber_fakes::{SoftKey, SoftType};

use super::*;

const AT: &str = "2026-12-13T09:00:00Z";

/// What the fake check answers for a signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Says {
    Touched,
    Untouched,
    DoesNotHold,
}

/// A signature by `key` for which [`fake`] answers `says`.
fn by(key: &SoftKey, says: Says) -> Sshsig {
    Sshsig::new(format!("{says:?} {}", key.line()))
}

/// The fake check: a signature's own answer, by the key that it names alone.
fn fake(key: &KeyLine, _: &[u8], signature: &Sshsig) -> Result<Touch, String> {
    match signature.as_str().split_once(' ') {
        Some((says, by)) if by == key.as_str() => match says {
            "Touched" => Ok(Touch::Yes),
            "Untouched" => Ok(Touch::No),
            _ => Err("the check says no".into()),
        },
        _ => Err("another key made it".into()),
    }
}

/// The owner's two security keys, and a machine's plain one.
fn owner() -> SoftKey {
    SoftKey::new(SoftType::EcdsaSk, 1)
}

fn second() -> SoftKey {
    SoftKey::new(SoftType::Ed25519Sk, 2)
}

fn machine() -> SoftKey {
    SoftKey::new(SoftType::Plain, 3)
}

/// The five signatures of [`ledger`], in order: the first entry's, the second
/// key's registration's, that key's own, the machine's registration's and
/// the second key's revocation's.
const SIGNATURES: usize = 5;

/// The entry that holds each signature of [`ledger`].
const ENTRY_OF: [u64; SIGNATURES] = [1, 2, 2, 3, 4];

/// A ledger whose owner makes the domain, registers a second key and a
/// machine's key, and revokes the second key by itself, the check of each
/// signature answering as `says` gives.
fn ledger(says: [Says; SIGNATURES]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut push = |event: KeyEvent| {
        let number = entries.len() as u64 + 1;
        entries.push(Entry {
            number,
            leaf: Digest::of(format!("entry {number}").as_bytes()),
            event,
        });
        entries[entries.len() - 1].head()
    };
    let one = push(KeyEvent::First {
        key: owner().line(),
        signature: by(&owner(), says[0]),
        at: AT.into(),
    });
    let domain = one.leaf.clone();
    let two = push(KeyEvent::Later {
        principal: Principal::Owner(domain.clone()),
        key: second().line(),
        previous: one.leaf.clone(),
        head: one,
        signature: by(&owner(), says[1]),
        possession: by(&second(), says[2]),
        at: AT.into(),
    });
    let three = push(KeyEvent::MachineRegistered {
        machine: "delta".into(),
        key: machine().line(),
        kms: None,
        previous: None,
        head: two.clone(),
        by: domain.clone(),
        signature: by(&second(), says[3]),
        at: AT.into(),
    });
    push(KeyEvent::Revoked {
        principal: Principal::Owner(domain),
        key: second().line(),
        previous: two.leaf,
        head: three,
        signature: by(&second(), says[4]),
        at: AT.into(),
    });
    entries
}

/// Each entry counts by a signature that holds, whether or not a touch made
/// it, and its change names the key that signed.
#[test]
fn an_entry_counts_by_each_signature_that_holds() {
    for says in [Says::Touched, Says::Untouched] {
        let domain = read_with(&ledger([says; SIGNATURES]), &fake)
            .unwrap()
            .expect("the ledger holds a domain");
        let standing: Vec<&KeyLine> = domain.keys.iter().map(|held| &held.key).collect();
        assert_eq!(standing, [&owner().line()], "{says:?}");
        let revoked = domain.principals[0].key(&second().line()).unwrap();
        assert_eq!((revoked.registered, revoked.revoked), (2, Some(4)));
        let signers: Vec<&str> = revoked
            .changes
            .iter()
            .map(|change| change.signed_by.as_str())
            .collect();
        assert_eq!(
            signers,
            [fingerprint(&owner().line()), fingerprint(&second().line())]
        );
        assert!(domain.machine_standing(&machine().line()).is_some());
    }
}

/// One signature that does not hold, wherever it stands, makes the whole
/// ledger unreadable, naming its entry and the check's words: a revocation
/// passed over would leave a key that signs.
#[test]
fn one_signature_that_does_not_hold_refuses_the_ledger_naming_its_entry() {
    for (at, entry) in ENTRY_OF.into_iter().enumerate() {
        let mut says = [Says::Touched; SIGNATURES];
        says[at] = Says::DoesNotHold;
        match read_with(&ledger(says), &fake) {
            Err(SeamError::Unreadable(not)) => {
                let said = not.said.unwrap_or_default();
                assert!(said.contains(&format!("entry {entry}:")), "{said}");
                assert!(said.contains("the check says no"), "{said}");
            }
            other => panic!("signature {at} answered {other:?}"),
        }
    }
}

/// The ledger that the program reads is held to the real check, which takes
/// none of the fake's signatures.
#[test]
fn the_public_read_takes_no_signature_of_the_fakes() {
    let entries = ledger([Says::Touched; SIGNATURES]);
    assert!(matches!(read(&entries), Err(SeamError::Unreadable(_))));
    assert!(check(None, &entries[0].event).is_err());
}
