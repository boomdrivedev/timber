//! A store's signed head written into the host's trust domain's ledger
//! after each write to timber's store for a drive, so the ledger orders
//! every act against every key event and anchors the store
//! (each-store-writes-its-signed-head-into-the-ledger,
//! each-account-has-one-ledger-of-its-keys-and-its-stores-heads).
//!
//! [`write`] takes design 7's order, each cheap check before a key is
//! read: the domain read, where no domain writes nothing and warns of none,
//! and a ledger with a key entry that fails a check is a warning; the drive
//! store's tree, where an empty store or a tree whose very size and root a counted head of the ledger has
//! writes nothing, and any other is written, one that is smaller than the
//! ledger's newest head among them, since a head of another tree holds no
//! act of this one; the key the host's signer signs a note with,
//! and the machine whose standing key it is, where none is a warning that
//! names the key and `timber init --key`, which registers it
//! (only-an-owner-adds-or-revokes-a-machines-key); the host's id from the
//! key's 32 bytes, `hst-` and the first 32 hexadecimal digits of their
//! SHA-256, the form in which the cloud names a host by its key; the
//! origin; the checkpoint, a C2SP checkpoint the signer signs as a note
//! under it; and the append after the head read, read again and written
//! once more where the ledger moved. A head that cannot be written leaves
//! the act as it is and answers a warning naming why; the next write
//! writes the head that covers it.

use std::fmt;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use timber_seams::domain::{head_of, Entry, KeyEvent, KeyLine, Root, StoreHead, Tree};
use timber_seams::{utc, Digest, SeamError, Seams, Signer, SignerId, Why};
use timber_verify::export::{checkpoint_text, note_key, TreeHash};

use crate::domain::{self, Domain};

/// The kind of the one key that signs a store's head.
pub const HEAD_KEY: &str = "ssh-ed25519";

/// Why a store's head is not in the ledger: the store, `timber_<drive>`,
/// or timber's store where its drive was not read, and the words why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadWarning {
    pub store: String,
    pub why: String,
}

impl fmt::Display for HeadWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the head of {} is not in the ledger: {}",
            self.store, self.why
        )
    }
}

/// What a head's write answered: the head appended, as the entry the
/// ledger holds it at; nothing, where no domain is, the store holds no
/// event or the ledger holds its head already; or a warning naming why
/// no head was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrote {
    Head(Entry),
    Nothing,
    Warning(HeadWarning),
}

impl Wrote {
    /// The warning, where the write answered one.
    pub fn warning(&self) -> Option<&HeadWarning> {
        match self {
            Wrote::Warning(warning) => Some(warning),
            _ => None,
        }
    }
}

/// The host's id from a head's signing key, `key`, an `ssh-ed25519` line:
/// `hst-` and the first 32 lowercase hexadecimal digits of the SHA-256 of
/// its 32 bytes; the words why where it is no such key.
pub fn host_id(key: &KeyLine) -> Result<String, String> {
    let key = note_key(key.as_str())?;
    Ok(format!("hst-{}", &Digest::of(&key).hex()[..32]))
}

/// The store's id the warnings name: `timber_<drive>`.
fn store_id(tree: &Tree) -> String {
    format!("{}_{}", tree.store, tree.drive)
}

/// The head of the store the binding's drive store keeps, written after
/// one of the act's writes as the binding's heads sign it, at the
/// moment its clock gives, its warning kept among the binding's: nothing
/// where the binding signs no head. Each write of the drive store calls it
/// once, after the write commits.
pub fn after(seams: &Seams) -> Wrote {
    let Some((identity, signer)) = seams.heads.signing() else {
        return Wrote::Nothing;
    };
    let wrote = write(seams, signer, identity, seams.heads.now());
    if let Some(warning) = wrote.warning() {
        seams.heads.left_out(warning.to_string());
    }
    wrote
}

/// The head of the store the binding's drive store keeps, written into
/// the host's trust domain's ledger as signed by `signer`, the host's
/// signer, as `identity`, at `at`, in seconds since the Unix epoch.
pub fn write(seams: &Seams, signer: &dyn Signer, identity: &SignerId, at: u64) -> Wrote {
    match attempt(seams, signer, identity, at) {
        Ok(Some(entry)) => Wrote::Head(entry),
        Ok(None) => Wrote::Nothing,
        Err(warning) => Wrote::Warning(warning),
    }
}

/// One head's write: the head appended, none where nothing is to be
/// written, or the warning why none was; a ledger moved between the read
/// and the append read again and written once more.
fn attempt(
    seams: &Seams,
    signer: &dyn Signer,
    identity: &SignerId,
    at: u64,
) -> Result<Option<Entry>, HeadWarning> {
    let Some((entries, domain)) = read(seams)? else {
        return Ok(None);
    };
    match once(seams, signer, identity, at, &entries, &domain)? {
        Written::Entry(entry) => Ok(Some(entry)),
        Written::Nothing => Ok(None),
        Written::Moved(tree) => {
            let Some((entries, domain)) = read(seams)? else {
                return Ok(None);
            };
            match once(seams, signer, identity, at, &entries, &domain)? {
                Written::Entry(entry) => Ok(Some(entry)),
                Written::Nothing => Ok(None),
                Written::Moved(_) => Err(HeadWarning {
                    store: store_id(&tree),
                    why: "the ledger moved twice between its read and the head's append; the next write writes it".into(),
                }),
            }
        }
    }
}

/// What one pass of the write answered: the entry, nothing, or a ledger
/// that moved past the head it read.
enum Written {
    Entry(Entry),
    Nothing,
    Moved(Tree),
}

/// The warning that the head is not written, for `not`, why the ledger is not
/// read, naming the store; none where the store holds no event.
fn unread<T>(seams: &Seams, not: &SeamError) -> Result<Option<T>, HeadWarning> {
    let store = match seams.drive_store.tree() {
        Ok(tree) => store_id(&tree),
        Err(SeamError::Absent(_)) => return Ok(None),
        Err(_) => "timber's store".to_string(),
    };
    Err(HeadWarning {
        store,
        why: not.to_string(),
    })
}

/// The ledger's entries and the domain they give; none where the ledger
/// holds no entry; where the ledger cannot be read, or an entry of it fails
/// a check, a warning naming the store as the drive store's tree names it,
/// and none where the store holds no event, which leaves no head to write.
fn read(seams: &Seams) -> Result<Option<(Vec<Entry>, Domain)>, HeadWarning> {
    let entries = match seams.domain.entries() {
        Ok(entries) => entries,
        Err(not) => return unread(seams, &not),
    };
    match domain::read(&entries) {
        Ok(Some(domain)) => Ok(Some((entries, domain))),
        Ok(None) => Ok(None),
        Err(not) => unread(seams, &not),
    }
}

/// The head written once after the head `entries` give, in the domain
/// they give.
fn once(
    seams: &Seams,
    signer: &dyn Signer,
    identity: &SignerId,
    at: u64,
    entries: &[Entry],
    domain: &Domain,
) -> Result<Written, HeadWarning> {
    let tree = match seams.drive_store.tree() {
        Ok(tree) => tree,
        Err(SeamError::Absent(_)) => return Ok(Written::Nothing),
        Err(not) => {
            return Err(HeadWarning {
                store: "timber's store".into(),
                why: not.to_string(),
            })
        }
    };
    if domain.holds_head_of(&tree) {
        return Ok(Written::Nothing);
    }
    let warn = |why: String| HeadWarning {
        store: store_id(&tree),
        why,
    };
    let key = standing_key(domain, signer, identity).map_err(warn)?;
    let event = KeyEvent::Head(signed(signer, identity, &key, &tree, at).map_err(warn)?);
    match seams.domain.append(head_of(entries).as_ref(), &event) {
        Ok(entry) => Ok(Written::Entry(entry)),
        Err(SeamError::Refused(refusal)) if matches!(refusal.why, Why::NotLedgersHead { .. }) => {
            Ok(Written::Moved(tree))
        }
        Err(not) => Err(warn(not.to_string())),
    }
}

/// The public half of the key that `signer`, the host's, signs a head with as
/// `identity`, where it stands for a machine of `domain`; the words why it
/// signs none otherwise.
pub(crate) fn standing_key(
    domain: &Domain,
    signer: &dyn Signer,
    identity: &SignerId,
) -> Result<KeyLine, String> {
    let kind = signer.key_kind();
    let key = signer.note_key(identity).map_err(|not| {
        if kind == HEAD_KEY {
            format!("the host's signer has no key to sign it: {not}; an owner makes it and adds it with timber init --key <owner key>")
        } else {
            format!("only an {HEAD_KEY} host key signs a store's head, and the host's signer's key is {kind}")
        }
    })?;
    if domain.machine_standing(&key).is_some() {
        return Ok(key);
    }
    let fingerprint = domain::fingerprint(&key);
    let revoked = domain.held(&key).and_then(|(_, held)| held.revoked);
    Err(match revoked {
        Some(entry) => format!(
            "the host's key {fingerprint} was revoked by entry {entry}; an owner adds another with timber keys add --machine <name> --ssh-key <public half> --key <owner key>"
        ),
        None => format!(
            "the host's key {fingerprint} stands for no machine of the domain; an owner adds it with timber init --key <owner key>"
        ),
    })
}

/// The head of `tree` as the ledger's event at `at`: its checkpoint, whose
/// text is made here from the tree alone, signed by `signer` as `identity`,
/// the host whose machine's key is `key`; or the words why it is not signed.
pub(crate) fn signed(
    signer: &dyn Signer,
    identity: &SignerId,
    key: &KeyLine,
    tree: &Tree,
    at: u64,
) -> Result<StoreHead, String> {
    let host = host_id(key).map_err(|why| format!("the host's key {key} is none: {why}"))?;
    let origin = domain::origin(&tree.store, &tree.drive, &host);
    let text = checkpoint_text(&origin, tree.size, root(&tree.root)?);
    let checkpoint = signer
        .sign_note(identity, &text)
        .map_err(|not| format!("the host's signer signed no checkpoint: {not}"))?;
    Ok(StoreHead {
        store: tree.store.clone(),
        drive: tree.drive.clone(),
        host,
        size: tree.size,
        root: tree.root.clone(),
        checkpoint,
        at: utc(at),
    })
}

/// `root`, a store's, as the 32 bytes its base64 writes; the words why it is
/// none.
pub(crate) fn root(root: &Root) -> Result<TreeHash, String> {
    let bytes = STANDARD
        .decode(root.as_str())
        .map_err(|e| format!("the store's root {root} is no base64: {e}"))?;
    let bytes: [u8; 32] = bytes
        .as_slice()
        .try_into()
        .map_err(|_| format!("the store's root {root} is not 32 bytes"))?;
    Ok(TreeHash(bytes))
}
