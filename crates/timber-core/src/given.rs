//! The head of another tool's store on this computer, given to timber and
//! written into the host's own ledger, so an act in that store counts by its
//! place before any revocation
//! (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself,
//! each-store-writes-its-signed-head-into-the-ledger,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! The tool gives the store, the size and the root, and no signature: timber
//! signs the head with the computer's machine key, which no other tool holds
//! or reads, as this computer's word that its store stands there
//! (each-account-has-one-ledger-of-its-keys-and-its-stores-heads,
//! timber-signs-only-what-its-own-party-observed). [`take`] checks each part
//! before it signs: the store is not timber's own; its name and its drive's
//! are of a store's form, so the checkpoint, whose text timber makes itself,
//! says nothing else; the host's key stands for a machine of the domain; and
//! the head goes on from the ledger's newest one of that store, by the
//! store's events since, which weir's tree reads and of which timber keeps
//! none. A store's first head has no earlier one to go on from: the events and
//! subtrees that come with it give its root, and one that comes with none is
//! taken as the tool gives it. A head that the ledger holds
//! already is not written again. Each head that is not taken says why, and
//! which head of the store the ledger holds, from which the tool gives its
//! events.

use serde::{Deserialize, Serialize};
use timber_seams::domain::{head_of, Entry, KeyEvent, Ledger, Root, Tree};
use timber_seams::{SeamError, SeamResult, Signer, SignerId, Source, Why};
use timber_verify::export::{chain_of, Answer, Document, Event, TreeHash};

use crate::domain::{self, Domain};
use crate::heads::{self, HeadWarning};

/// The store that timber writes the heads of itself.
const OWN: &str = "timber";

/// The largest size of a store that the ledger's entry takes.
const LARGEST: u64 = 9_007_199_254_740_991;

/// The head of a store as its tool gives it: the store and its drive, the
/// size and the root of its tree; and, where the ledger holds a head of the store, what shows that the
/// tree goes on from it, in the form of weir's document of a store: the root
/// of each perfect subtree of the events up to that head, the largest first,
/// and each event after it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GivenHead {
    pub store: String,
    pub drive: String,
    pub size: u64,
    pub root: Root,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<TreeHash>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
}

impl GivenHead {
    fn tree(&self) -> Tree {
        Tree {
            store: self.store.clone(),
            drive: self.drive.clone(),
            size: self.size,
            root: self.root.clone(),
        }
    }

    /// The warning that the head is not in the ledger, for `why`.
    pub fn left_out(&self, why: String) -> HeadWarning {
        HeadWarning {
            store: format!("{}_{}", self.store, self.drive),
            why,
        }
    }
}

/// A given head that the ledger holds: the entry that holds it, the store,
/// its drive, its size and root, and whether this giving wrote it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Taken {
    pub entry: u64,
    pub store: String,
    pub drive: String,
    pub size: u64,
    pub root: Root,
    pub written: bool,
}

/// The newest head of a store that the ledger holds and counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LastHead {
    pub entry: u64,
    pub size: u64,
    pub root: Root,
}

/// Why a head was not taken, and the ledger's newest head of its store, where
/// the ledger was read and holds one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotTaken {
    pub not: SeamError,
    pub last: Option<LastHead>,
}

impl From<SeamError> for NotTaken {
    fn from(not: SeamError) -> Self {
        NotTaken { not, last: None }
    }
}

/// The host's signer and the identity that it signs as, bound only once a
/// head is to be checked.
pub type HostSigner<'a> = &'a dyn Fn() -> SeamResult<(SignerId, Box<dyn Signer>)>;

/// `given` written into `ledger` at `at`, in seconds since the Unix epoch,
/// once every check of it passes; none where the ledger holds no entry. The
/// words of a refusal name `source`, the ledger's. A ledger that moved
/// between its read and the append is read again, and `given` checked again,
/// once.
pub fn take(
    ledger: &dyn Ledger,
    source: &Source,
    signer: HostSigner,
    given: &GivenHead,
    at: u64,
) -> Result<Option<Taken>, NotTaken> {
    let mut moved = None;
    for _ in 0..2 {
        let entries = ledger.entries()?;
        let Some(domain) = domain::read(&entries)? else {
            return Ok(None);
        };
        match once(ledger, source, signer, given, at, &entries, &domain) {
            Err(not) if moved_on(&not.not) => moved = Some(not),
            answer => return answer.map(Some),
        }
    }
    Err(moved.expect("the ledger moved on in both passes"))
}

/// Whether `not` says that the ledger moved past the head that was read.
fn moved_on(not: &SeamError) -> bool {
    matches!(not, SeamError::Refused(refusal) if matches!(refusal.why, Why::NotLedgersHead { .. }))
}

fn once(
    ledger: &dyn Ledger,
    source: &Source,
    signer: HostSigner,
    given: &GivenHead,
    at: u64,
    entries: &[Entry],
    domain: &Domain,
) -> Result<Taken, NotTaken> {
    let last = domain.newest_head(&given.store, &given.drive);
    let last = last.map(|head| LastHead {
        entry: head.entry,
        size: head.size,
        root: head.root.clone(),
    });
    let not = |not| NotTaken {
        not,
        last: last.clone(),
    };
    let refused = |said| not(SeamError::refused(source, Why::Said, Some(said)));
    let taken = |entry, written| Taken {
        entry,
        store: given.store.clone(),
        drive: given.drive.clone(),
        size: given.size,
        root: given.root.clone(),
        written,
    };
    if given.store == OWN {
        return Err(refused(
            "timber writes the heads of its own store itself".into(),
        ));
    }
    formed(given).map_err(refused)?;
    if let Some(held) = domain.head_of_tree(&given.tree()) {
        return Ok(taken(held.entry, false));
    }
    if given.size == 0 {
        return Err(refused("a store with no event has no head".into()));
    }
    if given.size > LARGEST {
        return Err(refused(format!(
            "its size {} is past {LARGEST}, the largest that the ledger takes",
            given.size
        )));
    }
    let (identity, signer) = signer().map_err(not)?;
    let key = heads::standing_key(domain, signer.as_ref(), &identity).map_err(refused)?;
    match &last {
        Some(last) => follows(given, last).map_err(refused)?,
        None if given.events.is_empty() && given.before.is_empty() => {}
        None => gives(given, &[(given.size, &given.root)]).map_err(|why| {
            refused(format!(
                "the events that came with it do not give it: {why}"
            ))
        })?,
    }
    let head =
        heads::signed(signer.as_ref(), &identity, &key, &given.tree(), at).map_err(refused)?;
    let entry = ledger
        .append(head_of(entries).as_ref(), &KeyEvent::Head(head))
        .map_err(not)?;
    Ok(taken(entry.number, true))
}

/// That `given` names a store and a drive in the form that the ledger's entry
/// takes, neither of which can hold a line or a part of an origin, and a root
/// of 32 bytes; or the words why it does not.
fn formed(given: &GivenHead) -> Result<(), String> {
    let store = &given.store;
    let lowercase = |c: char| c.is_ascii_lowercase();
    if store.len() > 32
        || !store.starts_with(lowercase)
        || !store.chars().all(|c| lowercase(c) || c.is_ascii_digit())
    {
        return Err(format!(
            "{store:?} names no store: a store's name is a lowercase letter, then up to 31 lowercase letters and digits"
        ));
    }
    let drive = &given.drive;
    if drive.is_empty()
        || !drive
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!(
            "{drive:?} names no drive: a drive's id is letters, digits, hyphens and underscores"
        ));
    }
    heads::root(&given.root).map(|_| ())
}

/// That `given`'s tree goes on from `last`'s, by its events since; or the
/// words why it does not.
fn follows(given: &GivenHead, last: &LastHead) -> Result<(), String> {
    let at = format!("entry {}, at size {}", last.entry, last.size);
    if given.size < last.size {
        return Err(format!(
            "the ledger holds a later head of the store, {at}, and takes none before it"
        ));
    }
    let not = |why: String| {
        format!("it does not go on from the store's last head in the ledger, {at}: {why}")
    };
    if given.size == last.size {
        return Err(not("its root is another".into()));
    }
    if given.events.is_empty() {
        return Err(format!(
            "it carries no event after the store's last head in the ledger, {at}; give it again with the subtrees before that size and each event after it"
        ));
    }
    gives(given, &[(last.size, &last.root), (given.size, &given.root)]).map_err(not)
}

/// That the subtrees and the events of `given` give each root of `heads` at
/// its size; or the words why they do not.
fn gives(given: &GivenHead, heads: &[(u64, &Root)]) -> Result<(), String> {
    let chained = chain_of(&Document {
        store: given.drive.clone(),
        class: given.store.clone(),
        events: given.events.clone(),
        heads: Vec::new(),
        before: given.before.clone(),
        consistency: Vec::new(),
        included: Vec::new(),
    });
    if let Answer::Fails(why) | Answer::Unproved(why) = chained.chain.answer {
        return Err(why);
    }
    for &(size, root) in heads {
        match chained.roots.get(&size) {
            Some(found) if *found == heads::root(root)? => {}
            Some(_) => {
                return Err(format!(
                    "its events give another root at size {size} than {root}"
                ))
            }
            None => return Err(format!("its events give no root at size {size}")),
        }
    }
    Ok(())
}
