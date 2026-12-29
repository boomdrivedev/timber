//! The host's local trust domain, read from its ledger
//! (`trust-domain`, `ledger`,
//! a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign).
//!
//! The domain's digest is the leaf of its ledger's first entry, and its
//! owner's id is that digest, since the first entry is the owner's first
//! key event (`principal`, a-policy-pins-its-trust-domain-by-its-first-entry).
//! [`read`] replays the ledger from its first entry, and counts an entry
//! only where each signature that its rule asks verifies through
//! weir-sign's check in the namespace [`NAMESPACE`], over the message
//! rebuilt from the entry's own fields, by a key that stands at its place,
//! a security key's with the user-presence flag, and where it names its
//! principal's last key event and a head the ledger held. A person's key
//! is a security key or a plain SSH key, `ssh-ed25519`, whose signature
//! marks no touch, and each counts as its person's
//! (a-key-event-counts-only-with-its-domains-proof,
//! timbers-key-store-decides-which-key-signs,
//! each-principals-key-events-form-their-own-chain,
//! a-person-signs-each-act-with-the-key-itself,
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//! A key entry that fails a check, or an event that no owner's signature
//! proves, leaves the state of the keys unknown, so the whole ledger is
//! unreadable, naming that entry, as weir's reader refuses it
//! (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold). A
//! store's head that is not proved counts for nothing and refuses nothing.
//! [`check`] holds a signed entry to the same rules
//! before an append, and [`init`] answers `timber init`: it makes the
//! domain's first entry and registers the owner's second key, or answers
//! the domain the host has.
//!
//! Each message is the one that the published schema's event describes,
//! over the event's fields and the head read
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign),
//! its lines each ending in a newline: the first
//! entry's, [`domain_made`]; a later key's, signed by a standing owner key,
//! [`owner_registered`]; the new key's own, [`holds`]; an owner's key
//! revoked, [`owner_revoked`]; and a machine's key registered and
//! revoked, each signed by a standing owner key, [`machine_registered`]
//! and [`machine_revoked`].
//!
//! The domain answers each principal with every key it holds or held: its
//! owner, its one person, whose id is the domain's digest, and each
//! machine, by its name, whose id is the leaf of its first key event
//! (`principal`, a-local-trust-domain-holds-one-person-its-owner,
//! only-an-owner-adds-or-revokes-a-machines-key). A key the ledger has
//! held, for any principal, is never registered again, and no rule
//! refuses a revocation for the owner keys it leaves
//! (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
//!
//! Beside the key events the ledger holds each store's head. [`read`]
//! counts a head where its checkpoint reads, by the check of a drive's
//! export, as a signed note of its store's [`origin`] whose size and root
//! are the entry's, signed under an `ssh-ed25519` key that stands for a
//! machine of the domain at the entry's place; each other head it keeps
//! with why, apart from the key entries, and a head changes no principal's
//! key events (each-store-writes-its-signed-head-into-the-ledger,
//! only-an-owner-adds-or-revokes-a-machines-key). [`Domain::standing`]
//! orders an act, by the first counted head that holds it, against each
//! registration and revocation of its key (each-account-has-one-ledger-of-its-keys-and-its-stores-heads,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).

use std::sync::LazyLock;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use regex::Regex;
use serde::Serialize;
use timber_seams::domain::{
    Entry, Head, KeyEvent, KeyLine, Ledger, Principal, Root, Sshsig, StoreHead, Tree,
};
use timber_seams::keys::{first_own, HeldHead, Holder, OwnTree, Place, PrincipalKind, Standing};
use timber_seams::{printable, Digest, Seam, SeamError, SeamResult, Source, BOUND};
use timber_verify::export::{head_key, read_head};
use weir_sign::{PublicKey, Touch};

use crate::heads::host_id;

/// The namespace every signature of a key event is made in.
pub const NAMESPACE: &str = "timber-key";

/// The first line of every message of a key event.
const FORM: &str = "timber-key/1";

/// How many keys sign as an owner, at most
/// (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub const OWNER_KEYS: usize = 2;

fn lines(lines: &[&str]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|line| [line.as_bytes(), b"\n"])
        .flatten()
        .copied()
        .collect()
}

/// The message the domain's first entry's key signs: `timber-key/1`,
/// `domain-made`, the key and `at` as the entry writes it. It names no
/// domain, since the domain's digest is the entry's leaf.
pub fn domain_made(key: &KeyLine, at: &str) -> Vec<u8> {
    lines(&[FORM, "domain-made", key.as_str(), at])
}

/// The message a standing owner key signs to register `key` for the owner
/// of `domain`: `timber-key/1`, `owner-registered`, the domain's digest,
/// the key, the owner's previous key event, and the head its signer read,
/// its number and its leaf.
pub fn owner_registered(domain: &Digest, key: &KeyLine, previous: &Digest, head: &Head) -> Vec<u8> {
    let size = head.number.to_string();
    lines(&[
        FORM,
        "owner-registered",
        domain.as_str(),
        key.as_str(),
        previous.as_str(),
        &size,
        head.leaf.as_str(),
    ])
}

/// The message the new key signs, that the owner of `domain` holds it:
/// `timber-key/1`, `holds`, the domain's digest, which is the owner's id,
/// and the key.
pub fn holds(domain: &Digest, key: &KeyLine) -> Vec<u8> {
    lines(&[FORM, "holds", domain.as_str(), key.as_str()])
}

/// The message a standing owner key signs to revoke the owner's key `key`
/// in `domain`: `timber-key/1`, `owner-revoked`, the domain's digest, the
/// key, the owner's previous key event, and the head its signer read.
pub fn owner_revoked(domain: &Digest, key: &KeyLine, previous: &Digest, head: &Head) -> Vec<u8> {
    let size = head.number.to_string();
    lines(&[
        FORM,
        "owner-revoked",
        domain.as_str(),
        key.as_str(),
        previous.as_str(),
        &size,
        head.leaf.as_str(),
    ])
}

/// The message the owner whose id is `by` signs to register `key` for the
/// machine `machine` of `domain`: `timber-key/1`, `machine-registered`,
/// the domain's digest, the machine, the key, its ARN in KMS or an empty
/// line, the machine's previous key event or an empty line for its first,
/// the head its signer read, and `by`.
pub fn machine_registered(
    domain: &Digest,
    machine: &str,
    key: &KeyLine,
    kms: Option<&str>,
    previous: Option<&Digest>,
    head: &Head,
    by: &Digest,
) -> Vec<u8> {
    let size = head.number.to_string();
    lines(&[
        FORM,
        "machine-registered",
        domain.as_str(),
        machine,
        key.as_str(),
        kms.unwrap_or_default(),
        previous.map_or("", Digest::as_str),
        &size,
        head.leaf.as_str(),
        by.as_str(),
    ])
}

/// The message the owner whose id is `by` signs to revoke the machine
/// `machine`'s key `key` in `domain`: `timber-key/1`, `machine-revoked`,
/// the domain's digest, the machine, the key, the machine's previous key
/// event, the head its signer read, and `by`.
pub fn machine_revoked(
    domain: &Digest,
    machine: &str,
    key: &KeyLine,
    previous: &Digest,
    head: &Head,
    by: &Digest,
) -> Vec<u8> {
    let size = head.number.to_string();
    lines(&[
        FORM,
        "machine-revoked",
        domain.as_str(),
        machine,
        key.as_str(),
        previous.as_str(),
        &size,
        head.leaf.as_str(),
        by.as_str(),
    ])
}

/// A key that stands for the owner: its line, its fingerprint and the
/// number of the entry that registered it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OwnerKey {
    pub key: KeyLine,
    pub fingerprint: String,
    pub entry: u64,
}

/// A store's head that counts for nothing, by its entry's number, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Uncounted {
    pub entry: u64,
    pub why: String,
}

/// The kind of a principal: the domain's owner, a person, or a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Owner,
    Machine,
}

/// Which change of a key an entry made: its registration or its
/// revocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyChangeKind {
    Registered,
    Revoked,
}

/// A change of a key that counted: which, the number of its entry, the
/// time its entry writes, as written, and the fingerprint of the standing
/// key whose signature made the entry count, the first entry's own key
/// for the first (every-member-sees-every-public-key-and-each-change,
/// who-signed-is-read-from-the-key,
/// a-key-changes-signer-is-the-standing-key-its-signature-counted-by).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KeyChange {
    pub change: KeyChangeKind,
    pub entry: u64,
    pub at: String,
    pub signed_by: String,
}

/// A key a principal holds or held: its line, its fingerprint, its ARN in
/// KMS where it is a KMS key, the number of the entry that registered it,
/// the number of the entry that revoked it, where one did, and each
/// change of it in the order of their entries, its registration and any
/// revocation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeldKey {
    pub key: KeyLine,
    pub fingerprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kms: Option<String>,
    pub registered: u64,
    pub revoked: Option<u64>,
    pub changes: Vec<KeyChange>,
}

impl HeldKey {
    /// Whether the key stands: no entry revoked it.
    pub fn stands(&self) -> bool {
        self.revoked.is_none()
    }
}

/// A principal of the domain and every key it holds or held, in the order
/// of their registrations: its kind, a machine's name, its id, the leaf
/// of its first key event, and the leaf of its last key event, which its
/// next key event names (`principal`,
/// each-principals-key-events-form-their-own-chain).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PrincipalKeys {
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub id: Digest,
    pub last_key_event: Digest,
    pub keys: Vec<HeldKey>,
}

impl PrincipalKeys {
    /// The principal, as a key event names it: the owner by their id, a
    /// machine by its name.
    pub fn principal(&self) -> Principal {
        match (&self.kind, &self.name) {
            (Kind::Machine, Some(name)) => Principal::Machine(name.clone()),
            _ => Principal::Owner(self.id.clone()),
        }
    }

    /// The key whose line is `key`, standing or revoked, if the principal
    /// holds or held it.
    pub fn key(&self, key: &KeyLine) -> Option<&HeldKey> {
        self.keys.iter().find(|held| held.key == *key)
    }

    fn key_mut(&mut self, key: &KeyLine) -> Option<&mut HeldKey> {
        self.keys.iter_mut().find(|held| held.key == *key)
    }
}

/// A store's head that counts: its store, its drive, its tree's size and
/// root, the number of the entry that holds it, when it was written, the
/// host it names, and the machine whose standing key signed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CountedHead {
    pub store: String,
    pub drive: String,
    pub size: u64,
    pub root: Root,
    pub entry: u64,
    pub at: String,
    pub host: String,
    pub machine: String,
}

impl CountedHead {
    /// Whether the head's size reaches the act at `place`: it is of the
    /// act's store and drive, of its host for the drive `local` where the
    /// place names the host by its id, and its size is at least the act's
    /// number. It holds the act only where it is of the store's own tree
    /// too, which the store answers.
    fn reaches(&self, place: &Place) -> bool {
        let of_its_host = self.drive != LOCAL || place.host == LOCAL || self.host == place.host;
        self.store == place.store
            && self.drive == place.drive
            && of_its_host
            && self.size >= place.number
    }

    /// The head as one that may hold an act.
    fn held(&self) -> HeldHead {
        HeldHead {
            entry: self.entry,
            size: self.size,
            root: self.root.clone(),
            unlisted: None,
        }
    }
}

/// The domain as its ledger's entries give it: its digest, the owner's
/// id, each standing owner key with its entry, the owner's last key
/// event, the ledger's head, and each principal with every key it holds or
/// held, the owner first and each machine after it in the order of its
/// first key event
/// (timber-manages-every-key-of-every-principal,
/// every-member-sees-every-public-key-and-each-change); and apart from
/// them, each store and drive's newest counted head, in the order of its
/// first, every head that counts, in the ledger's order, by the first of
/// which an act stands, and each head that counts for nothing with why;
/// no answer of `timber keys` writes a head.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Domain {
    pub digest: Digest,
    pub owner: Digest,
    pub keys: Vec<OwnerKey>,
    pub last_key_event: Digest,
    pub head: Head,
    pub principals: Vec<PrincipalKeys>,
    #[serde(skip)]
    pub heads: Vec<CountedHead>,
    #[serde(skip)]
    pub counted_heads: Vec<CountedHead>,
    #[serde(skip)]
    pub uncounted_heads: Vec<Uncounted>,
}

impl Domain {
    /// Who holds `key`: its principal, that one's kind and the entries that registered and
    /// revoked it, or never held.
    pub fn holder(&self, key: &KeyLine) -> Holder {
        match self.held(key) {
            Some((principal, held)) => Holder::Held {
                principal: principal.id.clone(),
                kind: match principal.kind {
                    Kind::Owner => PrincipalKind::Owner,
                    Kind::Machine => PrincipalKind::Machine,
                },
                registered: held.registered,
                revoked: held.revoked,
            },
            None => Holder::Never,
        }
    }

    /// How an act at `place` that `key` signed as the principal whose id is
    /// `principal` stands: ordered by the first head that holds the act,
    /// one whose size reaches it and that `own` answers to be of the
    /// store's own tree,
    /// for good at that head where the key was registered for the principal
    /// before it and not revoked before it, and revoked where it was; where
    /// no head holds the act, or it has no place, it waits while the key
    /// stands, and is revoked once it does not; and never held where no
    /// registration of the key for the principal comes before
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    /// The ledger's order alone decides it.
    pub fn standing(
        &self,
        key: &KeyLine,
        principal: &Digest,
        place: Option<&Place>,
        own: &OwnTree,
    ) -> SeamResult<Standing> {
        let reaching: Vec<HeldHead> = place.map_or_else(Vec::new, |place| {
            let counted = self.counted_heads.iter();
            counted
                .filter(|head| head.reaches(place))
                .map(CountedHead::held)
                .collect()
        });
        let holding = first_own(&reaching, own)?;
        let before = |entry: u64| holding.as_ref().is_none_or(|head| entry < head.entry);
        let held = self
            .held(key)
            .filter(|(holder, held)| holder.id == *principal && before(held.registered));
        Ok(match held {
            None => Standing::NeverHeld,
            Some((_, held)) => match (held.revoked.filter(|at| before(*at)), &holding) {
                (Some(entry), _) => Standing::Revoked { entry },
                (None, Some(head)) => Standing::ForGood { entry: head.entry },
                (None, None) => Standing::Waits,
            },
        })
    }

    /// The standing owner key whose line is `key`, if one is.
    pub fn owner_key(&self, key: &KeyLine) -> Option<&OwnerKey> {
        self.keys.iter().find(|owner| owner.key == *key)
    }

    /// The principal that holds or held `key`, and its key, if one does.
    pub fn held(&self, key: &KeyLine) -> Option<(&PrincipalKeys, &HeldKey)> {
        self.principals
            .iter()
            .find_map(|principal| principal.key(key).map(|held| (principal, held)))
    }

    /// The principal that holds or held the key whose fingerprint is
    /// `fingerprint`, and its key, if one does.
    pub fn held_by_fingerprint(&self, fingerprint: &str) -> Option<(&PrincipalKeys, &HeldKey)> {
        self.principals.iter().find_map(|principal| {
            principal
                .keys
                .iter()
                .find(|held| held.fingerprint == fingerprint)
                .map(|held| (principal, held))
        })
    }

    /// Whether a counted head of the tree's store and drive has the tree's
    /// own size and root.
    pub fn holds_head_of(&self, tree: &Tree) -> bool {
        self.head_of_tree(tree).is_some()
    }

    /// The first counted head of the tree's store and drive that has the
    /// tree's own size and root, if one has.
    pub fn head_of_tree(&self, tree: &Tree) -> Option<&CountedHead> {
        self.counted_heads.iter().find(|head| {
            head.store == tree.store
                && head.drive == tree.drive
                && head.size == tree.size
                && head.root == tree.root
        })
    }

    /// The newest counted head of `store` in `drive`, if one counts.
    pub fn newest_head(&self, store: &str, drive: &str) -> Option<&CountedHead> {
        self.heads
            .iter()
            .find(|head| head.store == store && head.drive == drive)
    }

    /// The machine whose standing key is `key`, if one is.
    pub fn machine_standing(&self, key: &KeyLine) -> Option<&PrincipalKeys> {
        self.principals.iter().find(|principal| {
            principal.kind == Kind::Machine && principal.key(key).is_some_and(|held| held.stands())
        })
    }

    /// The machine named `name`, if the ledger holds a key event of it.
    pub fn machine(&self, name: &str) -> Option<&PrincipalKeys> {
        self.principals
            .iter()
            .find(|p| p.kind == Kind::Machine && p.name.as_deref() == Some(name))
    }

    fn machine_mut(&mut self, name: &str) -> Option<&mut PrincipalKeys> {
        self.principals
            .iter_mut()
            .find(|p| p.kind == Kind::Machine && p.name.as_deref() == Some(name))
    }

    /// The owner's principal, the first.
    fn owner_mut(&mut self) -> &mut PrincipalKeys {
        &mut self.principals[0]
    }
}

/// The source the core's answers of the domain name.
fn source() -> Source {
    Source::new(Seam::Domain, BOUND)
}

/// `line` as a public key.
fn public_key(line: &KeyLine) -> Result<PublicKey, String> {
    PublicKey::from_openssh(line.as_str())
        .map_err(|error| format!("its key {} is not an OpenSSH public key: {error}", line))
}

/// A check of a signature over a message by a key: whether a touch made it,
/// or the words why it does not hold. The ledger's decision takes it, so
/// this module's tests decide with a signature that no key made; every
/// caller outside the module decides with [`verifies`].
type Check<'a> = &'a dyn Fn(&KeyLine, &[u8], &Sshsig) -> Result<Touch, String>;

/// That `signature` verifies over `message` by `key`, in [`NAMESPACE`], a
/// security key's with the user-presence flag; or the check's words why
/// not. A plain key's marks no touch, and counts as its holder's
/// (timbers-key-store-decides-which-key-signs).
fn verifies(key: &KeyLine, message: &[u8], signature: &Sshsig) -> Result<Touch, String> {
    let public = public_key(key)?;
    weir_sign::verify(NAMESPACE, &public, message, signature.as_str())
        .map_err(|refused| refused.to_string())
}

/// What a person's key is, as a refusal of a key of another type names it:
/// one of weir-sign's three types.
fn a_persons_key() -> String {
    let [ed25519, ecdsa, plain] = weir_sign::TYPES;
    format!("a security key, {ed25519} or {ecdsa}, or a plain SSH key, {plain}")
}

/// The fingerprint of `key`, as a person reads a key's name.
pub fn fingerprint(key: &KeyLine) -> String {
    public_key(key).map_or_else(|why| why, |public| weir_sign::fingerprint(&public))
}

/// The type of `key`, the first word of its line.
pub fn key_type(key: &KeyLine) -> &str {
    key.as_str().split(' ').next().unwrap_or_default()
}

/// The two types of a machine's key: an SSH key, and a key in a cloud key
/// service, AWS KMS's P-256 key, which sign with no person present
/// (only-an-owner-adds-or-revokes-a-machines-key).
pub const MACHINE_TYPES: [&str; 2] = ["ssh-ed25519", "ecdsa-sha2-nistp256"];

/// Why `key` is no machine's key, where it is not: a key of neither of
/// [`MACHINE_TYPES`], or one that is no OpenSSH public key.
pub fn machine_key_refused(key: &KeyLine) -> Option<String> {
    if let Err(why) = public_key(key) {
        return Some(why);
    }
    let found = key_type(key);
    (!MACHINE_TYPES.contains(&found)).then(|| {
        format!(
            "its key is of type {found}, and a machine has no person to touch a key: a machine's key is an SSH key, {}, or a key in a cloud key service, {}",
            MACHINE_TYPES[0], MACHINE_TYPES[1]
        )
    })
}

/// A machine's name, as the published schema gives it: a lowercase
/// letter, then up to 62 lowercase letters, digits and hyphens.
static MACHINE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^[a-z][a-z0-9-]{0,62}$").expect("the pattern is a regex"));

/// A key in AWS KMS by its ARN, as the published schema gives it:
/// `arn:aws:kms:`, a region, twelve digits, and `key/` and a lowercase
/// UUID or `mrk-` and 32 lowercase hexadecimal digits.
static KMS_ARN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        "^arn:aws:kms:[a-z]{2}(-[a-z]+)+-[0-9]+:[0-9]{12}:key/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|mrk-[0-9a-f]{32})$",
    )
    .expect("the pattern is a regex")
});

/// Whether `name` is a machine's name.
pub fn machine_name(name: &str) -> bool {
    MACHINE_NAME.is_match(name)
}

/// Whether `arn` names a key in AWS KMS by the published schema's form.
pub fn kms_arn(arn: &str) -> bool {
    KMS_ARN.is_match(arn)
}

/// Why the first entry, `event`, fails its check, where it does not count:
/// it is no domain's first entry, or its signature is not its own key's
/// over its own fields.
fn first_counts(event: &KeyEvent, verifies: Check) -> Result<(), String> {
    match event {
        KeyEvent::First { key, signature, at } => verifies(key, &domain_made(key, at), signature)
            .map(drop)
            .map_err(|why| format!("its signature does not count: {why}")),
        KeyEvent::Later { .. }
        | KeyEvent::Revoked { .. }
        | KeyEvent::MachineRegistered { .. }
        | KeyEvent::MachineRevoked { .. } => {
            Err("it is a later key event, and a domain begins with its first entry".into())
        }
        KeyEvent::Head(head) => Err(format!(
            "it is the head of {}_{}, and a domain begins with its first entry",
            head.store, head.drive
        )),
        KeyEvent::Unmapped { name } => Err(format!(
            "it is the event {name}, and a domain begins with its first entry"
        )),
    }
}

/// The origin of the head of `store` in `drive`, written by the host
/// `host`: `boomdrive.dev/<store>/<drive>`, and
/// `boomdrive.dev/<store>/local/<host>` for the drive `local`, which every
/// host has; the key name its checkpoint is signed under.
pub fn origin(store: &str, drive: &str, host: &str) -> String {
    if drive == LOCAL {
        format!("boomdrive.dev/{store}/{LOCAL}/{host}")
    } else {
        format!("boomdrive.dev/{store}/{drive}")
    }
}

/// The drive every host has, whose store never syncs.
pub const LOCAL: &str = "local";

/// That `checkpoint` is a note of `origin` at `size` with `root`, whoever
/// signed it; or the words why it is none, of another store, or of another
/// size or root.
pub fn states(checkpoint: &str, origin: &str, size: u64, root: &Root) -> Result<(), String> {
    let read = read_head(checkpoint, origin, &[]);
    let (Some(of_size), Some(of_root)) = (read.size, read.root) else {
        return Err(format!(
            "its checkpoint is no signed note of {origin}: {}",
            read.signed.err().unwrap_or_default()
        ));
    };
    let named = checkpoint.lines().next().unwrap_or_default();
    if named != origin {
        return Err(format!(
            "its checkpoint's origin is {named}, and its store's is {origin}"
        ));
    }
    if of_size != size {
        return Err(format!(
            "its checkpoint's size is {of_size}, and the entry's is {size}"
        ));
    }
    let of_root = STANDARD.encode(of_root.0);
    if of_root != root.as_str() {
        return Err(format!(
            "its checkpoint's root is {of_root}, and the entry's is {root}"
        ));
    }
    Ok(())
}

/// The machine of `domain` whose standing `ssh-ed25519` key signed
/// `head`'s checkpoint as a signed note of its store's origin, its size
/// and root the entry's, and whose host's id is the one the head names;
/// the words why the head counts for nothing
/// otherwise: a checkpoint that is no signed note of the origin, one of
/// another size or root, naming it, one signed by a machine's key revoked
/// before it, naming the revocation's entry, one whose key is another
/// host's than it names, or one no machine's standing key signed.
fn head_counts(domain: &Domain, head: &StoreHead) -> Result<String, String> {
    let origin = origin(&head.store, &head.drive, &head.host);
    states(&head.checkpoint, &origin, head.size, &head.root)?;
    let signed_by = |held: &HeldKey| {
        head_key(held.key.as_str())
            .is_ok_and(|key| read_head(&head.checkpoint, &origin, &[key]).signed.is_ok())
    };
    let machines = domain
        .principals
        .iter()
        .filter(|principal| principal.kind == Kind::Machine);
    let mut revoked = None;
    for principal in machines {
        for held in principal.keys.iter().filter(|held| signed_by(held)) {
            let name = principal.name.clone().unwrap_or_default();
            match held.revoked {
                None => {
                    let host = host_id(&held.key)?;
                    if host != head.host {
                        return Err(format!(
                            "its checkpoint is signed by the key {} of the host {host}, and the entry names the host {}",
                            held.fingerprint, head.host
                        ));
                    }
                    return Ok(name);
                }
                Some(at) => revoked = Some((name, held.fingerprint.clone(), at)),
            }
        }
    }
    Err(match revoked {
        Some((name, fingerprint, at)) => format!(
            "its checkpoint is signed by the machine {name}'s key {fingerprint}, which entry {at} revoked"
        ),
        None => "its checkpoint is signed by no machine's standing key".into(),
    })
}

/// `domain` once the head at `entry`, signed by the machine `machine`,
/// counts: the newest of its store and drive.
fn count_head(domain: &mut Domain, entry: &Entry, head: &StoreHead, machine: String) {
    let counted = CountedHead {
        store: head.store.clone(),
        drive: head.drive.clone(),
        size: head.size,
        root: head.root.clone(),
        entry: entry.number,
        at: head.at.clone(),
        host: head.host.clone(),
        machine,
    };
    domain.counted_heads.push(counted.clone());
    match domain
        .heads
        .iter_mut()
        .find(|held| held.store == head.store && held.drive == head.drive)
    {
        Some(held) => *held = counted,
        None => domain.heads.push(counted),
    }
}

/// What a later entry that counts changes in the domain.
enum Change {
    /// The owner's next key, standing.
    OwnerKey(KeyLine),
    /// The owner's key revoked.
    OwnerRevoked(KeyLine),
    /// A machine's key, standing: its machine's first where the domain
    /// holds no key event of the machine.
    MachineKey {
        machine: String,
        key: KeyLine,
        kms: Option<String>,
    },
    /// A machine's key revoked.
    MachineRevoked { machine: String, key: KeyLine },
}

/// The fingerprint of the standing owner key of `domain` whose
/// `signature` verifies over `message`; refused where it is by none,
/// naming each key's words.
fn by_an_owner(
    domain: &Domain,
    message: &[u8],
    signature: &Sshsig,
    verifies: Check,
) -> Result<String, String> {
    let mut whys = Vec::new();
    let signer = domain.keys.iter().find(|standing| {
        verifies(&standing.key, message, signature)
            .map_err(|why| whys.push(format!("by {}: {why}", standing.fingerprint)))
            .is_ok()
    });
    if let Some(signer) = signer {
        return Ok(signer.fingerprint.clone());
    }
    if whys.is_empty() {
        return Err("its signature is by no standing owner key: no key signs as an owner".into());
    }
    Err(format!(
        "its signature is by no standing owner key: {}",
        whys.join("; ")
    ))
}

/// Refused where `key` is held or was held by any principal of `domain`.
fn never_held(domain: &Domain, key: &KeyLine) -> Result<(), String> {
    match domain.held(key) {
        Some(_) => Err(format!(
            "its key {} is one the ledger holds or held already",
            fingerprint(key)
        )),
        None => Ok(()),
    }
}

/// Refused where `head` is no head `head_held` takes.
fn head_read(head: &Head, head_held: &dyn Fn(&Head) -> bool) -> Result<(), String> {
    if head_held(head) {
        Ok(())
    } else {
        Err(format!(
            "it was signed after {head}, which the ledger does not hold there"
        ))
    }
}

/// Refused where `principal` is not the owner of `domain`, or `previous`
/// is not the owner's last key event.
fn owners_next(domain: &Domain, principal: &Principal, previous: &Digest) -> Result<(), String> {
    if *principal != Principal::Owner(domain.owner.clone()) {
        return Err(format!(
            "it names {principal}, and the domain's owner is {}",
            domain.owner
        ));
    }
    if *previous != domain.last_key_event {
        return Err(format!(
            "it names {previous} as the owner's previous key event, and the owner's last is {}",
            domain.last_key_event
        ));
    }
    Ok(())
}

/// Refused where `by` is not the owner of `domain`: only an owner signs a
/// machine's key event (only-an-owner-adds-or-revokes-a-machines-key).
fn owner_signs(domain: &Domain, by: &Digest) -> Result<(), String> {
    if *by == domain.owner {
        Ok(())
    } else {
        Err(format!(
            "it is signed for {by}, and only the domain's owner, {}, signs a machine's key event",
            domain.owner
        ))
    }
}

/// What `event` changes in `domain`, where it counts, with the
/// fingerprint of the standing owner key whose signature counted; the
/// words why it fails a check otherwise. Each rule of the event's
/// kind is held first, then each signature it asks:
///
/// - the owner's later key names the owner and the owner's last key
///   event, a head `head_held` takes, a key no principal holds or held;
///   signed by a standing owner key and by the new key;
/// - the owner's key revoked names the owner and the owner's last key
///   event, a head `head_held` takes, and a standing owner key; signed by
///   a standing owner key, the revoked key among them;
/// - a machine's key registered is signed for the owner, names a
///   machine's name, a machine's key of an SSH key's type, or a P-256 key
///   with its key ARN in KMS, the machine's last key event or none for a
///   machine the domain holds no key event of, a head `head_held` takes,
///   and a key no principal holds or held; signed by a standing owner
///   key;
/// - a machine's key revoked is signed for the owner, names a machine the
///   domain holds, its last key event, a head `head_held` takes and a
///   standing key of the machine; signed by a standing owner key;
/// - a store's head is kept as written, and changes no key.
fn counts(
    domain: &Domain,
    event: &KeyEvent,
    head_held: &dyn Fn(&Head) -> bool,
    verifies: Check,
) -> Result<(Change, String), String> {
    let digest = &domain.digest;
    match event {
        KeyEvent::Later {
            principal,
            key,
            previous,
            head,
            signature,
            possession,
            ..
        } => {
            owners_next(domain, principal, previous)?;
            head_read(head, head_held)?;
            never_held(domain, key)?;
            let signer = by_an_owner(
                domain,
                &owner_registered(digest, key, previous, head),
                signature,
                verifies,
            )?;
            verifies(key, &holds(digest, key), possession)
                .map_err(|why| format!("its new key's own signature does not count: {why}"))?;
            Ok((Change::OwnerKey(key.clone()), signer))
        }
        KeyEvent::Revoked {
            principal,
            key,
            previous,
            head,
            signature,
            ..
        } => {
            owners_next(domain, principal, previous)?;
            head_read(head, head_held)?;
            match domain.principals[0].key(key) {
                Some(HeldKey {
                    revoked: Some(at), ..
                }) => {
                    return Err(format!(
                        "its key {} was revoked at entry {at} already",
                        fingerprint(key)
                    ))
                }
                Some(_) => {}
                None => {
                    return Err(format!(
                        "its key {} is no key of the owner",
                        fingerprint(key)
                    ))
                }
            }
            let signer = by_an_owner(
                domain,
                &owner_revoked(digest, key, previous, head),
                signature,
                verifies,
            )?;
            Ok((Change::OwnerRevoked(key.clone()), signer))
        }
        KeyEvent::MachineRegistered {
            machine,
            key,
            kms,
            previous,
            head,
            by,
            signature,
            ..
        } => {
            owner_signs(domain, by)?;
            if !machine_name(machine) {
                return Err(format!(
                    "it names the machine {machine:?}, and a machine's name is a lowercase letter, then up to 62 lowercase letters, digits and hyphens"
                ));
            }
            if let Some(why) = machine_key_refused(key) {
                return Err(why);
            }
            match (key_type(key) == MACHINE_TYPES[1], kms) {
                (true, None) => {
                    return Err(format!(
                        "its key is of type {}, a key in a cloud key service, and it names no key ARN in KMS",
                        MACHINE_TYPES[1]
                    ))
                }
                (false, Some(_)) => {
                    return Err(format!(
                        "it names a key ARN in KMS, and its key is of type {}, which is no key in KMS",
                        key_type(key)
                    ))
                }
                (_, Some(arn)) if !kms_arn(arn) => {
                    return Err(format!(
                        "it names {arn}, which is no key ARN of the form arn:aws:kms:<region>:<account>:key/<key id>"
                    ))
                }
                _ => {}
            }
            let last = domain.machine(machine).map(|m| &m.last_key_event);
            if previous.as_ref() != last {
                return Err(match (previous, last) {
                    (Some(previous), None) => format!(
                        "it names {previous} as the previous key event of the machine {machine}, which the ledger holds no key event of"
                    ),
                    (_, Some(last)) => format!(
                        "it names {} as the machine {machine}'s previous key event, and its last is {last}",
                        previous.as_ref().map_or_else(|| "none".to_string(), Digest::to_string)
                    ),
                    (None, None) => unreachable!("none is none"),
                });
            }
            head_read(head, head_held)?;
            never_held(domain, key)?;
            let signer = by_an_owner(
                domain,
                &machine_registered(
                    digest,
                    machine,
                    key,
                    kms.as_deref(),
                    previous.as_ref(),
                    head,
                    by,
                ),
                signature,
                verifies,
            )?;
            let change = Change::MachineKey {
                machine: machine.clone(),
                key: key.clone(),
                kms: kms.clone(),
            };
            Ok((change, signer))
        }
        KeyEvent::MachineRevoked {
            machine,
            key,
            previous,
            head,
            by,
            signature,
            ..
        } => {
            owner_signs(domain, by)?;
            let Some(held) = domain.machine(machine) else {
                return Err(format!(
                    "it names the machine {machine}, which the ledger holds no key event of"
                ));
            };
            if *previous != held.last_key_event {
                return Err(format!(
                    "it names {previous} as the machine {machine}'s previous key event, and its last is {}",
                    held.last_key_event
                ));
            }
            head_read(head, head_held)?;
            match held.key(key) {
                Some(HeldKey {
                    revoked: Some(at), ..
                }) => {
                    return Err(format!(
                        "its key {} was revoked at entry {at} already",
                        fingerprint(key)
                    ))
                }
                Some(_) => {}
                None => {
                    return Err(format!(
                        "its key {} is no key of the machine {machine}",
                        fingerprint(key)
                    ))
                }
            }
            let signer = by_an_owner(
                domain,
                &machine_revoked(digest, machine, key, previous, head, by),
                signature,
                verifies,
            )?;
            let change = Change::MachineRevoked {
                machine: machine.clone(),
                key: key.clone(),
            };
            Ok((change, signer))
        }
        KeyEvent::First { .. } => {
            Err("it is a first entry, and the domain has its first already".into())
        }
        KeyEvent::Head(head) => Err(format!(
            "it is the head of {}_{}, and no key event",
            head.store, head.drive
        )),
        KeyEvent::Unmapped { name } => Err(format!(
            "it is the event {name}, which no signature of the domain's owner proves"
        )),
    }
}

/// The time `event` writes, as written; none for an event not mapped.
fn written_at(event: &KeyEvent) -> Option<&str> {
    match event {
        KeyEvent::First { at, .. }
        | KeyEvent::Later { at, .. }
        | KeyEvent::Revoked { at, .. }
        | KeyEvent::MachineRegistered { at, .. }
        | KeyEvent::MachineRevoked { at, .. } => Some(at),
        KeyEvent::Head(head) => Some(&head.at),
        KeyEvent::Unmapped { .. } => None,
    }
}

/// The change `change` that `entry` made, signed by the key whose
/// fingerprint is `signed_by`, at the time its event writes.
fn key_change(change: KeyChangeKind, entry: &Entry, signed_by: String) -> KeyChange {
    KeyChange {
        change,
        entry: entry.number,
        at: written_at(&entry.event).unwrap_or_default().to_string(),
        signed_by,
    }
}

/// A key registered at `entry`, signed by the key whose fingerprint is
/// `signed_by`, standing.
fn registered(key: KeyLine, kms: Option<String>, entry: &Entry, signed_by: String) -> HeldKey {
    HeldKey {
        fingerprint: fingerprint(&key),
        key,
        kms,
        registered: entry.number,
        revoked: None,
        changes: vec![key_change(KeyChangeKind::Registered, entry, signed_by)],
    }
}

/// `held` revoked at `entry`, signed by the key whose fingerprint is
/// `signed_by`.
fn revoked(held: &mut HeldKey, entry: &Entry, signed_by: String) {
    held.revoked = Some(entry.number);
    held.changes
        .push(key_change(KeyChangeKind::Revoked, entry, signed_by));
}

/// `domain` once `entry`, which counts, made `change`, signed by the
/// standing owner key whose fingerprint is `signed_by`.
fn apply(domain: &mut Domain, entry: &Entry, change: Change, signed_by: String) {
    let number = entry.number;
    let leaf = entry.leaf.clone();
    match change {
        Change::OwnerKey(key) => {
            domain.keys.push(OwnerKey {
                fingerprint: fingerprint(&key),
                key: key.clone(),
                entry: number,
            });
            let owner = domain.owner_mut();
            owner.keys.push(registered(key, None, entry, signed_by));
            owner.last_key_event = leaf.clone();
            domain.last_key_event = leaf;
        }
        Change::OwnerRevoked(key) => {
            domain.keys.retain(|standing| standing.key != key);
            let owner = domain.owner_mut();
            if let Some(held) = owner.key_mut(&key) {
                revoked(held, entry, signed_by);
            }
            owner.last_key_event = leaf.clone();
            domain.last_key_event = leaf;
        }
        Change::MachineKey { machine, key, kms } => {
            let held = registered(key, kms, entry, signed_by);
            match domain.machine_mut(&machine) {
                Some(principal) => {
                    principal.keys.push(held);
                    principal.last_key_event = leaf;
                }
                None => domain.principals.push(PrincipalKeys {
                    kind: Kind::Machine,
                    name: Some(machine),
                    id: leaf.clone(),
                    last_key_event: leaf,
                    keys: vec![held],
                }),
            }
        }
        Change::MachineRevoked { machine, key } => {
            if let Some(principal) = domain.machine_mut(&machine) {
                if let Some(held) = principal.key_mut(&key) {
                    revoked(held, entry, signed_by);
                }
                principal.last_key_event = leaf;
            }
        }
    }
}

/// The event of a store's head. A profile reads one that a host wrote as
/// [`KeyEvent::Head`], and answers one that a cloud wrote by this name.
const HEAD: &str = "v1.HeadWritten";

/// What a person does once a backup of the ledger is back in its place, as
/// each message that names a backup says it: the backup holds no entry that
/// was written after it, a revocation among them.
pub const ONCE_BACK: &str =
    "once it is back, revoke again each key that you revoked since that backup was made";

/// The whole ledger unreadable for its entry `number`, which fails a check
/// for `why`.
pub fn unreadable_at(number: u64, why: &str) -> SeamError {
    SeamError::unreadable(
        &source(),
        format!("the trust domain's ledger, for its entry {number}"),
        Some(format!(
            "entry {number}: {why}; a backup of timber's data folder brings the ledger back; {ONCE_BACK}"
        )),
    )
}

/// The domain the ledger's `entries`, in order from the first, give; none
/// where they are none. An entry counts only with the domain's proof. The
/// first key entry that fails a check, and the first event that no owner's
/// signature proves, answers unreadable for the whole ledger, naming the
/// entry, why, and what brings the ledger back: a revocation passed over
/// would leave a key that signs. A store's head that is not proved is named
/// among the uncounted heads, and refuses nothing.
pub fn read(entries: &[Entry]) -> SeamResult<Option<Domain>> {
    read_with(entries, &verifies)
}

/// [`read`], each key event's signature held to `verifies`.
fn read_with(entries: &[Entry], verifies: Check) -> SeamResult<Option<Domain>> {
    let Some(first) = entries.first() else {
        return Ok(None);
    };
    first_counts(&first.event, verifies).map_err(|why| unreadable_at(first.number, &why))?;
    let key = first
        .event
        .key()
        .expect("a first entry registers a key")
        .clone();
    let mut domain = Domain {
        digest: first.leaf.clone(),
        owner: first.leaf.clone(),
        keys: vec![OwnerKey {
            fingerprint: fingerprint(&key),
            key: key.clone(),
            entry: first.number,
        }],
        last_key_event: first.leaf.clone(),
        head: first.head(),
        principals: vec![PrincipalKeys {
            kind: Kind::Owner,
            name: None,
            id: first.leaf.clone(),
            last_key_event: first.leaf.clone(),
            keys: vec![registered(key.clone(), None, first, fingerprint(&key))],
        }],
        heads: Vec::new(),
        counted_heads: Vec::new(),
        uncounted_heads: Vec::new(),
    };
    for (at, entry) in entries.iter().enumerate().skip(1) {
        if let KeyEvent::Head(head) = &entry.event {
            match head_counts(&domain, head) {
                Ok(machine) => count_head(&mut domain, entry, head, machine),
                Err(why) => domain.uncounted_heads.push(Uncounted {
                    entry: entry.number,
                    why,
                }),
            }
            domain.head = entry.head();
            continue;
        }
        if matches!(&entry.event, KeyEvent::Unmapped { name } if name == HEAD) {
            domain.uncounted_heads.push(Uncounted {
                entry: entry.number,
                why: "a cloud wrote it, and a computer's own ledger has none".into(),
            });
            domain.head = entry.head();
            continue;
        }
        let earlier = &entries[..at];
        let head_held = |head: &Head| {
            earlier
                .iter()
                .any(|e| e.number == head.number && e.leaf == head.leaf)
        };
        let (change, signed_by) = counts(&domain, &entry.event, &head_held, verifies)
            .map_err(|why| unreadable_at(entry.number, &why))?;
        apply(&mut domain, entry, change, signed_by);
        domain.head = entry.head();
    }
    Ok(Some(domain))
}

/// Holds `event`, signed and about to be appended after the head that
/// `domain` was read at, or as the first entry where `domain` is none, to
/// [`read`]'s rules; the words why it fails them. A later key event's head
/// must be the head the domain was read at, and the owner's later key is
/// refused while two keys sign as an owner, which [`read`] does not ask.
pub fn check(domain: Option<&Domain>, event: &KeyEvent) -> Result<(), String> {
    match domain {
        None => first_counts(event, &verifies),
        Some(domain) => {
            if matches!(event, KeyEvent::Later { .. }) && domain.keys.len() >= OWNER_KEYS {
                return Err(format!("{OWNER_KEYS} keys sign as an owner already"));
            }
            counts(domain, event, &|head| *head == domain.head, &verifies).map(|_| ())
        }
    }
}

/// An entry that a change of a key asks to be signed, built and held to
/// the rules before any key is asked to sign: its event, each signature
/// still to be made; the message the signing key, `--key`, signs; the
/// message the new key signs, for a person's key; and the head the
/// domain was read at, which the entry names and is appended after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub event: KeyEvent,
    pub message: Vec<u8>,
    pub possession: Option<Vec<u8>>,
    pub head: Head,
}

impl Ask {
    /// The event, signed with `signature` by the signing key and, for a
    /// person's key, with `possession` by the new key.
    pub fn signed(&self, signature: Sshsig, possession: Option<Sshsig>) -> KeyEvent {
        let mut event = self.event.clone();
        match &mut event {
            KeyEvent::Later {
                signature: signed,
                possession: possessed,
                ..
            } => {
                *signed = signature;
                if let Some(possession) = possession {
                    *possessed = possession;
                }
            }
            KeyEvent::Revoked {
                signature: signed, ..
            }
            | KeyEvent::MachineRegistered {
                signature: signed, ..
            }
            | KeyEvent::MachineRevoked {
                signature: signed, ..
            } => *signed = signature,
            KeyEvent::First {
                signature: signed, ..
            } => *signed = signature,
            KeyEvent::Head(_) | KeyEvent::Unmapped { .. } => {}
        }
        event
    }
}

/// A signature not yet made.
fn unsigned() -> Sshsig {
    Sshsig::new("")
}

/// What `key` is to `domain`, as a refusal names the key that signs: a
/// standing key of the owner, a machine's key, a key revoked at an entry,
/// or a key the ledger never held.
fn whose(domain: &Domain, key: &KeyLine) -> String {
    match domain.held(key) {
        Some((principal, held)) => {
            let of = match (&principal.kind, &principal.name) {
                (Kind::Machine, Some(name)) => format!("the machine {name}'s key"),
                _ => "a key of the owner".to_string(),
            };
            match held.revoked {
                Some(at) => format!("{of}, revoked at entry {at}"),
                None => of,
            }
        }
        None => "a key the ledger never held".to_string(),
    }
}

/// Refused, before any key signs, where `by` is no standing owner key of
/// `domain`, in the words `rule` begins with.
fn an_owner_signs(domain: &Domain, by: &KeyLine, rule: &str) -> SeamResult<()> {
    if domain.owner_key(by).is_some() {
        return Ok(());
    }
    Err(refused(format!(
        "{rule}: the key that signs, {}, is {}, and no standing key of the owner",
        fingerprint(by),
        whose(domain, by)
    )))
}

/// Refused, before any key signs, where the ledger holds or held `key`
/// for any principal, naming the principal and the entries that
/// registered and revoked it (a-key-the-ledger-has-held-is-never-registered-in-it-again).
fn not_held(domain: &Domain, key: &KeyLine) -> SeamResult<()> {
    let Some((principal, held)) = domain.held(key) else {
        return Ok(());
    };
    let revoked = held
        .revoked
        .map_or_else(String::new, |at| format!(" and revoked at entry {at}"));
    Err(refused(format!(
        "{} is a key the ledger holds or held: {}'s, registered at entry {}{revoked}; a key the ledger has held is never registered again",
        held.fingerprint,
        principal.principal(),
        held.registered,
    )))
}

/// The entry that registers `key`, a security key or a plain SSH key, as
/// the owner's next key, signed by `by`, a key that stands for the owner,
/// and by `key` itself, at `at`; refused before any key signs where `by`
/// stands for no person, `key` is of no type of a person's key, the ledger
/// holds or held `key`, or two keys sign as an owner already. A local
/// domain holds one person, so the person whose key `by` stands for is the
/// owner
/// (no-one-adds-a-key-for-another-person,
/// a-local-trust-domain-holds-one-person-its-owner).
pub fn ask_person_key(domain: &Domain, by: &KeyLine, key: &KeyLine, at: &str) -> SeamResult<Ask> {
    if domain.owner_key(by).is_none() {
        return Err(refused(format!(
            "the key that signs, {}, stands for no person: it is {}",
            fingerprint(by),
            whose(domain, by)
        )));
    }
    let found = key_type(key);
    if !weir_sign::TYPES.contains(&found) {
        return Err(refused(format!(
            "{} is a key of type {found}, and a person's key is {}",
            fingerprint(key),
            a_persons_key()
        )));
    }
    not_held(domain, key)?;
    if domain.keys.len() >= OWNER_KEYS {
        return Err(refused(format!(
            "{OWNER_KEYS} keys sign as an owner already, so the domain takes no other owner key; revoke one first with timber keys revoke <fingerprint> --key <file>"
        )));
    }
    let head = domain.head.clone();
    let previous = domain.last_key_event.clone();
    let ask = Ask {
        message: owner_registered(&domain.digest, key, &previous, &head),
        possession: Some(holds(&domain.digest, key)),
        event: KeyEvent::Later {
            principal: Principal::Owner(domain.owner.clone()),
            key: key.clone(),
            previous,
            head: head.clone(),
            signature: unsigned(),
            possession: unsigned(),
            at: at.to_string(),
        },
        head,
    };
    Ok(ask)
}

/// Refused, before any key signs, where `by` is no standing owner key:
/// only an owner adds or revokes a machine's key
/// (only-an-owner-adds-or-revokes-a-machines-key).
pub fn machine_signer(domain: &Domain, by: &KeyLine) -> SeamResult<()> {
    an_owner_signs(domain, by, "only an owner adds or revokes a machine's key")
}

/// The entry that registers `key` for the machine `machine`, with `kms`,
/// its key ARN in KMS, for a KMS key, signed by `by`, a standing owner
/// key, at `at`: the machine's first key where the ledger holds no key
/// event of a machine of that name, and a later key of it, after its
/// last key event, otherwise. Refused before any key signs where `by` is
/// no standing owner key, the name is no machine's name, `key` is no
/// machine's key, a P-256 key names no ARN or another key names one, the
/// ARN is not of the published form, or the ledger holds or held `key`.
pub fn ask_machine_key(
    domain: &Domain,
    by: &KeyLine,
    machine: &str,
    key: &KeyLine,
    kms: Option<&str>,
    at: &str,
) -> SeamResult<Ask> {
    machine_signer(domain, by)?;
    if !machine_name(machine) {
        return Err(refused(format!(
            "--machine {machine:?}: a machine's name is a lowercase letter, then up to 62 lowercase letters, digits and hyphens"
        )));
    }
    if public_key(key).is_err() || !MACHINE_TYPES.contains(&key_type(key)) {
        return Err(refused(format!(
            "{} is a key of type {}, and a machine has no person to touch a key: a machine's key is an SSH key, {}, or a key in a cloud key service, {}",
            fingerprint(key),
            key_type(key),
            MACHINE_TYPES[0],
            MACHINE_TYPES[1]
        )));
    }
    match (key_type(key) == MACHINE_TYPES[1], kms) {
        (true, None) => {
            return Err(refused(format!(
                "{} is a key of type {}, a key in a cloud key service, and no key ARN names it: add it with --kms <key ARN>",
                fingerprint(key),
                MACHINE_TYPES[1]
            )))
        }
        (false, Some(arn)) => {
            return Err(refused(format!(
                "{arn} names a key in KMS, and {} is a key of type {}",
                fingerprint(key),
                key_type(key)
            )))
        }
        (_, Some(arn)) if !kms_arn(arn) => {
            return Err(refused(format!(
                "{arn} is no key ARN of the form the ledger takes, arn:aws:kms:<region>:<account>:key/<key id>, its key id a UUID or mrk- and 32 hexadecimal digits"
            )))
        }
        _ => {}
    }
    not_held(domain, key)?;
    let head = domain.head.clone();
    let previous = domain.machine(machine).map(|m| m.last_key_event.clone());
    let by = domain.owner.clone();
    Ok(Ask {
        message: machine_registered(
            &domain.digest,
            machine,
            key,
            kms,
            previous.as_ref(),
            &head,
            &by,
        ),
        possession: None,
        event: KeyEvent::MachineRegistered {
            machine: machine.to_string(),
            key: key.clone(),
            kms: kms.map(str::to_string),
            previous,
            head: head.clone(),
            by,
            signature: unsigned(),
            at: at.to_string(),
        },
        head,
    })
}

/// What a revocation asks: the entry to sign, or the key revoked already,
/// with its principal, which writes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revocation {
    Ask(Ask),
    Already { principal: Principal, key: HeldKey },
}

/// The revocation of the key whose fingerprint is `fingerprint`, signed
/// by `by`, at `at`: absent naming the fingerprint where the ledger never
/// held the key; the revocation that stands where the key is revoked
/// already; refused before any key signs where `by` is no standing key of
/// the owner, for the owner's key, which the owner revokes with any of
/// their keys, the revoked key among them, or for a machine's key, which
/// only an owner revokes. No revocation is refused for the owner keys it
/// leaves (a-person-revokes-their-own-key-and-an-owner-revokes-any-members,
/// a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub fn ask_revoke(
    domain: &Domain,
    by: &KeyLine,
    fingerprint: &str,
    at: &str,
) -> SeamResult<Revocation> {
    let Some((principal, held)) = domain.held_by_fingerprint(fingerprint) else {
        return Err(SeamError::absent(
            &source(),
            format!("the key {fingerprint}: the ledger never held it"),
        ));
    };
    if held.revoked.is_some() {
        return Ok(Revocation::Already {
            principal: principal.principal(),
            key: held.clone(),
        });
    }
    let head = domain.head.clone();
    let key = held.key.clone();
    match (&principal.kind, &principal.name) {
        (Kind::Machine, Some(machine)) => {
            machine_signer(domain, by)?;
            let previous = principal.last_key_event.clone();
            let owner = domain.owner.clone();
            Ok(Revocation::Ask(Ask {
                message: machine_revoked(&domain.digest, machine, &key, &previous, &head, &owner),
                possession: None,
                event: KeyEvent::MachineRevoked {
                    machine: machine.clone(),
                    key,
                    previous,
                    head: head.clone(),
                    by: owner,
                    signature: unsigned(),
                    at: at.to_string(),
                },
                head,
            }))
        }
        _ => {
            an_owner_signs(
                domain,
                by,
                &format!("the owner revokes the owner's key {fingerprint}"),
            )?;
            let previous = domain.last_key_event.clone();
            Ok(Revocation::Ask(Ask {
                message: owner_revoked(&domain.digest, &key, &previous, &head),
                possession: None,
                event: KeyEvent::Revoked {
                    principal: Principal::Owner(domain.owner.clone()),
                    key,
                    previous,
                    head: head.clone(),
                    signature: unsigned(),
                    at: at.to_string(),
                },
                head,
            }))
        }
    }
}

/// The warning while fewer than two standing keys sign as an owner of
/// `domain`, in two lines for one key, what it means and the command
/// that adds the second, and in one for none
/// (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub fn owner_keys_warning(domain: &Domain) -> Option<String> {
    match domain.keys.len() {
        0 => Some(NO_OWNER_KEY.to_string()),
        1 => Some(ONE_KEY_SIGNS.to_string()),
        _ => None,
    }
}

/// The warning of `timber keys` while one key signs as an owner.
pub const ONE_KEY_SIGNS: &str = "one key signs as an owner; a lost key leaves no owner who can sign\nadd a second key: timber keys add --me --ssh-key <file> --key <file>";

/// The warning of `timber keys` while no key signs as an owner.
pub const NO_OWNER_KEY: &str =
    "no key signs as an owner; no owner can sign a change of the domain's keys";

/// What `timber keys` answers: the domain as its ledger gives it, every
/// key of every principal, and the warning while fewer than two standing
/// keys sign as an owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Listed {
    pub domain: Domain,
    pub warning: Option<String>,
}

/// `timber keys` over the trust domain's ledger `ledger`: the domain read
/// from every entry, each counted only with its proof; absent, naming
/// `timber init`, where the ledger holds no entry
/// (timber-manages-every-key-of-every-principal,
/// a-key-event-counts-only-with-its-domains-proof).
pub fn keys(ledger: &dyn Ledger) -> SeamResult<Listed> {
    let domain = domain_now(ledger)?.ok_or_else(|| {
        SeamError::absent(
            &source(),
            "a trust domain: the host has none; make one with timber init --key <file>",
        )
    })?;
    let warning = owner_keys_warning(&domain);
    Ok(Listed { domain, warning })
}

/// What `timber ledger stores` answers: the domain's digest, each store
/// and drive's newest counted head, in the order of its first, and each
/// head that counts for nothing with why
/// (each-store-writes-its-signed-head-into-the-ledger).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Stores {
    pub domain: Digest,
    pub stores: Vec<CountedHead>,
    pub uncounted: Vec<Uncounted>,
}

/// Each store's newest head the ledger holds and counts, and each head
/// that counts for nothing; absent naming `timber init` where the ledger
/// holds no domain.
pub fn stores(ledger: &dyn Ledger) -> SeamResult<Stores> {
    let domain = domain_now(ledger)?.ok_or_else(|| {
        SeamError::absent(
            &source(),
            "a trust domain: the host has none; make one with timber init --key <file>",
        )
    })?;
    Ok(Stores {
        domain: domain.digest,
        stores: domain.heads,
        uncounted: domain.uncounted_heads,
    })
}

/// What a change of a key answers: the entry it wrote, none for a key
/// revoked already; the principal whose key it is, with its id; the key,
/// with its registration and its revocation; the domain as the ledger
/// holds it once the change is over; and the warning while fewer than
/// two keys sign as an owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Changed {
    pub written: Option<Entry>,
    pub principal: Principal,
    pub id: Digest,
    pub key: HeldKey,
    pub domain: Domain,
    pub warning: Option<String>,
}

/// A machine's key as a change of it is given it: an SSH key's line, read
/// from its public key file, or a KMS key's, read from KMS, with its ARN.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineKey {
    pub key: KeyLine,
    pub kms: Option<String>,
}

/// The domain the ledger holds, absent naming `timber init` where it
/// holds no entry.
fn domain_held(ledger: &dyn Ledger) -> SeamResult<Domain> {
    domain_now(ledger)?.ok_or_else(|| {
        SeamError::absent(
            &source(),
            "a trust domain: the host has none; make one with timber init --key <file>",
        )
    })
}

/// The answer once a change is over: `written`, the principal and the
/// key `key` as the ledger holds them now, and the warning.
fn changed(ledger: &dyn Ledger, written: Option<Entry>, key: &KeyLine) -> SeamResult<Changed> {
    let domain = domain_held(ledger)?;
    let (principal, held) = domain.held(key).ok_or_else(|| {
        SeamError::unreadable(
            &source(),
            "the trust domain's ledger",
            Some(format!(
                "the ledger holds no key {} once the change is over",
                fingerprint(key)
            )),
        )
    })?;
    let (principal, id, key) = (principal.principal(), principal.id.clone(), held.clone());
    let warning = owner_keys_warning(&domain);
    Ok(Changed {
        written,
        principal,
        id,
        key,
        domain,
        warning,
    })
}

/// `ask` signed by `by` and, for a person's key, by `new`, each told
/// first what it signs, held to [`check`] against `domain`, and
/// appended after the head it was asked at, so a ledger that moved
/// meanwhile refuses it naming its head
/// (each-principals-key-events-form-their-own-chain).
fn signed_and_appended(
    ledger: &dyn Ledger,
    domain: &Domain,
    ask: &Ask,
    by: (&Named, &Told),
    new: Option<(&Named, &Told)>,
) -> SeamResult<Entry> {
    let signature = by.0.sign(by.1, &ask.message)?;
    let possession = match (new, &ask.possession) {
        (Some((new, tell)), Some(message)) => Some(new.sign(tell, message)?),
        _ => None,
    };
    let event = ask.signed(signature, possession);
    check(Some(domain), &event).map_err(|why| {
        refused(format!(
            "the entry would leave the ledger unreadable: {why}"
        ))
    })?;
    ledger.append(Some(&ask.head), &event)
}

/// `timber keys add --me --ssh-key <new> --key <by>` over the trust
/// domain's ledger `ledger`, each key asked through `keys`, at `at`: the
/// person's next key, registered by an entry that `by`, a key
/// that stands for the person, signs, and that `new` signs too
/// (no-one-adds-a-key-for-another-person,
/// a-later-keys-entry-is-signed-by-a-standing-key-and-by-the-new-key).
/// Every refusal of [`ask_person_key`], and a key of no type of a
/// person's key, comes before any key signs; absent naming `timber init` on a
/// host with no domain.
pub fn add_person_key(
    ledger: &dyn Ledger,
    keys: &dyn weir_sign::Keys,
    by: &weir_sign::Key,
    new: &weir_sign::Key,
    at: &str,
) -> SeamResult<Changed> {
    let domain = domain_held(ledger)?;
    let by = signing(keys, "--key", by, &|found| {
        format!(
            "the key that signs, --key {}, is a key of type {found}, and stands for no person: a person's key is {}",
            by.path.display(),
            a_persons_key()
        )
    })?;
    let new = signing(keys, "--ssh-key", new, &|found| {
        format!(
            "--ssh-key {} is a key of type {found}, and a person's key is {}",
            new.path.display(),
            a_persons_key()
        )
    })?;
    let ask = ask_person_key(&domain, &by.line, &new.line, at)?;
    let entry = signed_and_appended(
        ledger,
        &domain,
        &ask,
        (
            &by,
            &Told::your(format!(
                "add your new key, {}, to this computer's ledger",
                fingerprint(&new.line)
            )),
        ),
        Some((&new, &Told::your_nth("new", "show that it is yours"))),
    )?;
    changed(ledger, Some(entry), &new.line)
}

/// `timber keys add --machine <machine> --ssh-key <file> --key <by>` or
/// `--kms <key ARN>` over `ledger`, at `at`: the machine's key that
/// `machine_key` gives, registered by an entry that `by`, a standing
/// owner key, signs (only-an-owner-adds-or-revokes-a-machines-key). A
/// `by` that is no standing owner key is refused before `machine_key` is
/// asked, so no key service is reached for it; every refusal of
/// [`ask_machine_key`] comes before any key signs.
pub fn add_machine_key(
    ledger: &dyn Ledger,
    keys: &dyn weir_sign::Keys,
    by: &weir_sign::Key,
    machine: &str,
    machine_key: &mut dyn FnMut() -> SeamResult<MachineKey>,
    at: &str,
) -> SeamResult<Changed> {
    let domain = domain_held(ledger)?;
    let by = signing(keys, "--key", by, &|found| {
        format!(
            "only an owner adds or revokes a machine's key: the key that signs, --key {}, is a key of type {found}, and no owner's key",
            by.path.display()
        )
    })?;
    machine_signer(&domain, &by.line)?;
    let given = machine_key()?;
    let ask = ask_machine_key(
        &domain,
        &by.line,
        machine,
        &given.key,
        given.kms.as_deref(),
        at,
    )?;
    let entry = signed_and_appended(
        ledger,
        &domain,
        &ask,
        (
            &by,
            &Told::your(format!(
                "add the machine {machine}'s key, {}, to this computer's ledger",
                fingerprint(&given.key)
            )),
        ),
        None,
    )?;
    changed(ledger, Some(entry), &given.key)
}

/// `timber keys revoke <fingerprint> --key <by>` over `ledger`, at `at`:
/// the key whose fingerprint it is revoked by an entry that `by` signs,
/// a standing key of the owner, for the owner's key or a machine's
/// (a-person-revokes-their-own-key-and-an-owner-revokes-any-members). A
/// fingerprint the ledger never held is absent naming it, and a key
/// revoked already answers its revocation and writes nothing, each with
/// no key asked; every refusal of [`ask_revoke`] comes before any key
/// signs. No revocation is refused for the owner keys it leaves
/// (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub fn revoke(
    ledger: &dyn Ledger,
    keys: &dyn weir_sign::Keys,
    by: &weir_sign::Key,
    fingerprint: &str,
    at: &str,
) -> SeamResult<Changed> {
    let domain = domain_held(ledger)?;
    let Some((principal, held)) = domain.held_by_fingerprint(fingerprint) else {
        return Err(SeamError::absent(
            &source(),
            format!("the key {fingerprint}: the ledger never held it"),
        ));
    };
    if held.revoked.is_some() {
        let key = held.key.clone();
        return changed(ledger, None, &key);
    }
    let rule = match (&principal.kind, &principal.name) {
        (Kind::Machine, _) => "only an owner adds or revokes a machine's key".to_string(),
        _ => format!("the owner revokes the owner's key {fingerprint}"),
    };
    let by = signing(keys, "--key", by, &|found| {
        format!(
            "{rule}: the key that signs, --key {}, is a key of type {found}, and no standing key of the owner",
            by.path.display()
        )
    })?;
    let Revocation::Ask(ask) = ask_revoke(&domain, &by.line, fingerprint, at)? else {
        unreachable!("a key that stands is revoked by an entry");
    };
    let key = held.key.clone();
    let whose = match (&principal.kind, &principal.name) {
        (Kind::Machine, Some(name)) => format!("the machine {name}'s"),
        _ => "your".to_string(),
    };
    let entry = signed_and_appended(
        ledger,
        &domain,
        &ask,
        (
            &by,
            &Told::your(format!(
                "revoke {whose} key {fingerprint} in this computer's ledger, for good"
            )),
        ),
        None,
    )?;
    changed(ledger, Some(entry), &key)
}

/// What `timber init` is asked: the file of the owner's key, `--key`, the
/// file of the owner's second key, `--second-key`, each as weir-sign's
/// signer takes it, its public half beside it, and the moment each entry
/// it writes names, as the entry writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitAsk {
    pub key: Option<weir_sign::Key>,
    pub second_key: Option<weir_sign::Key>,
    pub at: String,
}

/// The key that timber's signer uses on this computer, and the name it signs
/// as, by which the ledger knows the computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputersKey {
    pub name: String,
    pub key: KeyLine,
}

/// What gives [`init`] the computer's own key, made where there is none; none
/// where the computer signs with no key of a file, or its ledger takes no
/// entry.
pub type OfComputer<'a> = &'a mut dyn FnMut() -> SeamResult<Option<ComputersKey>>;

/// What `timber init` answers: the domain as its ledger holds it once the
/// run is over, each entry the run wrote, the warning while fewer than
/// two keys sign as an owner, and the refusal that left a key of the run
/// unregistered, each entry written standing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Initialized {
    pub domain: Domain,
    pub written: Vec<Entry>,
    pub warning: Option<String>,
    #[serde(
        serialize_with = "crate::an_error",
        skip_serializing_if = "Option::is_none"
    )]
    pub refused: Option<SeamError>,
}

/// The warning while fewer than two keys sign as an owner, in two lines:
/// what it means, and the command that adds the second key
/// (a-trust-domain-keeps-two-keys-that-sign-as-an-owner).
pub const ONE_OWNER_KEY: &str = "one key signs as an owner; a lost key leaves no owner who can sign\nadd a second key: timber init --second-key <file> --key <file>";

/// A refusal of `timber init` or of a change of a key, in `said`'s words.
fn refused(said: impl Into<String>) -> SeamError {
    SeamError::refused(&source(), timber_seams::Why::Said, Some(said.into()))
}

/// What a key is told before it signs: which of the person's keys it is,
/// and what it signs.
struct Told {
    which: &'static str,
    signs: String,
}

impl Told {
    /// The person's key, which signs to `signs`.
    fn your(signs: impl Into<String>) -> Told {
        Told::your_nth("", signs)
    }

    /// The person's `which` key, such as their second, which signs to
    /// `signs`.
    fn your_nth(which: &'static str, signs: impl Into<String>) -> Told {
        Told {
            which,
            signs: signs.into(),
        }
    }

    /// The words the person reads before `key` signs, which name it by its
    /// file and its fingerprint: a security key's ask for its touch, and
    /// a plain key's say that it signs with none
    /// (timbers-key-store-decides-which-key-signs).
    fn words(&self, key: &Named) -> String {
        let Told { which, signs } = self;
        let gap = if which.is_empty() { "" } else { " " };
        let (file, print) = (key.file(), fingerprint(&key.line));
        let (file, signs) = (printable(&file), printable(signs));
        match key.touch {
            Touch::Yes => {
                format!("touch your {which}{gap}security key {file} ({print}) to {signs}\n")
            }
            Touch::No => format!(
                "your {which}{gap}key {file} ({print}) signs to {signs}; it signs with no touch, and each act it signs says so\n"
            ),
        }
    }
}

/// A key named by its file, its signer, its public half's line and whether
/// it signs with a touch.
struct Named<'k> {
    key: weir_sign::Key,
    signer: Box<dyn weir_sign::Signer + 'k>,
    line: KeyLine,
    touch: Touch,
}

impl Named<'_> {
    fn file(&self) -> String {
        self.key.path.display().to_string()
    }

    /// The key's signature over `message`, told first what it signs; a
    /// refusal naming the key and the signer's words where it gives none.
    fn sign(&self, told: &Told, message: &[u8]) -> SeamResult<Sshsig> {
        self.signer.tell(&told.words(self));
        self.signer
            .sign(NAMESPACE, message)
            .map(Sshsig::new)
            .map_err(|error| refused(format!("the key {} did not sign: {error}", self.file())))
    }
}

/// The signer of `key`, named by `flag`, refused before any key signs
/// where its public half cannot be read or is of no type of a person's
/// key.
fn named<'k>(
    keys: &'k dyn weir_sign::Keys,
    flag: &str,
    key: &weir_sign::Key,
) -> SeamResult<Named<'k>> {
    let file = key.path.display().to_string();
    signing(keys, flag, key, &|found| {
        format!(
            "{flag} {file} is a key of type {found}, and an owner's key is {}",
            a_persons_key()
        )
    })
}

/// The signer of `key`, named by `flag`, refused before any key signs
/// where its public half cannot be read, and in the words `of_type` gives
/// a key's type where it is of no type of a person's key.
fn signing<'k>(
    keys: &'k dyn weir_sign::Keys,
    flag: &str,
    key: &weir_sign::Key,
    of_type: &dyn Fn(&str) -> String,
) -> SeamResult<Named<'k>> {
    let file = key.path.display();
    let signer = keys.signer(key).map_err(|error| match &error {
        weir_sign::SignError::KeyType { found } => refused(of_type(found)),
        _ => refused(format!("{flag} {file}: {error}")),
    })?;
    let line = KeyLine::new(weir_sign::key_line(signer.public_key()));
    let touch = weir_sign::check_key_type(signer.public_key())
        .map_err(|_| refused(of_type(key_type(&line))))?;
    Ok(Named {
        key: key.clone(),
        signer,
        line,
        touch,
    })
}

/// The domain the ledger holds now, read from its entries.
fn domain_now(ledger: &dyn Ledger) -> SeamResult<Option<Domain>> {
    read(&ledger.entries()?)
}

/// The answer once the run is over: the domain the ledger holds, what the
/// run wrote, and the warning while fewer than two keys sign as an owner.
fn answered(
    ledger: &dyn Ledger,
    written: Vec<Entry>,
    refusal: Option<SeamError>,
) -> SeamResult<Initialized> {
    let domain = domain_now(ledger)?.ok_or_else(|| refused("the ledger holds no domain"))?;
    let warning = (domain.keys.len() < OWNER_KEYS).then(|| ONE_OWNER_KEY.to_string());
    Ok(Initialized {
        domain,
        written,
        warning,
        refused: refusal,
    })
}

/// Why `second` is refused as the owner's next key of `domain`, held by
/// `holding`, before any key signs: a key the ledger holds or held, or one
/// past the two that sign as an owner.
fn second_refused(domain: &Domain, second: &Named) -> Option<SeamError> {
    if domain.keys.iter().any(|k| k.key == second.line) {
        return Some(refused(format!(
            "--second-key {} is {}, a key the ledger holds already",
            second.file(),
            fingerprint(&second.line)
        )));
    }
    (domain.keys.len() >= OWNER_KEYS).then(|| {
        refused(format!(
            "{OWNER_KEYS} keys sign as an owner already, so the domain takes no other owner key"
        ))
    })
}

/// The entry that registers `second` for the owner of `domain`, signed by
/// `by`, a standing owner key, and by `second` itself, after the head the
/// domain was read at, held to [`check`] and appended after that head.
fn register(
    ledger: &dyn Ledger,
    domain: &Domain,
    by: &Named,
    second: &Named,
    at: &str,
) -> SeamResult<Entry> {
    let head = domain.head.clone();
    let previous = domain.last_key_event.clone();
    let signature = by.sign(
        &Told::your(format!(
            "add your second key, {}, to this computer's ledger",
            fingerprint(&second.line)
        )),
        &owner_registered(&domain.digest, &second.line, &previous, &head),
    )?;
    let possession = second.sign(
        &Told::your_nth("second", "show that it is yours"),
        &holds(&domain.digest, &second.line),
    )?;
    let event = KeyEvent::Later {
        principal: Principal::Owner(domain.owner.clone()),
        key: second.line.clone(),
        previous,
        head: head.clone(),
        signature,
        possession,
        at: at.to_string(),
    };
    check(Some(domain), &event).map_err(|why| {
        refused(format!(
            "the second key's entry would leave the ledger unreadable: {why}"
        ))
    })?;
    ledger.append(Some(&head), &event)
}

/// `timber init` over the trust domain's ledger `ledger`, each key asked
/// through `keys`, the second key asked of `ask` where the owner would
/// hold one key, the request's `--key` names it and the request names no
/// second key
/// (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
/// a-trust-domain-keeps-two-keys-that-sign-as-an-owner,
/// no-one-adds-a-key-for-another-person).
///
/// It reads the domain first, and refuses every case that needs no
/// signature before any key signs: no `--key` on a host with no domain; a
/// key whose public half cannot be read or is of no type of a person's key;
/// the same key twice; a third owner key; a second key with no `--key`,
/// or a `--key` that is no standing owner key. Only then it asks for the
/// second key, where a `--key` could sign it, and for the computer's own
/// key, so the person reads the computer's name before the first signature.
/// Then it asks each key to sign, holds each signed entry to
/// [`check`], and appends it after the head it read, so a ledger that
/// moved meanwhile refuses it naming its head. A key that gives no
/// signature writes no entry of its own, and an entry written before it
/// stands, answered with the refusal.
///
/// Right after the owner's first entry, and before a second key's, it
/// registers the computer's own key, which `computer` gives, signed by
/// `--key`'s ([`ask_computer`]). A domain that stands without that key
/// takes the one entry, so a run that stopped between the two is mended by
/// the next. A computer's key that cannot be registered leaves the domain and
/// a second key as they would be, and is answered as the refusal.
pub fn init(
    ledger: &dyn Ledger,
    keys: &dyn weir_sign::Keys,
    ask: &mut dyn FnMut() -> Option<weir_sign::Key>,
    computer: OfComputer,
    request: &InitAsk,
) -> SeamResult<Initialized> {
    let domain = domain_now(ledger)?;
    let key = request
        .key
        .as_ref()
        .map(|key| named(keys, "--key", key))
        .transpose()?;
    let mut second = request
        .second_key
        .as_ref()
        .map(|key| named(keys, "--second-key", key))
        .transpose()?;
    let same = |key: &Option<Named>, second: &Named| {
        key.as_ref().is_some_and(|key| key.line == second.line)
    };
    match &domain {
        None => {
            let Some(owner) = &key else {
                return Err(refused(
                    "the host has no trust domain: name the owner's key with --key <file>",
                ));
            };
            if let Some(second) = second.as_ref().filter(|second| same(&key, second)) {
                return Err(refused(format!(
                    "--second-key {} is the key of --key, {}, which the ledger would hold already",
                    second.file(),
                    fingerprint(&second.line)
                )));
            }
            if second.is_none() {
                if let Some(asked) = ask() {
                    let asked = named(keys, "the second key", &asked)?;
                    if same(&key, &asked) {
                        return Err(refused(format!(
                            "the second key {} is the key of --key, which the ledger would hold already",
                            asked.file()
                        )));
                    }
                    second = Some(asked);
                }
            }
            let own = computer();
            let here = match &own {
                Ok(Some(ComputersKey { name, .. })) => format!("this computer, {name},"),
                _ => "this computer".to_string(),
            };
            let signature = owner.sign(
                &Told::your(format!(
                    "make it your key on {here} and begin the computer's ledger"
                )),
                &domain_made(&owner.line, &request.at),
            )?;
            let event = KeyEvent::First {
                key: owner.line.clone(),
                signature,
                at: request.at.clone(),
            };
            check(None, &event).map_err(|why| {
                refused(format!(
                    "the first entry would leave the ledger unreadable: {why}"
                ))
            })?;
            let first = ledger.append(None, &event)?;
            later_keys(
                ledger,
                owner,
                own,
                second.as_ref(),
                vec![first],
                &request.at,
            )
        }
        Some(domain) => {
            if let Some(key) = &key {
                if domain.owner_key(&key.line).is_none() {
                    return Err(refused(format!(
                        "--key {} is {}, which is no standing owner key of the domain {}",
                        key.file(),
                        fingerprint(&key.line),
                        domain.digest
                    )));
                }
            }
            if let Some(second) = &second {
                if let Some(not) = second_refused(domain, second) {
                    return Err(not);
                }
                if same(&key, second) {
                    return Err(refused(format!(
                        "--second-key {} is the key of --key, which the ledger holds already",
                        second.file()
                    )));
                }
                if key.is_none() {
                    return Err(refused(
                        "name the standing owner key that signs the second key with --key <file>",
                    ));
                }
            }
            let Some(owner) = &key else {
                return answered(ledger, Vec::new(), None);
            };
            if second.is_none() && domain.keys.len() < OWNER_KEYS {
                if let Some(asked) = ask() {
                    let asked = named(keys, "the second key", &asked)?;
                    if let Some(not) = second_refused(domain, &asked) {
                        return Err(not);
                    }
                    second = Some(asked);
                }
            }
            later_keys(
                ledger,
                owner,
                computer(),
                second.as_ref(),
                Vec::new(),
                &request.at,
            )
        }
    }
}

/// The keys that a run of [`init`] registers after the owner's first, each
/// signed by `owner`: the computer's own, then `second`, after the entries
/// `written`. Where the owner's key does not sign for the computer's, the run
/// asks it nothing more.
fn later_keys(
    ledger: &dyn Ledger,
    owner: &Named,
    computer: SeamResult<Option<ComputersKey>>,
    second: Option<&Named>,
    mut written: Vec<Entry>,
    at: &str,
) -> SeamResult<Initialized> {
    let standing = || domain_now(ledger)?.ok_or_else(|| refused("the ledger holds no domain"));
    let domain = standing()?;
    let mut left_out = None;
    match ask_computer(&domain, owner, computer, at) {
        Ok(None) => {}
        Ok(Some((name, print, ask))) => {
            let told = Told::your(format!(
                "add this computer's own key, {name}'s, {print}, to its ledger"
            ));
            match signed_and_appended(ledger, &domain, &ask, (owner, &told), None) {
                Ok(entry) => written.push(entry),
                Err(not) => return answered(ledger, written, Some(not)),
            }
        }
        Err(not) => left_out = Some(not),
    }
    if let Some(second) = second {
        match register(ledger, &standing()?, owner, second, at) {
            Ok(entry) => written.push(entry),
            Err(not) if written.is_empty() => return Err(not),
            Err(not) => left_out = Some(not),
        }
    }
    answered(ledger, written, left_out)
}

/// The entry that registers the key `computer` gave, with the name it signs
/// as and its fingerprint, for `by`, the owner's key, to sign; none where the
/// ledger holds that key for a machine, a revoked one among them, since a key is registered
/// once. Refused before any key signs where the name is no machine's, or the
/// key is no machine's or the owner's own.
fn ask_computer(
    domain: &Domain,
    by: &Named,
    computer: SeamResult<Option<ComputersKey>>,
    at: &str,
) -> SeamResult<Option<(String, String, Ask)>> {
    let Some(ComputersKey { name, key }) = computer? else {
        return Ok(None);
    };
    if matches!(domain.held(&key), Some((principal, _)) if principal.kind == Kind::Machine) {
        return Ok(None);
    }
    if !machine_name(&name) {
        return Err(refused(format!(
            "this computer's key {} signs as {name:?}, and a machine's name is a lowercase letter, then up to 62 lowercase letters, digits and hyphens: register it with timber keys add --machine <name> --ssh-key <public half> --key {}",
            fingerprint(&key),
            by.file()
        )));
    }
    let ask = ask_machine_key(domain, &by.line, &name, &key, None, at)?;
    Ok(Some((name, fingerprint(&key), ask)))
}

#[cfg(test)]
mod tests;
