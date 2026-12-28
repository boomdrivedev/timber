//! The head of another tool's store on this computer, given to timber and
//! written into the host's own ledger, so an act in that store counts by its
//! place before any revocation
//! (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself,
//! each-store-writes-its-signed-head-into-the-ledger,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! The tool signs the head with the machine's key, and timber signs nothing
//! for it (timber-signs-only-what-its-own-party-observed). [`take`] checks
//! each part before it writes: the store is not timber's own; the checkpoint
//! is a signed note of that store at that size and root; the key that signed
//! it is the host's own and stands for a machine of the domain; and the head
//! goes on from the ledger's newest one of that store, by the store's events
//! since, which weir's tree reads and of which timber keeps none. What it writes is what each reader of the ledger counts.
//! A head that the ledger holds already is not written again. Each head that
//! is not taken says why, and which head of the store the ledger holds, from
//! which the tool gives its events.

use serde::{Deserialize, Serialize};
use timber_seams::domain::{head_of, Entry, KeyEvent, KeyLine, Ledger, Root, StoreHead, Tree};
use timber_seams::{utc, SeamError, SeamResult, Signer, SignerId, Source, Why};
use timber_verify::export::{chain_of, head_key, read_head, Answer, Document, Event, TreeHash};

use crate::domain::{self, Domain, Kind};
use crate::heads::{self, host_id, HeadWarning};

/// The store that timber writes the heads of itself.
const OWN: &str = "timber";

/// The head of a store as its tool gives it: the store and its drive, the
/// size and the root of its tree, the checkpoint as the machine's key signed
/// it; and, where the ledger holds a head of the store, what shows that the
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
    pub checkpoint: String,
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
    if let Some(held) = domain.head_of_tree(&given.tree()) {
        return Ok(taken(held.entry, false));
    }
    if given.size == 0 {
        return Err(refused("a store with no event has no head".into()));
    }
    let (identity, signer) = signer().map_err(not)?;
    let key = heads::standing_key(domain, signer.as_ref(), &identity).map_err(refused)?;
    let head = signed(domain, given, &key, at).map_err(refused)?;
    if let Some(last) = &last {
        follows(given, last).map_err(refused)?;
    }
    let entry = ledger
        .append(head_of(entries).as_ref(), &KeyEvent::Head(head))
        .map_err(not)?;
    Ok(taken(entry.number, true))
}

/// `given` as the ledger's event, written by the host whose machine's key is
/// `key`, where that key signed it; or the words why it counts for nothing.
fn signed(domain: &Domain, given: &GivenHead, key: &KeyLine, at: u64) -> Result<StoreHead, String> {
    let head = StoreHead {
        store: given.store.clone(),
        drive: given.drive.clone(),
        host: host_id(key)?,
        size: given.size,
        root: given.root.clone(),
        checkpoint: given.checkpoint.clone(),
        at: utc(at),
    };
    match domain::head_counts(domain, &head) {
        Ok(_) => Ok(head),
        Err(why) => Err(match owner_that_signed(domain, &head) {
            Some(owner) => format!(
                "its checkpoint is signed by the owner's key {owner}, and only a machine's key signs a store's head"
            ),
            None => why,
        }),
    }
}

/// The fingerprint of the owner's key that signed `head`'s checkpoint, if one
/// did.
fn owner_that_signed(domain: &Domain, head: &StoreHead) -> Option<String> {
    let origin = domain::origin(&head.store, &head.drive, &head.host);
    domain
        .principals
        .iter()
        .filter(|principal| principal.kind == Kind::Owner)
        .flat_map(|principal| &principal.keys)
        .find(|held| {
            head_key(held.key.as_str())
                .is_ok_and(|key| read_head(&head.checkpoint, &origin, &[key]).signed.is_ok())
        })
        .map(|held| held.fingerprint.clone())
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
        return Err(not(why));
    }
    for (size, root) in [(last.size, &last.root), (given.size, &given.root)] {
        match chained.roots.get(&size) {
            Some(found) if *found == heads::root(root)? => {}
            Some(_) => {
                return Err(not(format!(
                    "its events give another root at size {size} than {root}"
                )))
            }
            None => return Err(not(format!("its events give no root at size {size}"))),
        }
    }
    Ok(())
}
