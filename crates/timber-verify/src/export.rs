//! A drive's export checked by itself, under a trusted root that it is
//! given (a-drives-export-is-verified-by-timbers-verify,
//! verify-a-drives-export-with-timbers-open-verifier,
//! a-bundle-is-verified-under-a-given-root-with-no-service): the form of
//! a store's document, whose format is read before its other members
//! (a-drives-export-is-a-folder-of-one-json-document-for-each-store),
//! each event's leaf in its store's tree, and each
//! store's chain of events with its tree's root at each size, read from
//! the tree's right edge (each-stores-log-is-proved-by-a-hash-tree), and
//! each signed head read as a checkpoint of its own store, signed by a
//! head key that the trusted root gives, its root held to the tree's
//! where the events give its size and otherwise tied by a consistency
//! proof to a head that holds, and each event held alone tied by an
//! inclusion proof to a head that holds. Of timber's own store, each
//! signed step's digests are held to the envelope and the index it names,
//! a promotion's predecessor to a promotion before it, and its signature
//! told by the signer that the trusted root gives that made it; another
//! tool's steps are told as not checked here. [`verify_export`] answers
//! each store of the export, in the order of its document's file name,
//! and the export holds only where every check of every store holds.
//!
//! The check takes the export and the trusted root as data and opens
//! nothing. It uses no `git2`, reads no file and no clock, and asks no
//! seam but the signer seam, whose profiles are bound verify-only and
//! reach no service. The binary reads the export's folder and the trusted
//! root, and renders the answer. It builds for `wasm32-unknown-unknown`
//! too, the module that the page runs to check each link of a history as
//! it opens (the-page-checks-each-link-of-a-history-as-it-opens), so the
//! page and the binary run this one check.

use std::collections::BTreeMap;
use std::fmt;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};
use signed_note::{Note, NoteError, StandardVerifier, Verifier, VerifierList};
use timber_seams::{
    answer_json, Claim, ClaimKind, Digest, Envelope, Made, NamedSigner, Seam, SeamError,
    SeamResult, Signer, SignerId, Source, BOUND,
};

use tlog_tiles::Checkpoint;

use crate::events::{v1, v2, v3};
use livestore_schema::Event as _;

/// The format of a store's document that this timber reads. The number
/// after the slash goes up when the form of a document changes.
const FORMAT: &str = "boomdrive-export/1";

/// The member `format` of a store's document. It holds nothing: it is
/// written as the text [`FORMAT`] and read from that text alone, so no
/// [`Document`] is of another format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format;

impl Format {
    /// The format that a document's `format` gives, or the words why this
    /// timber does not read the document: a later format, which a newer
    /// timber reads, a value that is no format of an export, or none.
    fn read(value: Option<Value>) -> Result<Format, String> {
        let held = format!("a document that this timber reads holds `\"format\": \"{FORMAT}\"`");
        match value {
            Some(Value::String(text)) if text == FORMAT => Ok(Format),
            Some(Value::String(text)) if Format::is_later(&text) => Err(format!(
                "its format is `{text}`, and this timber reads `{FORMAT}`: check the export with \
                 a newer timber"
            )),
            Some(other) => Err(format!(
                "its format is `{other}`, which is no format of a drive's export: {held}"
            )),
            None => Err(format!("it names no format: {held}")),
        }
    }

    /// Whether `text` is [`FORMAT`] with a number above its own: digits with
    /// no leading zero, compared as text, so one of any length is a number.
    fn is_later(text: &str) -> bool {
        /// A format's name, and its number by its length and then its digits.
        fn numbered(format: &str) -> Option<(&str, usize, &str)> {
            let (name, number) = format.split_once('/')?;
            let whole = !number.starts_with('0') && number.bytes().all(|b| b.is_ascii_digit());
            whole.then_some((name, number.len(), number))
        }
        match (numbered(text), numbered(FORMAT)) {
            (Some(theirs), Some(ours)) => theirs.0 == ours.0 && theirs > ours,
            _ => false,
        }
    }
}

impl Serialize for Format {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(FORMAT)
    }
}

impl<'de> Deserialize<'de> for Format {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Format, D::Error> {
        Format::read(Option::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// A store's document in a drive's export: its format, the store's id, its
/// object's class, its run of events in their order, the text of each
/// signed head, and, where it holds them, the subtrees before its first
/// event, the consistency proofs between heads and the events held alone
/// with their inclusion proofs. A member of no form makes the document
/// unreadable, naming the member, so a misspelt member is never dropped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// The form that the document is in, first in a written document.
    pub format: Format,
    /// The store's id, as in `timber_<drive>`.
    pub store: String,
    /// The class of the store's object, as in `TimberStore`.
    pub class: String,
    pub events: Vec<Event>,
    /// Each signed head as its object keeps it: a C2SP checkpoint as a
    /// C2SP signed note.
    pub heads: Vec<String>,
    /// The root of each perfect subtree of the events before the first,
    /// the largest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<TreeHash>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consistency: Vec<Consistency>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub included: Vec<Included>,
}

impl Document {
    /// The document whose JSON is `bytes`, or the words why it does not
    /// read: no JSON, a format that this timber does not read, a member it
    /// lacks, or a member of no form. Its `format` is read first, wherever
    /// in the text it stands, and a document of another format is judged by
    /// nothing else, so its owner learns which timber reads it.
    pub fn read(bytes: &[u8]) -> Result<Document, String> {
        /// The one member read first. Every other is passed over.
        #[derive(Deserialize)]
        struct Named {
            format: Option<Value>,
        }
        let named: Named = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        Format::read(named.format)?;
        serde_json::from_slice(bytes).map_err(|e| e.to_string())
    }

    /// The origin of each of its heads, and the key name each is signed
    /// under: `boomdrive.dev/<class>/<store id>`.
    pub fn origin(&self) -> String {
        format!("boomdrive.dev/{}/{}", self.class, self.store)
    }
}

/// An event as its store's log records it: its number, the number before
/// it, its name, its arguments or null, and the client and session that
/// wrote it. It takes any other field, such as the time its object
/// stored it, and drops it, since the leaf reads none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub number: u64,
    pub parent: u64,
    pub name: String,
    pub args: Value,
    pub client: String,
    pub session: String,
}

/// A consistency proof between the heads at two sizes, in the form of
/// the object's typed call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consistency {
    pub earlier: u64,
    pub later: u64,
    pub proof: Vec<TreeHash>,
}

/// An event held alone, outside the document's run, with its inclusion
/// proof at a size, in the form of the object's typed call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Included {
    pub event: Event,
    pub size: u64,
    pub path: Vec<TreeHash>,
}

/// A hash of a store's tree, a leaf's or a node's, written as 64
/// lowercase hex digits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TreeHash(pub [u8; 32]);

impl TreeHash {
    /// The hash `text` writes, or the words why it is none.
    pub fn parse(text: &str) -> Result<TreeHash, String> {
        let hex = text.as_bytes();
        if hex.len() != 64 || !hex.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(format!("`{text}` is no hash in 64 lowercase hex digits"));
        }
        let mut bytes = [0; 32];
        for (byte, pair) in bytes.iter_mut().zip(hex.chunks(2)) {
            *byte = (digit(pair[0]) << 4) | digit(pair[1]);
        }
        Ok(TreeHash(bytes))
    }
}

/// The value of one lowercase hex digit.
fn digit(hex: u8) -> u8 {
    match hex {
        b'0'..=b'9' => hex - b'0',
        _ => hex - b'a' + 10,
    }
}

impl fmt::Display for TreeHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl fmt::Debug for TreeHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for TreeHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for TreeHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        TreeHash::parse(&text).map_err(serde::de::Error::custom)
    }
}

impl From<tlog_tiles::Hash> for TreeHash {
    fn from(hash: tlog_tiles::Hash) -> TreeHash {
        TreeHash(hash.0)
    }
}

impl From<TreeHash> for tlog_tiles::Hash {
    fn from(hash: TreeHash) -> tlog_tiles::Hash {
        tlog_tiles::Hash(hash.0)
    }
}

/// The leaf of `event` in its store's tree, as
/// `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`
/// fixes it: the SHA-256 of the byte 0 and the RFC 8785 JSON of the
/// object of six members, `args` the lowercase hex SHA-256 of the
/// arguments' RFC 8785 JSON, or of `null`, and the event's client, name,
/// number, parent and session. No other field of the event is read.
pub fn leaf(event: &Event) -> TreeHash {
    let args = Digest::of(&rfc_8785(&event.args));
    let object = json!({
        "args": args.hex(),
        "client": event.client,
        "name": event.name,
        "number": event.number,
        "parent": event.parent,
        "session": event.session,
    });
    tlog_tiles::record_hash(&rfc_8785(&object)).into()
}

/// `value` in RFC 8785's JSON.
fn rfc_8785(value: &Value) -> Vec<u8> {
    serde_json_canonicalizer::to_vec(value).expect("a JSON value has an RFC 8785 form")
}

/// How one check of a store came out: it holds, it is unproved, as a head
/// that no proof ties to a head that holds, or it fails, with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "answer", content = "why", rename_all = "snake_case")]
pub enum Answer {
    Holds,
    Unproved(String),
    Fails(String),
}

impl Answer {
    pub fn holds(&self) -> bool {
        *self == Answer::Holds
    }
}

/// A store's chain of events: the size that the subtrees before its first
/// event cover, the last event held in order, and whether it holds; where
/// it fails at an event, that event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChainVerified {
    pub before: u64,
    pub last: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
    #[serde(flatten)]
    pub answer: Answer,
}

/// A store's run of events read in order: its chain, and the root of its
/// tree at each size from the size that `before` covers to the last
/// event held in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chained {
    pub chain: ChainVerified,
    pub roots: BTreeMap<u64, TreeHash>,
}

/// `document`'s chain: it holds where its first event is numbered one
/// more than the size that `before` covers, `before` holds a hash for
/// each perfect subtree RFC 9162 splits that size into, each later event
/// is numbered one more than the one before it, and each event names the
/// number before its own as its parent. Otherwise it fails at the first
/// event that breaks it, with why, and the roots stop at the event before.
pub fn chain_of(document: &Document) -> Chained {
    let mut roots = BTreeMap::new();
    let Some(first) = document.events.first() else {
        let answer = if document.before.is_empty() {
            roots.insert(0, Edge::default().root());
            Answer::Holds
        } else {
            Answer::Fails("it holds subtrees before its events, and no event".into())
        };
        let chain = ChainVerified {
            before: 0,
            last: 0,
            at: None,
            answer,
        };
        return Chained { chain, roots };
    };
    let fails = |before, last, at, why| ChainVerified {
        before,
        last,
        at: Some(at),
        answer: Answer::Fails(why),
    };
    let Some(before) = first.number.checked_sub(1) else {
        let chain = fails(0, 0, 0, "event 0 is numbered before event 1".into());
        return Chained { chain, roots };
    };
    let Some(mut edge) = Edge::of(before, &document.before) else {
        let why = format!(
            "it holds {} subtrees before event {}, and the {before} events before it split into {}",
            document.before.len(),
            first.number,
            before.count_ones()
        );
        let chain = fails(before, before, first.number, why);
        return Chained { chain, roots };
    };
    roots.insert(before, edge.root());
    let mut last = before;
    for event in &document.events {
        if event.number != last + 1 {
            let why = format!("event {} follows event {last}", event.number);
            let chain = fails(before, last, event.number, why);
            return Chained { chain, roots };
        }
        if event.parent != last {
            let why = format!(
                "event {} names {} as its parent, not {last}",
                event.number, event.parent
            );
            let chain = fails(before, last, event.number, why);
            return Chained { chain, roots };
        }
        edge.push(leaf(event));
        last = event.number;
        roots.insert(last, edge.root());
    }
    let chain = ChainVerified {
        before,
        last,
        at: None,
        answer: Answer::Holds,
    };
    Chained { chain, roots }
}

/// The right edge of a store's tree: the root of each perfect subtree of
/// its leaves, the largest first, as RFC 9162 splits its size. A leaf
/// pushed joins each subtree of its size, and the tree's root is the
/// edge folded from the right.
#[derive(Clone, Debug, Default)]
struct Edge {
    size: u64,
    subtrees: Vec<TreeHash>,
}

impl Edge {
    /// The edge of a tree of `size` leaves whose perfect subtrees are
    /// `subtrees`, or none where their number does not fit that size.
    fn of(size: u64, subtrees: &[TreeHash]) -> Option<Edge> {
        (subtrees.len() == size.count_ones() as usize).then(|| Edge {
            size,
            subtrees: subtrees.to_vec(),
        })
    }

    fn push(&mut self, leaf: TreeHash) {
        let mut hash = leaf;
        let mut size = self.size;
        while size & 1 == 1 {
            let left = self
                .subtrees
                .pop()
                .expect("a subtree for each bit of the size");
            hash = tlog_tiles::node_hash(left.into(), hash.into()).into();
            size >>= 1;
        }
        self.subtrees.push(hash);
        self.size += 1;
    }

    fn root(&self) -> TreeHash {
        match self.subtrees.split_last() {
            None => tlog_tiles::EMPTY_HASH.into(),
            Some((last, rest)) => rest.iter().rev().fold(*last, |right, left| {
                tlog_tiles::node_hash((*left).into(), right.into()).into()
            }),
        }
    }
}

/// The Ed25519 public key of a stage that signs tree heads, as the
/// trusted root gives it. One key signs every store's heads of its stage,
/// each under its origin's key name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadKey(ed25519_dalek::VerifyingKey);

impl HeadKey {
    /// The key whose 32 bytes `text` writes in base64, or the words why
    /// it is none.
    pub fn parse(text: &str) -> Result<HeadKey, String> {
        let bytes = STANDARD
            .decode(text)
            .map_err(|e| format!("`{text}` is no base64: {e}"))?;
        let bytes: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
            format!(
                "`{text}` is {} bytes, and an Ed25519 public key is 32",
                bytes.len()
            )
        })?;
        ed25519_dalek::VerifyingKey::from_bytes(&bytes)
            .map(HeadKey)
            .map_err(|e| format!("`{text}` is no Ed25519 public key: {e}"))
    }

    /// The C2SP signed note verifier key of this key under `origin`, the
    /// key name a head of that origin is signed under.
    pub fn verifier_key(&self, origin: &str) -> String {
        signed_note::new_ed25519_verifier_key(origin, &self.0)
    }
}

/// A head read: its checkpoint's size and root, where it reads as a
/// checkpoint of the document's own store, and whether a head key that
/// the trusted root gives signed it, with why where none did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadRead {
    pub size: Option<u64>,
    pub root: Option<TreeHash>,
    pub signed: Result<(), String>,
}

/// `text`, a head of the document whose origin is `origin`, read as a
/// C2SP checkpoint as a C2SP signed note: no signed note, no checkpoint,
/// or a checkpoint of another origin is not signed, naming why, and
/// neither is one that no key of `keys` signed under `origin`.
pub fn read_head(text: &str, origin: &str, keys: &[HeadKey]) -> HeadRead {
    let not = |size, root, why: String| HeadRead {
        size,
        root,
        signed: Err(why),
    };
    let note = match Note::from_bytes(text.as_bytes()) {
        Ok(note) => note,
        Err(e) => return not(None, None, format!("it is no signed note: {e}")),
    };
    let checkpoint = match Checkpoint::from_bytes(note.text()) {
        Ok(checkpoint) => checkpoint,
        Err(e) => return not(None, None, format!("it is no checkpoint: {e}")),
    };
    let size = Some(checkpoint.size());
    let root = Some(TreeHash::from(*checkpoint.hash()));
    if checkpoint.origin() != origin {
        let why = format!(
            "its origin is {}, not its store's {origin}",
            checkpoint.origin()
        );
        return not(size, root, why);
    }
    HeadRead {
        size,
        root,
        signed: signed_by(&note, origin, keys),
    }
}

/// Whether one of `keys` signed `note` under the key name `origin`; the
/// words why where none did, or where a signature under a given key's
/// name and id does not verify.
fn signed_by(note: &Note, origin: &str, keys: &[HeadKey]) -> Result<(), String> {
    let mut verifiers: Vec<Box<dyn Verifier>> = Vec::new();
    let mut seen: Vec<HeadKey> = Vec::new();
    for key in keys {
        if seen.contains(key) {
            continue;
        }
        seen.push(*key);
        let verifier = StandardVerifier::new(&key.verifier_key(origin))
            .map_err(|e| format!("no verifier key under {origin}: {e}"))?;
        verifiers.push(Box::new(verifier));
    }
    match note.verify(&VerifierList::new(verifiers)) {
        Ok(_) => Ok(()),
        Err(NoteError::UnverifiedNote) => {
            Err("no head key that the trusted root gives signed it".into())
        }
        Err(e) => Err(format!("its signature does not verify: {e}")),
    }
}

/// A store's head answered: its size and root where it reads as a
/// checkpoint, and whether it holds, is unproved or fails, with why. The
/// heads are answered in the order the document holds them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeadVerified {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<TreeHash>,
    #[serde(flatten)]
    pub answer: Answer,
}

/// An event held alone answered: its number, the size of its proof, and
/// whether its proof ties its leaf to a head that holds at that size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IncludedVerified {
    pub event: u64,
    pub size: u64,
    #[serde(flatten)]
    pub answer: Answer,
}

/// A store's chain, each of its heads and each event it holds alone,
/// answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proved {
    pub chain: ChainVerified,
    pub heads: Vec<HeadVerified>,
    pub included: Vec<IncludedVerified>,
}

/// `document`'s chain, heads and events held alone, under the head keys
/// `keys` (each-stores-log-is-proved-by-a-hash-tree). A signed head holds
/// where the run of events gives its size and its root is the tree's
/// there, and fails where its root is another. A head whose size the run
/// does not give holds where a consistency proof ties it, either way
/// round, to a head that holds; it fails where such a proof does not
/// check, and is unproved where none ties it. The chain fails where the
/// subtrees before its first event give a root that no head of their size
/// holds. An event held alone holds where its inclusion proof ties its
/// leaf to a head that holds at the proof's size.
pub fn proved(document: &Document, keys: &[HeadKey]) -> Proved {
    let Chained { mut chain, roots } = chain_of(document);
    let origin = document.origin();
    let reads: Vec<HeadRead> = document
        .heads
        .iter()
        .map(|text| read_head(text, &origin, keys))
        .collect();

    // Each signed head whose size the run gives, held to its root there.
    let mut answers: Vec<Option<Answer>> = reads
        .iter()
        .map(|read| match (&read.signed, read.size, read.root) {
            (Err(why), _, _) => Some(Answer::Fails(why.clone())),
            (Ok(()), Some(size), Some(root)) => roots.get(&size).map(|given| {
                if *given == root {
                    Answer::Holds
                } else {
                    Answer::Fails(format!(
                        "its root is {root}, and the events give {given} at size {size}"
                    ))
                }
            }),
            (Ok(()), _, _) => Some(Answer::Fails("it is no checkpoint".into())),
        })
        .collect();

    // Each other signed head, tied by a consistency proof to a head that
    // holds, until no more is tied.
    loop {
        let held: Vec<(u64, TreeHash)> = held(&reads, &answers);
        let mut tied = false;
        for (read, answer) in reads.iter().zip(answers.iter_mut()) {
            let (None, Some(size), Some(root)) = (&answer, read.size, read.root) else {
                continue;
            };
            let mut checked = None;
            for proof in &document.consistency {
                for (other, other_root) in &held {
                    let result = if proof.earlier == size && proof.later == *other {
                        consistent(proof, *other_root, root)
                    } else if proof.later == size && proof.earlier == *other {
                        consistent(proof, root, *other_root)
                    } else {
                        continue;
                    };
                    checked = match (checked, result) {
                        (Some(Answer::Fails(why)), _) => Some(Answer::Fails(why)),
                        (_, Err(why)) => Some(Answer::Fails(why)),
                        (_, Ok(())) => Some(Answer::Holds),
                    };
                }
            }
            if checked.is_some() {
                *answer = checked;
                tied = true;
            }
        }
        if !tied {
            break;
        }
    }
    let heads: Vec<HeadVerified> = reads
        .iter()
        .zip(answers)
        .map(|(read, answer)| HeadVerified {
            size: read.size,
            root: read.root,
            answer: answer.unwrap_or_else(|| {
                Answer::Unproved("no consistency proof ties it to a head that holds".into())
            }),
        })
        .collect();
    let held: Vec<(u64, TreeHash)> = heads
        .iter()
        .filter(|h| h.answer.holds())
        .filter_map(|h| Some((h.size?, h.root?)))
        .collect();

    // The subtrees before the first event, held to a head of their size.
    if chain.answer.holds() && chain.before > 0 {
        let root = roots[&chain.before];
        if !held.contains(&(chain.before, root)) {
            chain.at = document.events.first().map(|e| e.number);
            chain.answer = Answer::Fails(format!(
                "no head that holds at size {} has the root {root} of the subtrees before it",
                chain.before
            ));
        }
    }

    // Each event held alone, tied to a head that holds at its proof's size.
    let included = document
        .included
        .iter()
        .map(|alone| {
            let number = alone.event.number;
            let at: Vec<TreeHash> = held
                .iter()
                .filter(|(size, _)| *size == alone.size)
                .map(|(_, root)| *root)
                .collect();
            let answer = if at.is_empty() {
                Answer::Fails(format!("no head that holds is at size {}", alone.size))
            } else {
                included(alone, &at)
            };
            IncludedVerified {
                event: number,
                size: alone.size,
                answer,
            }
        })
        .collect();
    Proved {
        chain,
        heads,
        included,
    }
}

/// The size and root of each head that holds so far.
fn held(reads: &[HeadRead], answers: &[Option<Answer>]) -> Vec<(u64, TreeHash)> {
    reads
        .iter()
        .zip(answers)
        .filter(|(_, answer)| answer.as_ref().is_some_and(Answer::holds))
        .filter_map(|(read, _)| Some((read.size?, read.root?)))
        .collect()
}

/// Whether `proof` ties the head at its later size, of root `later`, to
/// the head at its earlier size, of root `earlier`.
fn consistent(proof: &Consistency, later: TreeHash, earlier: TreeHash) -> Result<(), String> {
    let hashes: Vec<tlog_tiles::Hash> = proof.proof.iter().map(|h| (*h).into()).collect();
    tlog_tiles::check_tree(
        &hashes,
        proof.later,
        later.into(),
        proof.earlier,
        earlier.into(),
    )
    .map_err(|e| {
        format!(
            "the consistency proof from size {} to size {} does not check: {e}",
            proof.earlier, proof.later
        )
    })
}

/// Whether `alone`'s inclusion proof ties its event's leaf to one of the
/// roots `at` of the heads that hold at its size.
fn included(alone: &Included, at: &[TreeHash]) -> Answer {
    let Some(index) = alone.event.number.checked_sub(1) else {
        return Answer::Fails("event 0 is numbered before event 1".into());
    };
    let path: Vec<tlog_tiles::Hash> = alone.path.iter().map(|h| (*h).into()).collect();
    let leaf = leaf(&alone.event);
    let mut why = String::new();
    for root in at {
        match tlog_tiles::check_record(&path, alone.size, (*root).into(), index, leaf.into()) {
            Ok(()) => return Answer::Holds,
            Err(e) => why = e.to_string(),
        }
    }
    Answer::Fails(format!(
        "its inclusion proof at size {} does not check: {why}",
        alone.size
    ))
}

/// The class of timber's own store, whose steps the check reads.
pub const TIMBER_STORE: &str = "TimberStore";

/// A step of timber's store answered: its event's number and name, its
/// claim's kind and its envelope's digest where they read, its
/// promotion's link to its predecessor, the signer that made it and
/// whether that signer's identity has expired, and whether it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StepVerified {
    pub event: u64,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<ClaimKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<Digest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predecessor: Option<Linked>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made_by: Option<SignerId>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub expired: bool,
    #[serde(flatten)]
    pub answer: Answer,
}

/// A promotion's link to the promotion it follows: held by the event
/// numbered here, or before the events the document holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Linked {
    Held(u64),
    BeforeTheHeldEvents,
}

/// A step read and its digests checked: its answer so far, and, where
/// its digests hold, its envelope and its claim's kind for its signer to
/// be told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadStep {
    pub verified: StepVerified,
    pub signed: Option<(Envelope, ClaimKind)>,
}

/// The arguments of a promotion as timber's store holds them.
#[derive(Deserialize)]
struct Promoted {
    repository: String,
    component: String,
    channel: String,
    index: Digest,
    digest: Digest,
    predecessor: Option<Digest>,
    envelope: String,
}

/// The arguments of a report as timber's store holds them.
#[derive(Deserialize)]
struct Reported {
    index: Digest,
    digest: Digest,
    envelope: String,
}

/// The arguments of a publish as timber's store holds them, with its
/// signed link where it has one.
#[derive(Deserialize)]
struct Published {
    index: Digest,
    link: Option<PublishedLink>,
}

#[derive(Deserialize)]
struct PublishedLink {
    digest: Digest,
    envelope: String,
}

/// The arguments of a member's signed policy as timber's store holds them
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
#[derive(Deserialize)]
struct PolicySigned {
    policy: Digest,
    digest: Digest,
    envelope: String,
}

/// The name of each event of timber's store that carries a signed claim,
/// taken from the store's own definition of it, the one the store writes
/// it with, so the check never spells a name of its own
/// (a-reader-names-each-event-by-its-stores-generated-definition).
const PROMOTED: &str = v1::Promoted::NAME;
const REPORTED: &str = v1::Reported::NAME;
const PUBLISHED: &str = v1::Published::NAME;
const POLICY_SIGNED: &str = v3::PolicySigned::NAME;

/// Each event of timber's store that carries no claim, so is no step, by
/// the store's own definition of it. Each event of the store's schema is
/// one of these or one of the four above, which a test holds to the
/// schema's names, so an event that a new version adds is never passed
/// over unread.
const NO_CLAIM: &[&str] = &[
    v1::Declared::NAME,
    v1::Refused::NAME,
    v2::ApplyStarted::NAME,
    v3::Declared::NAME,
    v3::Refused::NAME,
];

/// Each step of `document`, timber's store's, its digests checked: each
/// `v1.Promoted`, `v1.Reported` and `v3.PolicySigned` event, and each
/// `v1.Published` event that holds a link, of its run and held alone, in
/// that order, each event read by the name the store writes it under. A
/// step holds so far where its envelope's digest is the digest it names,
/// its envelope holds a claim of timber's form of its event's kind, about
/// the index it names, or for a signed policy the policy's digest it
/// names, and, for a promotion that names a predecessor, a promotion
/// before it of the same repository, component and channel has that
/// digest; where the run begins after event 1 and none before it has, the
/// link is told as before the held events. An event of a name that is
/// none of the store's that the check reads fails as a step, named, and
/// is never passed over (a-gate-check-fails-what-it-cannot-read).
pub fn read_steps(document: &Document) -> Vec<ReadStep> {
    let events: Vec<&Event> = document
        .events
        .iter()
        .chain(document.included.iter().map(|alone| &alone.event))
        .collect();
    let promotions: Vec<(u64, Promoted)> = events
        .iter()
        .filter(|e| e.name == PROMOTED)
        .filter_map(|e| Some((e.number, serde_json::from_value(e.args.clone()).ok()?)))
        .collect();
    let from_a_snapshot = document.events.first().is_some_and(|e| e.number > 1);
    events
        .into_iter()
        .filter_map(|event| {
            let step = |kind, digest, index, envelope| (kind, digest, index, envelope, "the index");
            let read: Result<_, String> = match event.name.as_str() {
                PROMOTED => args::<Promoted>(event)
                    .map(|p| step(ClaimKind::Promotion, p.digest, p.index, p.envelope)),
                REPORTED => args::<Reported>(event)
                    .map(|r| step(ClaimKind::Report, r.digest, r.index, r.envelope)),
                PUBLISHED => match args::<Published>(event) {
                    Ok(Published { link: None, .. }) => return None,
                    Ok(Published {
                        index,
                        link: Some(link),
                    }) => Ok(step(ClaimKind::Link, link.digest, index, link.envelope)),
                    Err(why) => Err(why),
                },
                POLICY_SIGNED => args::<PolicySigned>(event).map(|p| {
                    (
                        ClaimKind::PolicyChange,
                        p.digest,
                        p.policy,
                        p.envelope,
                        "the policy",
                    )
                }),
                name if NO_CLAIM.contains(&name) => return None,
                _ => Err("verify reads no event of timber's store by this name".to_string()),
            };
            let mut verified = StepVerified {
                event: event.number,
                name: event.name.clone(),
                kind: None,
                digest: None,
                predecessor: None,
                made_by: None,
                expired: false,
                answer: Answer::Holds,
            };
            let (kind, digest, index, envelope, about) = match read {
                Ok(read) => read,
                Err(why) => {
                    verified.answer = Answer::Fails(why);
                    return Some(ReadStep {
                        verified,
                        signed: None,
                    });
                }
            };
            verified.kind = Some(kind);
            verified.digest = Some(digest.clone());
            let checked = digests(kind, &digest, &index, &envelope, about).and_then(|envelope| {
                if kind != ClaimKind::Promotion {
                    return Ok(envelope);
                }
                let promoted: Promoted =
                    args(event).expect("a promotion's arguments read once already");
                let Some(predecessor) = &promoted.predecessor else {
                    return Ok(envelope);
                };
                let before = promotions.iter().find(|(number, p)| {
                    *number < event.number
                        && p.digest == *predecessor
                        && p.repository == promoted.repository
                        && p.component == promoted.component
                        && p.channel == promoted.channel
                });
                verified.predecessor = match before {
                    Some((number, _)) => Some(Linked::Held(*number)),
                    None if from_a_snapshot => Some(Linked::BeforeTheHeldEvents),
                    None => {
                        return Err(format!(
                        "it follows {predecessor}, which no promotion before it of {} {} on {} has",
                        promoted.repository, promoted.component, promoted.channel
                    ))
                    }
                };
                Ok(envelope)
            });
            let signed = match checked {
                Ok(envelope) => Some((envelope, kind)),
                Err(why) => {
                    verified.answer = Answer::Fails(why);
                    None
                }
            };
            Some(ReadStep { verified, signed })
        })
        .collect()
}

/// `event`'s arguments in the form of its name, or the words why not.
fn args<T: serde::de::DeserializeOwned>(event: &Event) -> Result<T, String> {
    serde_json::from_value(event.args.clone())
        .map_err(|e| format!("its arguments are no {}'s: {e}", event.name))
}

/// The envelope that `encoded`, its canonical JSON in base64, writes,
/// where its SHA-256 is `digest` and it holds a claim of timber's form of
/// `kind` about `index`, which the event names as `about`; the words why
/// not.
fn digests(
    kind: ClaimKind,
    digest: &Digest,
    index: &Digest,
    encoded: &str,
    about: &str,
) -> Result<Envelope, String> {
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|e| format!("its envelope is no base64: {e}"))?;
    let held = Digest::of(&bytes);
    if held != *digest {
        return Err(format!(
            "its envelope's digest is {held}, and it names {digest}"
        ));
    }
    let envelope: Envelope =
        serde_json::from_slice(&bytes).map_err(|e| format!("its envelope does not read: {e}"))?;
    let claim =
        Claim::from_envelope(&envelope).ok_or("its envelope holds no claim of timber's form")?;
    if claim.kind != kind {
        return Err(format!(
            "its claim is of the kind {}, not {kind}",
            claim.kind
        ));
    }
    if claim.subject != *index {
        return Err(format!(
            "its claim is about {}, not {about} {index} it names",
            claim.subject
        ));
    }
    Ok(envelope)
}

/// A store's steps: each answered, for timber's store, or not checked
/// here, for another tool's, whose own checker owns its signatures.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Steps {
    Checked(Vec<StepVerified>),
    NotCheckedHere,
}

impl Steps {
    /// Whether each step checked holds; another tool's steps hold
    /// nothing and fail nothing.
    pub fn hold(&self) -> bool {
        match self {
            Steps::Checked(steps) => steps.iter().all(|s| s.answer.holds()),
            Steps::NotCheckedHere => true,
        }
    }
}

/// `document`'s steps: for timber's store, each step whose digests hold
/// told by the signer of `given` that made it, asked of each of `signers`
/// in turn, and marked expired where that signer's identity has expired
/// (a-lapsed-signers-signature-is-made-and-expired). A step fails where
/// no profile finds a given signer that made it, naming the signers it was
/// checked against, or where its signer may not make its claim's kind
/// (a-claim-counts-only-through-a-signer-the-policy-names). Another
/// tool's store's steps are not checked here, and never told as holding.
pub fn steps_of(document: &Document, signers: &[Box<dyn Signer>], given: &[NamedSigner]) -> Steps {
    if document.class != TIMBER_STORE {
        return Steps::NotCheckedHere;
    }
    let steps = read_steps(document)
        .into_iter()
        .map(|read| {
            let mut verified = read.verified;
            let Some((envelope, kind)) = read.signed else {
                return verified;
            };
            let made = match made(signers, &envelope, given) {
                Ok(Some(made)) => made,
                Ok(None) => {
                    let checked: Vec<&str> = given.iter().map(|s| s.id.as_str()).collect();
                    verified.answer = Answer::Fails(format!(
                        "no signer that the trusted root gives made it; checked: {}",
                        checked.join(", ")
                    ));
                    return verified;
                }
                Err(not) => {
                    verified.answer = Answer::Fails(format!("its signature does not read: {not}"));
                    return verified;
                }
            };
            let may = given
                .iter()
                .any(|s| s.id == made.signer && s.kinds.contains(&kind));
            if !may {
                verified.answer = Answer::Fails(format!(
                    "its signer {} may not make a claim of the kind {kind}",
                    made.signer
                ));
            }
            verified.made_by = Some(made.signer);
            verified.expired = made.expired;
            verified
        })
        .collect();
    Steps::Checked(steps)
}

/// Which of `given` made `envelope`, asked of each of `signers` in turn
/// until one says; none where each refuses, and the words of one that
/// cannot read it.
fn made(
    signers: &[Box<dyn Signer>],
    envelope: &Envelope,
    given: &[NamedSigner],
) -> Result<Option<Made>, SeamError> {
    for signer in signers {
        match signer.verify(envelope, given) {
            Ok(made) => return Ok(Some(made)),
            Err(SeamError::Refused(_)) => continue,
            Err(not) => return Err(not),
        }
    }
    Ok(None)
}

/// A document of an export as it was read: its file's name, and the
/// document, or the words why it did not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportDocument {
    pub file: String,
    pub document: Result<Document, String>,
}

impl ExportDocument {
    /// The document of the file `file` whose bytes are `bytes`.
    pub fn read(file: impl Into<String>, bytes: &[u8]) -> ExportDocument {
        ExportDocument {
            file: file.into(),
            document: Document::read(bytes),
        }
    }
}

/// A store of an export answered: its document's file, its id and class,
/// its chain, each head, each event held alone and its steps, and whether
/// every one of them holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StoreVerified {
    pub file: String,
    pub store: String,
    pub class: String,
    pub chain: ChainVerified,
    pub heads: Vec<HeadVerified>,
    pub included: Vec<IncludedVerified>,
    pub steps: Steps,
    pub holds: bool,
}

/// An export answered: a part for each store, in the order of its
/// document's file name, the store's answer or its document unreadable,
/// naming its file; and whether the export holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportVerified {
    pub stores: Vec<SeamResult<StoreVerified>>,
    pub holds: bool,
}

impl Serialize for ExportVerified {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let stores: Vec<Value> = self.stores.iter().map(answer_json).collect();
        json!({ "stores": stores, "holds": self.holds }).serialize(serializer)
    }
}

/// `export` checked under the trusted root's signers `given` and head
/// keys `heads`, each signature asked of the verify-only signer profiles
/// `signers` (a-drives-export-is-verified-by-timbers-verify,
/// a-bundle-is-verified-under-a-given-root-with-no-service). It opens no
/// store, file, landing, policy, service or connection, reads no clock
/// and writes nothing. Each store is answered on its own, in the order of
/// its document's file name; a document that did not read is that
/// store's part unreadable, naming its file, and the rest are answered.
/// The export holds only where every part reads and every check of every
/// store holds, with no head unproved. Before anything is checked, each
/// of `given` must be read by some profile of `signers`: the first that
/// none reads is unreadable, naming it and its signer, and nothing is
/// checked (`a-listed-signer-that-cannot-be-read-is-unreadable`).
pub fn verify_export(
    signers: &[Box<dyn Signer>],
    given: &[NamedSigner],
    export: &[ExportDocument],
    heads: &[HeadKey],
) -> SeamResult<ExportVerified> {
    if let Some(unread) = given
        .iter()
        .find(|listing| !signers.iter().any(|s| s.reads(listing)))
    {
        return Err(SeamError::unreadable(
            &Source::new(Seam::Signer, BOUND),
            format!(
                "the listing {} of the signer {}",
                unread.verified_by, unread.id
            ),
            Some("no signer profile reads it".into()),
        ));
    }
    let mut documents: Vec<&ExportDocument> = export.iter().collect();
    documents.sort_by(|a, b| a.file.cmp(&b.file));
    let stores: Vec<SeamResult<StoreVerified>> = documents
        .into_iter()
        .map(|read| match &read.document {
            Ok(document) => Ok(store(&read.file, document, signers, given, heads)),
            Err(why) => Err(SeamError::unreadable(
                &Source::host(&read.file),
                format!("the export's document {}", read.file),
                Some(why.clone()),
            )),
        })
        .collect();
    let holds = stores
        .iter()
        .all(|part| part.as_ref().is_ok_and(|store| store.holds));
    Ok(ExportVerified { stores, holds })
}

/// `document`, of the file `file`, answered.
fn store(
    file: &str,
    document: &Document,
    signers: &[Box<dyn Signer>],
    given: &[NamedSigner],
    heads: &[HeadKey],
) -> StoreVerified {
    let Proved {
        chain,
        heads,
        included,
    } = proved(document, heads);
    let steps = steps_of(document, signers, given);
    let holds = chain.answer.holds()
        && heads.iter().all(|h| h.answer.holds())
        && included.iter().all(|i| i.answer.holds())
        && steps.hold();
    StoreVerified {
        file: file.to_string(),
        store: document.store.clone(),
        class: document.class.clone(),
        chain,
        heads,
        included,
        steps,
        holds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(number: u64, args: Value) -> Event {
        Event {
            number,
            parent: number - 1,
            name: "v1.Example".into(),
            args,
            client: "c1".into(),
            session: "s1".into(),
        }
    }

    #[test]
    fn leaf_of_the_claims_example() {
        // The example that
        // a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments
        // gives.
        let example = event(1, json!({"b": 2, "a": "x"}));
        assert_eq!(
            Digest::of(&rfc_8785(&example.args)).hex(),
            "768ca668c0f84dd39bf269e25c9a3f0af4812e41026b6fead9a2666078ef16f6"
        );
        assert_eq!(
            leaf(&example).to_string(),
            "16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138"
        );
    }

    #[test]
    fn leaf_of_no_arguments() {
        let none = event(1, Value::Null);
        assert_eq!(
            Digest::of(&rfc_8785(&none.args)).hex(),
            "74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b"
        );
        let object = json!({
            "args": "74234e98afe7498fb5daf1f36ac2d78acc339464f950703b8c019892f982b90b",
            "client": "c1",
            "name": "v1.Example",
            "number": 1,
            "parent": 0,
            "session": "s1",
        });
        assert_eq!(
            leaf(&none),
            tlog_tiles::record_hash(&rfc_8785(&object)).into()
        );
    }

    #[test]
    fn leaf_of_arguments_in_another_order() {
        let one: Value = serde_json::from_str(r#"{"a":"x","b":{"d":1,"c":[2,3]}}"#).unwrap();
        let other: Value = serde_json::from_str(r#"{"b":{"c":[2,3],"d":1},"a":"x"}"#).unwrap();
        assert_eq!(leaf(&event(4, one)), leaf(&event(4, other)));
        let changed: Value = serde_json::from_str(r#"{"b":{"c":[3,2],"d":1},"a":"x"}"#).unwrap();
        assert_ne!(
            leaf(&event(4, json!({"a": "x", "b": {"d": 1, "c": [2, 3]}}))),
            leaf(&event(4, changed))
        );
    }

    #[test]
    fn leaf_drops_a_field_more() {
        let bare = r#"{"format":"boomdrive-export/1","store":"flume_d1","class":"FlumeStore","heads":[],"events":[
            {"number":1,"parent":0,"name":"v1.Example","args":{"b":2,"a":"x"},"client":"c1","session":"s1"}]}"#;
        let timed = r#"{"format":"boomdrive-export/1","store":"flume_d1","class":"FlumeStore","heads":[],"events":[
            {"number":1,"parent":0,"name":"v1.Example","args":{"b":2,"a":"x"},"client":"c1","session":"s1",
             "createdAt":"2026-12-10T09:00:00Z"}]}"#;
        let bare = Document::read(bare.as_bytes()).unwrap();
        let timed = Document::read(timed.as_bytes()).unwrap();
        assert_eq!(bare, timed);
        assert_eq!(leaf(&timed.events[0]), leaf(&bare.events[0]));
        assert_eq!(
            leaf(&timed.events[0]).to_string(),
            "16e7186af3ca46dd7f44e1ec50a2a48ba961cbdb00dc88f66b98359d05e2b138"
        );
    }

    #[test]
    fn document_with_only_a_whole_log() {
        let text = r#"{"format":"boomdrive-export/1","store":"timber_d1","class":"TimberStore",
            "events":[
              {"number":1,"parent":0,"name":"v1.Declared","args":null,"client":"c1","session":"s1"},
              {"number":2,"parent":1,"name":"v1.Declared","args":{"a":1},"client":"c1","session":"s1"}],
            "heads":["boomdrive.dev/TimberStore/timber_d1\n2\nAAAA\n\n— x AAAA\n"]}"#;
        let document = Document::read(text.as_bytes()).unwrap();
        assert_eq!(document.store, "timber_d1");
        assert_eq!(document.class, "TimberStore");
        assert_eq!(document.origin(), "boomdrive.dev/TimberStore/timber_d1");
        assert_eq!(document.events.len(), 2);
        assert_eq!(document.heads.len(), 1);
        assert!(document.before.is_empty());
        assert!(document.consistency.is_empty());
        assert!(document.included.is_empty());
        let written = serde_json::to_value(&document).unwrap();
        assert!(written.get("before").is_none(), "{written}");
    }

    #[test]
    fn document_with_a_member_of_no_form() {
        let text = r#"{"format":"boomdrive-export/1","store":"timber_d1","class":"TimberStore",
            "events":[],"heads":[],
            "tree":[]}"#;
        let why = Document::read(text.as_bytes()).unwrap_err();
        assert!(why.contains("`tree`"), "{why}");
        for member in ["store", "class", "events", "heads"] {
            let mut lacking = json!({
                "format": "boomdrive-export/1",
                "store": "timber_d1",
                "class": "TimberStore",
                "events": [],
                "heads": [],
            });
            lacking.as_object_mut().unwrap().remove(member);
            let why = Document::read(lacking.to_string().as_bytes()).unwrap_err();
            assert!(why.contains(&format!("missing field `{member}`")), "{why}");
        }
        assert!(Document::read(b"no JSON").is_err());
        let short = r#"{"format":"boomdrive-export/1","store":"timber_d1","class":"TimberStore",
            "events":[],"heads":[],
            "before":["AB"]}"#;
        let why = Document::read(short.as_bytes()).unwrap_err();
        assert!(why.contains("`AB`"), "{why}");
    }

    #[test]
    fn format_begins_a_written_document_and_reads_back() {
        let document = document(run(1, 2), Vec::new());
        let written = serde_json::to_string(&document).unwrap();
        assert!(
            written.starts_with(r#"{"format":"boomdrive-export/1","store":"#),
            "{written}"
        );
        assert_eq!(Document::read(written.as_bytes()), Ok(document));
    }

    #[test]
    fn format_of_a_later_number_names_a_newer_timber() {
        for later in [
            "boomdrive-export/2",
            "boomdrive-export/10",
            "boomdrive-export/100000000000000000000",
        ] {
            let why = format!(
                "its format is `{later}`, and this timber reads `boomdrive-export/1`: \
                 check the export with a newer timber"
            );
            for text in [
                // Whole but for its format.
                format!(
                    r#"{{"format":"{later}","store":"timber_d1","class":"TimberStore","events":[],"heads":[]}}"#
                ),
                // A member of no form, and no `heads`.
                format!(
                    r#"{{"format":"{later}","store":"timber_d1","class":"TimberStore","events":[],"anchors":[]}}"#
                ),
                // The same, with `format` last.
                format!(
                    r#"{{"store":"timber_d1","class":"TimberStore","events":[],"anchors":[],"format":"{later}"}}"#
                ),
            ] {
                assert_eq!(Document::read(text.as_bytes()), Err(why.clone()), "{text}");
            }
        }
    }

    #[test]
    fn format_of_no_export_gives_the_member_to_hold() {
        for value in [
            json!("acme/1"),
            json!("boomdrive-export/0"),
            json!("boomdrive-export/01"),
            json!("boomdrive-export/"),
            json!("boomdrive-export/2a"),
            json!(1),
        ] {
            let text = json!({
                "format": value,
                "store": "timber_d1",
                "class": "TimberStore",
                "events": [],
                "heads": [],
            });
            assert_eq!(
                Document::read(text.to_string().as_bytes()),
                Err(format!(
                    "its format is `{value}`, which is no format of a drive's export: a document \
                     that this timber reads holds `\"format\": \"boomdrive-export/1\"`"
                )),
                "{text}"
            );
        }
    }

    #[test]
    fn format_that_is_not_there_gives_the_member_to_hold() {
        for text in [
            r#"{"store":"timber_d1","class":"TimberStore","events":[],"heads":[]}"#,
            r#"{"format":null,"store":"timber_d1","class":"TimberStore","events":[],"heads":[]}"#,
        ] {
            assert_eq!(
                Document::read(text.as_bytes()),
                Err(
                    "it names no format: a document that this timber reads holds \
                     `\"format\": \"boomdrive-export/1\"`"
                        .to_string()
                ),
                "{text}"
            );
        }
    }

    /// The events numbered `from` to `to`, each naming the one before it.
    fn run(from: u64, to: u64) -> Vec<Event> {
        (from..=to).map(|n| event(n, json!({"n": n}))).collect()
    }

    fn document(events: Vec<Event>, before: Vec<TreeHash>) -> Document {
        Document {
            format: Format,
            store: "flume_d1".into(),
            class: "FlumeStore".into(),
            events,
            heads: Vec::new(),
            before,
            consistency: Vec::new(),
            included: Vec::new(),
        }
    }

    /// The root of the tree over `leaves`, as RFC 9162's MTH defines it,
    /// written apart from the edge.
    fn mth(leaves: &[TreeHash]) -> TreeHash {
        match leaves {
            [] => tlog_tiles::EMPTY_HASH.into(),
            [one] => *one,
            _ => {
                let k = 1 << (leaves.len() - 1).ilog2();
                tlog_tiles::node_hash(mth(&leaves[..k]).into(), mth(&leaves[k..]).into()).into()
            }
        }
    }

    #[test]
    fn chain_of_five_events_holds() {
        let events = run(1, 5);
        let leaves: Vec<_> = events.iter().map(leaf).collect();
        let chained = chain_of(&document(events, Vec::new()));
        assert_eq!(
            chained.chain,
            ChainVerified {
                before: 0,
                last: 5,
                at: None,
                answer: Answer::Holds
            }
        );
        for size in 0..=5 {
            assert_eq!(
                chained.roots[&size],
                mth(&leaves[..size as usize]),
                "{size}"
            );
        }
        let json = serde_json::to_value(&chained.chain).unwrap();
        assert_eq!(json, json!({"before": 0, "last": 5, "answer": "holds"}));
    }

    #[test]
    fn chain_with_a_missing_event_fails_at_it() {
        let mut events = run(1, 5);
        events.remove(2);
        events[2].parent = 2;
        let chained = chain_of(&document(events, Vec::new()));
        assert_eq!(chained.chain.at, Some(4));
        assert_eq!(chained.chain.last, 2);
        assert_eq!(
            chained.chain.answer,
            Answer::Fails("event 4 follows event 2".into())
        );
        assert_eq!(chained.roots.keys().copied().collect::<Vec<_>>(), [0, 1, 2]);
        let json = serde_json::to_value(&chained.chain).unwrap();
        assert_eq!(json["answer"], "fails", "{json}");
        assert_eq!(json["why"], "event 4 follows event 2", "{json}");
    }

    #[test]
    fn chain_with_a_wrong_parent_fails_at_it() {
        let mut events = run(1, 5);
        events[2].parent = 1;
        let chained = chain_of(&document(events, Vec::new()));
        assert_eq!(chained.chain.at, Some(3));
        assert_eq!(
            chained.chain.answer,
            Answer::Fails("event 3 names 1 as its parent, not 2".into())
        );
        let first = chain_of(&document(run(5, 6), Vec::new()));
        assert_eq!(first.chain.at, Some(5));
        assert_eq!(
            first.chain.answer,
            Answer::Fails(
                "it holds 0 subtrees before event 5, and the 4 events before it split into 1"
                    .into()
            )
        );
    }

    #[test]
    fn chain_from_a_snapshot_holds_from_its_subtrees() {
        let all = run(1, 8);
        let leaves: Vec<_> = all.iter().map(leaf).collect();
        // Events 6 to 8 from the subtrees of the first five, of four
        // leaves and of one.
        let before = vec![mth(&leaves[..4]), leaves[4]];
        let chained = chain_of(&document(all[5..].to_vec(), before.clone()));
        assert_eq!(chained.chain.answer, Answer::Holds);
        assert_eq!(chained.chain.before, 5);
        assert_eq!(chained.chain.last, 8);
        for size in 5..=8 {
            assert_eq!(
                chained.roots[&size],
                mth(&leaves[..size as usize]),
                "{size}"
            );
        }
        assert!(!chained.roots.contains_key(&4));
        // Subtrees that do not fit the size fail the chain at its first
        // event.
        let short = chain_of(&document(all[5..].to_vec(), before[..1].to_vec()));
        assert_eq!(short.chain.at, Some(6));
        assert!(!short.chain.answer.holds());
        let from_one = chain_of(&document(all.clone(), vec![leaves[0]]));
        assert_eq!(from_one.chain.at, Some(1));
        assert!(!from_one.chain.answer.holds());
    }

    #[test]
    fn chain_root_at_each_size_is_rfc_9162s() {
        // transparency-dev/merkle at 29b90f24a06d3f3fc564771b568414cb76227931,
        // testonly/constants.go (Apache-2.0): `LeafInputs`, and
        // `RootHashes` by size from 0, as boomdrive-cloud's
        // workers/control-plane/test/store/tree.test.ts copies them.
        let leaf_inputs = [
            "",
            "00",
            "10",
            "2021",
            "3031",
            "40414243",
            "5051525354555657",
            "606162636465666768696a6b6c6d6e6f",
        ];
        let root_hashes = [
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d",
            "fac54203e7cc696cf0dfcb42c92a1d9dbaf70ad9e621f4bd8d98662f00e3c125",
            "aeb6bcfe274b70a14fb067a5e5578264db0fa9b51af5e0ba159158f329e06e77",
            "d37ee418976dd95753c1c73862b9398fa2a2cf9b4ff0fdfe8b30cd95209614b7",
            "4e3bbb1f7b478dcfe71fb631631519a3bca12c9aefca1612bfce4c13a86264d4",
            "76e67dadbcdf1e10e1b74ddc608abd2f98dfb16fbce75277b5232a127f2087ef",
            "ddb89be403809e325750d3d263cd78929c2942b7942a34b77e122c9594a74c8c",
            "5dc9da79a70659a9ad559cb701ded9a2ab9d823aad2f4960cfe370eff4604328",
        ];
        let bytes = |hex: &str| -> Vec<u8> {
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect()
        };
        let leaves: Vec<TreeHash> = leaf_inputs
            .iter()
            .map(|input| tlog_tiles::record_hash(&bytes(input)).into())
            .collect();
        let mut edge = Edge::default();
        assert_eq!(edge.root().to_string(), root_hashes[0]);
        for (size, leaf) in leaves.iter().enumerate() {
            edge.push(*leaf);
            assert_eq!(edge.root().to_string(), root_hashes[size + 1], "{size}");
        }
        // The edge of each size, given by its subtrees, gives the same
        // root and the same roots after it.
        for size in 0..=leaves.len() {
            let mut subtrees = Vec::new();
            let mut at = 0;
            for bit in (0..u64::BITS).rev() {
                let width = 1usize << bit;
                if size & width != 0 {
                    subtrees.push(mth(&leaves[at..at + width]));
                    at += width;
                }
            }
            let mut edge = Edge::of(size as u64, &subtrees).unwrap();
            assert_eq!(edge.root().to_string(), root_hashes[size], "{size}");
            for (later, leaf) in leaves.iter().enumerate().skip(size) {
                edge.push(*leaf);
                assert_eq!(edge.root().to_string(), root_hashes[later + 1], "{size}");
            }
        }
    }

    /// The head key of a seed, and a signer of notes by it under `origin`.
    fn signer(seed: [u8; 32], origin: &str) -> (HeadKey, signed_note::StandardSigner) {
        let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
        let public = [&[1u8][..], signing.verifying_key().as_bytes()].concat();
        let private = [&[1u8][..], &seed[..]].concat();
        let skey = format!(
            "PRIVATE+KEY+{origin}+{:08x}+{}",
            signed_note::key_id(origin, &public),
            STANDARD.encode(private)
        );
        (
            HeadKey(signing.verifying_key()),
            signed_note::StandardSigner::new(&skey).unwrap(),
        )
    }

    /// `text` signed as a note by `seed` under `origin`.
    fn signed(text: &str, seed: [u8; 32], origin: &str) -> String {
        let (_, signer) = signer(seed, origin);
        let mut note = Note::new(text.as_bytes(), &[]).unwrap();
        note.add_sigs(&[&signer]).unwrap();
        String::from_utf8(note.to_bytes()).unwrap()
    }

    /// A head of `origin` at `size` with `root`, signed by `seed`, as the
    /// cloud's object writes one.
    fn head(origin: &str, size: u64, root: TreeHash, seed: [u8; 32]) -> String {
        let root = STANDARD.encode(root.0);
        signed(&format!("{origin}\n{size}\n{root}\n"), seed, origin)
    }

    const TIMBER: &str = "boomdrive.dev/TimberStore/timber_d1";
    const STAGE: [u8; 32] = [7; 32];
    const OTHER: [u8; 32] = [9; 32];

    fn stage() -> HeadKey {
        signer(STAGE, TIMBER).0
    }

    #[test]
    fn head_of_a_given_key_is_signed() {
        let root = TreeHash([3; 32]);
        let text = head(TIMBER, 3, root, STAGE);
        assert!(
            text.contains("\n\n— boomdrive.dev/TimberStore/timber_d1 "),
            "{text}"
        );
        let read = read_head(&text, TIMBER, &[signer(OTHER, TIMBER).0, stage()]);
        assert_eq!(
            read,
            HeadRead {
                size: Some(3),
                root: Some(root),
                signed: Ok(())
            }
        );
        // A key given twice is one verifier.
        assert_eq!(read_head(&text, TIMBER, &[stage(), stage()]).signed, Ok(()));
    }

    #[test]
    fn head_of_another_key_fails() {
        let text = head(TIMBER, 3, TreeHash([3; 32]), OTHER);
        let read = read_head(&text, TIMBER, &[stage()]);
        assert_eq!(read.size, Some(3));
        assert_eq!(
            read.signed,
            Err("no head key that the trusted root gives signed it".into())
        );
        assert_eq!(read_head(&text, TIMBER, &[]).signed, read.signed);
        // A signature under the given key's name and id that does not
        // verify fails too.
        let good = head(TIMBER, 3, TreeHash([3; 32]), STAGE);
        let line = good.lines().last().unwrap();
        let mut bytes = STANDARD.decode(line.rsplit(' ').next().unwrap()).unwrap();
        bytes[10] ^= 1;
        let bad = format!(
            "{}— {TIMBER} {}\n",
            &good[..good.len() - line.len() - 1],
            STANDARD.encode(bytes)
        );
        assert_ne!(bad, good);
        let read = read_head(&bad, TIMBER, &[stage()]);
        assert!(
            read.signed
                .as_ref()
                .unwrap_err()
                .starts_with("its signature does not verify"),
            "{read:?}"
        );
    }

    #[test]
    fn head_of_another_store_fails() {
        let flume = "boomdrive.dev/FlumeStore/flume_d1";
        let text = head(flume, 2, TreeHash([4; 32]), STAGE);
        let read = read_head(&text, TIMBER, &[stage(), signer(STAGE, flume).0]);
        assert_eq!(read.size, Some(2));
        assert_eq!(
            read.signed,
            Err(format!("its origin is {flume}, not its store's {TIMBER}"))
        );
    }

    #[test]
    fn head_with_no_checkpoint_fails() {
        let no_size = signed(&format!("{TIMBER}\n"), STAGE, TIMBER);
        let read = read_head(&no_size, TIMBER, &[stage()]);
        assert_eq!(read.size, None);
        assert!(
            read.signed
                .as_ref()
                .unwrap_err()
                .starts_with("it is no checkpoint"),
            "{read:?}"
        );
        let unsigned = format!("{TIMBER}\n3\n{}\n", STANDARD.encode([3; 32]));
        let read = read_head(&unsigned, TIMBER, &[stage()]);
        assert!(
            read.signed
                .as_ref()
                .unwrap_err()
                .starts_with("it is no signed note"),
            "{read:?}"
        );
    }

    #[test]
    fn head_verifier_key_is_the_clouds_vector() {
        // The local stage's vector, `vectors[0]`, in boomdrive-cloud's
        // workers/control-plane/test/store/tree-head.test.ts: the seed
        // that the secret `local` derives, and its verifier key for the
        // origin, which OpenSSL computed apart from the cloud's code.
        let origin = "boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7";
        let seed = "d59b59727c4b742d77b543fa637ef262b20dc2233aab4b64d13b6540214f3cc6";
        let vkey = format!("{origin}+e9bb61a6+AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi");
        // The public key in the trusted root's form: the verifier key's
        // key, after its algorithm's byte.
        let public = STANDARD
            .decode("AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi")
            .unwrap();
        assert_eq!(public[0], 1);
        let given = STANDARD.encode(&public[1..]);
        assert_eq!(given, "fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0+I=");
        let key = HeadKey::parse(&given).unwrap();
        assert_eq!(key.verifier_key(origin), vkey);
        let seed: [u8; 32] = TreeHash::parse(seed).unwrap().0;
        assert_eq!(signer(seed, origin).0, key);
        // A head that the vector's key signs under its origin is signed.
        let text = head(origin, 8, TreeHash([5; 32]), seed);
        assert_eq!(read_head(&text, origin, &[key]).signed, Ok(()));
        assert!(
            HeadKey::parse("fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==")
                .unwrap_err()
                .contains("is 31 bytes")
        );
        assert!(HeadKey::parse("no key").unwrap_err().contains("no base64"));
    }

    #[test]
    fn head_signed_note_reference_verifies() {
        // golang.org/x/mod/sumdb/note's documentation, its "Example", in
        // note.go at golang/mod dd05bf97a6a54cf56aa036c08db133ac4aff65cc
        // (BSD-3-Clause), as boomdrive-cloud's
        // workers/control-plane/test/store/tree-head.test.ts copies it: the
        // signed note and the verifier key.
        let msg = "If you think cryptography is the answer to your problem,\n\
                   then you don't know what your problem is.\n\
                   \n\
                   — PeterNeumann x08go/ZJkuBS9UG/SffcvIAQxVBtiFupLLr8pAcElZInNIuGUgYN1FFYC2pZSNXgKvqfqdngotpRZb6KE6RyyBwJnAM=\n";
        let vkey = "PeterNeumann+c74f20a3+ARpc2QcUPDhMQegwxbzhKqiBfsVkmqq/LDE4izWy10TW";
        let (name, rest) = vkey.split_once('+').unwrap();
        let key = HeadKey::parse(
            &STANDARD.encode(&STANDARD.decode(rest.split_once('+').unwrap().1).unwrap()[1..]),
        )
        .unwrap();
        assert_eq!(key.verifier_key(name), vkey);
        let note = Note::from_bytes(msg.as_bytes()).unwrap();
        assert_eq!(signed_by(&note, name, &[key]), Ok(()));
        assert_eq!(
            signed_by(&note, name, &[stage()]),
            Err("no head key that the trusted root gives signed it".into())
        );
    }

    /// The tree over `leaves` as a log keeps it, from which tlog_tiles
    /// proves records and trees.
    struct Stored(Vec<tlog_tiles::Hash>);

    impl tlog_tiles::HashReader for Stored {
        fn read_hashes(&self, indexes: &[u64]) -> Result<Vec<tlog_tiles::Hash>, tlog_tiles::Error> {
            Ok(indexes.iter().map(|i| self.0[*i as usize]).collect())
        }
    }

    fn stored(leaves: &[TreeHash]) -> Stored {
        let mut stored = Stored(Vec::new());
        for (n, leaf) in leaves.iter().enumerate() {
            let more = tlog_tiles::stored_hashes_for_record_hash(n as u64, (*leaf).into(), &stored)
                .unwrap();
            stored.0.extend(more);
        }
        stored
    }

    fn consistency(stored: &Stored, earlier: u64, later: u64) -> Consistency {
        Consistency {
            earlier,
            later,
            proof: tlog_tiles::prove_tree(later, earlier, stored)
                .unwrap()
                .into_iter()
                .map(TreeHash::from)
                .collect(),
        }
    }

    /// Events 1 to 8 of timber_d1, their leaves and their tree.
    fn eight() -> (Vec<Event>, Vec<TreeHash>, Stored) {
        let events = run(1, 8);
        let leaves: Vec<TreeHash> = events.iter().map(leaf).collect();
        let stored = stored(&leaves);
        (events, leaves, stored)
    }

    fn timber(events: Vec<Event>, before: Vec<TreeHash>, heads: Vec<String>) -> Document {
        Document {
            format: Format,
            store: "timber_d1".into(),
            class: "TimberStore".into(),
            heads,
            ..document(events, before)
        }
    }

    /// The signed head of the tree over `leaves`.
    fn head_over(leaves: &[TreeHash]) -> String {
        head(TIMBER, leaves.len() as u64, mth(leaves), STAGE)
    }

    #[test]
    fn proof_head_over_the_held_events_holds() {
        let (events, leaves, _) = eight();
        let document = timber(
            events[..5].to_vec(),
            Vec::new(),
            vec![head_over(&leaves[..3]), head_over(&leaves[..5])],
        );
        let proved = proved(&document, &[stage()]);
        assert_eq!(proved.chain.answer, Answer::Holds);
        assert_eq!(
            proved.heads,
            [
                HeadVerified {
                    size: Some(3),
                    root: Some(mth(&leaves[..3])),
                    answer: Answer::Holds
                },
                HeadVerified {
                    size: Some(5),
                    root: Some(mth(&leaves[..5])),
                    answer: Answer::Holds
                },
            ]
        );
        let json = serde_json::to_value(&proved.heads[0]).unwrap();
        assert_eq!(json["answer"], "holds", "{json}");
        assert_eq!(json["size"], 3, "{json}");
    }

    #[test]
    fn proof_head_after_an_altered_event_fails() {
        let (mut events, leaves, _) = eight();
        events[1].args = json!({"n": "altered"});
        let altered: Vec<TreeHash> = events.iter().map(leaf).collect();
        let document = timber(
            events[..5].to_vec(),
            Vec::new(),
            vec![head_over(&leaves[..3])],
        );
        let proved = proved(&document, &[stage()]);
        assert_eq!(proved.chain.answer, Answer::Holds);
        assert_eq!(
            proved.heads[0].answer,
            Answer::Fails(format!(
                "its root is {}, and the events give {} at size 3",
                mth(&leaves[..3]),
                mth(&altered[..3])
            ))
        );
    }

    #[test]
    fn proof_earlier_head_holds_by_consistency() {
        let (events, leaves, stored) = eight();
        // Events 5 to 8 from a head at size 4, a head at size 2 before it
        // and one at size 8 after.
        let mut document = timber(
            events[4..].to_vec(),
            vec![mth(&leaves[..4])],
            vec![head_over(&leaves[..2]), head_over(&leaves[..4])],
        );
        document.consistency = vec![consistency(&stored, 2, 4)];
        let answer = proved(&document, &[stage()]);
        assert_eq!(answer.chain.answer, Answer::Holds);
        assert_eq!(answer.heads[0].answer, Answer::Holds);
        assert_eq!(answer.heads[1].answer, Answer::Holds);
        // Either way round, and through a head that a proof tied.
        let mut document = timber(
            events[..2].to_vec(),
            Vec::new(),
            vec![
                head_over(&leaves[..6]),
                head_over(&leaves[..2]),
                head_over(&leaves[..8]),
            ],
        );
        document.consistency = vec![consistency(&stored, 6, 8), consistency(&stored, 2, 6)];
        let answer = proved(&document, &[stage()]);
        assert!(answer.heads.iter().all(|h| h.answer.holds()), "{answer:?}");
    }

    #[test]
    fn proof_head_with_no_proof_is_unproved() {
        let (events, leaves, stored) = eight();
        let mut document = timber(
            events[4..].to_vec(),
            vec![mth(&leaves[..4])],
            vec![head_over(&leaves[..2]), head_over(&leaves[..4])],
        );
        document.consistency = vec![consistency(&stored, 3, 4)];
        let answer = proved(&document, &[stage()]);
        assert_eq!(answer.heads[0].size, Some(2));
        assert_eq!(
            answer.heads[0].answer,
            Answer::Unproved("no consistency proof ties it to a head that holds".into())
        );
        assert_eq!(answer.heads[1].answer, Answer::Holds);
        let json = serde_json::to_value(&answer.heads[0]).unwrap();
        assert_eq!(json["answer"], "unproved", "{json}");
    }

    #[test]
    fn proof_changed_consistency_hash_fails() {
        let (events, leaves, stored) = eight();
        let mut document = timber(
            events[4..].to_vec(),
            vec![mth(&leaves[..4])],
            vec![head_over(&leaves[..2]), head_over(&leaves[..4])],
        );
        let mut changed = consistency(&stored, 2, 4);
        changed.proof[0].0[0] ^= 1;
        document.consistency = vec![changed];
        let answer = proved(&document, &[stage()]);
        assert_eq!(
            answer.heads[0].answer,
            Answer::Fails(
                "the consistency proof from size 2 to size 4 does not check: invalid transparency proof"
                    .into()
            )
        );
        assert_eq!(answer.heads[1].answer, Answer::Holds);
    }

    #[test]
    fn proof_event_held_alone_holds() {
        let (events, leaves, stored) = eight();
        let mut document = timber(
            events[4..].to_vec(),
            vec![mth(&leaves[..4])],
            vec![head_over(&leaves[..4])],
        );
        let path = tlog_tiles::prove_record(4, 1, &stored).unwrap();
        document.included = vec![Included {
            event: events[1].clone(),
            size: 4,
            path: path.into_iter().map(TreeHash::from).collect(),
        }];
        let answer = proved(&document, &[stage()]);
        assert_eq!(
            answer.included,
            [IncludedVerified {
                event: 2,
                size: 4,
                answer: Answer::Holds
            }]
        );
        // The same proof for another event does not check.
        document.included[0].event = events[2].clone();
        let answer = proved(&document, &[stage()]);
        assert_eq!(
            answer.included[0].answer,
            Answer::Fails(
                "its inclusion proof at size 4 does not check: invalid transparency proof".into()
            )
        );
    }

    #[test]
    fn proof_event_at_a_size_with_no_head_fails() {
        let (events, leaves, stored) = eight();
        let mut document = timber(
            events[4..].to_vec(),
            vec![mth(&leaves[..4])],
            vec![head_over(&leaves[..4])],
        );
        let path = tlog_tiles::prove_record(6, 1, &stored).unwrap();
        document.included = vec![Included {
            event: events[1].clone(),
            size: 6,
            path: path.into_iter().map(TreeHash::from).collect(),
        }];
        let answer = proved(&document, &[stage()]);
        assert_eq!(
            answer.included,
            [IncludedVerified {
                event: 2,
                size: 6,
                answer: Answer::Fails("no head that holds is at size 6".into())
            }]
        );
    }

    #[test]
    fn proof_subtrees_that_no_head_gives_fail_the_chain() {
        let (events, leaves, _) = eight();
        let other = TreeHash([1; 32]);
        let document = timber(
            events[4..].to_vec(),
            vec![other],
            vec![head_over(&leaves[..4])],
        );
        let answer = proved(&document, &[stage()]);
        assert_eq!(answer.chain.at, Some(5));
        assert_eq!(
            answer.chain.answer,
            Answer::Fails(format!(
                "no head that holds at size 4 has the root {other} of the subtrees before it"
            ))
        );
        assert!(!answer.heads[0].answer.holds());
        // With no head at their size at all.
        let document = timber(events[4..].to_vec(), vec![mth(&leaves[..4])], Vec::new());
        assert_eq!(proved(&document, &[stage()]).chain.at, Some(5));
    }

    use timber_fakes::form::signed_in;
    use timber_fakes::{FakeSigner, Form};
    use timber_seams::{canonical, Revision};

    use crate::events as store;

    /// `written`, an event of timber's store, as event `number` of an
    /// export: its name and its arguments as the store writes them, built
    /// through the store's own definition, and held to the store's check,
    /// so the steps' tests read only events that the store would write.
    fn as_written(number: u64, written: impl Into<store::Event>) -> Event {
        let written: store::Event = written.into();
        if let Err(refused) = written.check() {
            panic!("the store would not write {}: {refused}", written.name());
        }
        Event {
            name: written.name().into(),
            args: written.args(),
            ..event(number, Value::Null)
        }
    }

    /// Event `number` of timber's store that carries no claim, as the store
    /// writes it: the start of an apply of `production`.
    fn no_step(number: u64) -> Event {
        as_written(
            number,
            v2::ApplyStarted {
                at: "2026-12-07T09:25:07Z".into(),
                by: v2::ApplyStartedBy::Cloud,
                channel: v2::Channel("stable".into()),
                component: v2::Component("lib".into()),
                index: v2::Digest(index(0).to_string()),
                installation: v2::Installation("production".into()),
                repository: v2::Repository("acme/app".into()),
                try_: 1,
                wait_until: "2026-12-07T09:30:07Z".into(),
            },
        )
    }

    /// A claim of `kind` about `index`, signed by the fake signer as
    /// `signer`.
    fn sealed(kind: ClaimKind, index: &Digest, signer: &str) -> Envelope {
        let fake = FakeSigner::new();
        let id = SignerId::new(signer);
        fake.hold(&id);
        let claim = Claim {
            subject: index.clone(),
            kind,
            revision: Revision::new("4f2a9c1"),
            build: None,
            body: json!({"of": index}),
        };
        fake.sign(&claim, &id).unwrap()
    }

    fn encoded(envelope: &Envelope) -> String {
        STANDARD.encode(canonical(envelope))
    }

    fn index(n: u8) -> Digest {
        Digest::of(&[n])
    }

    /// A promotion of `channel` to `index`, signed by `signer`, as event
    /// `number`, following `predecessor`.
    fn promoted(
        number: u64,
        channel: &str,
        to: &Digest,
        predecessor: Option<&Digest>,
        signer: &str,
    ) -> Event {
        let envelope = sealed(ClaimKind::Promotion, to, signer);
        as_written(
            number,
            v1::Promoted {
                channel: v1::Channel(channel.into()),
                component: v1::Component("lib".into()),
                digest: v1::Digest(envelope.digest().to_string()),
                envelope: v1::Envelope(encoded(&envelope)),
                index: v1::Digest(to.to_string()),
                predecessor: predecessor.map(Digest::to_string),
                repository: v1::Repository("acme/app".into()),
            },
        )
    }

    fn reported(number: u64, about: &Digest, signer: &str) -> Event {
        let envelope = sealed(ClaimKind::Report, about, signer);
        as_written(
            number,
            v1::Reported {
                channel: v1::Channel("stable".into()),
                component: v1::Component("lib".into()),
                digest: v1::Digest(envelope.digest().to_string()),
                envelope: v1::Envelope(encoded(&envelope)),
                index: v1::Digest(about.to_string()),
                installation: v1::Installation("production".into()),
                repository: v1::Repository("acme/app".into()),
            },
        )
    }

    fn published(number: u64, of: &Digest, signer: Option<&str>) -> Event {
        let link = signer.map(|signer| {
            let envelope = sealed(ClaimKind::Link, of, signer);
            v1::PublishedLink {
                digest: v1::Digest(envelope.digest().to_string()),
                envelope: v1::Envelope(encoded(&envelope)),
            }
        });
        as_written(
            number,
            v1::Published {
                at: "2026-12-07T09:25:07Z".into(),
                branch: "main".into(),
                component: v1::Component("lib".into()),
                index: v1::Digest(of.to_string()),
                link,
                notes: None,
                repository: v1::Repository("acme/app".into()),
                revision: v1::Revision("4f2a9c1".into()),
                store: "registry, ghcr.io/acme/app".into(),
                tag: "lib-v0.2.0".into(),
                version: v1::Version("0.2.0".into()),
            },
        )
    }

    /// The events numbered `from` to `to` of timber's store, each an
    /// event of no step but those of `steps`, put at their numbers.
    fn timber_log(from: u64, to: u64, steps: Vec<Event>) -> Vec<Event> {
        let mut events: Vec<Event> = (from..=to).map(no_step).collect();
        for step in steps {
            let at = (step.number - from) as usize;
            events[at] = step;
        }
        events
    }

    fn step_of(steps: &[ReadStep], number: u64) -> &StepVerified {
        &steps
            .iter()
            .find(|s| s.verified.event == number)
            .unwrap_or_else(|| panic!("no step {number}: {steps:?}"))
            .verified
    }

    #[test]
    fn step_promotion_as_signed_holds() {
        let promotion = promoted(2, "stable", &index(1), None, "ci");
        let digest = Digest::parse(promotion.args["digest"].as_str().unwrap()).unwrap();
        let events = timber_log(
            1,
            4,
            vec![
                promotion,
                reported(3, &index(1), "ops"),
                published(4, &index(1), Some("ci")),
            ],
        );
        let mut document = timber(events, Vec::new(), Vec::new());
        document.events.push(published(5, &index(2), None));
        let steps = read_steps(&document);
        assert_eq!(steps.len(), 3, "{steps:?}");
        let step = step_of(&steps, 2);
        assert_eq!(step.answer, Answer::Holds);
        assert_eq!(step.kind, Some(ClaimKind::Promotion));
        assert_eq!(step.digest, Some(digest));
        assert_eq!(step.predecessor, None);
        assert!(steps.iter().all(|s| s.signed.is_some()), "{steps:?}");
        assert_eq!(step_of(&steps, 3).kind, Some(ClaimKind::Report));
        assert_eq!(step_of(&steps, 4).kind, Some(ClaimKind::Link));
    }

    #[test]
    fn step_changed_envelope_fails() {
        let mut report = reported(3, &index(1), "ops");
        let other = sealed(ClaimKind::Report, &index(2), "ops");
        let named = report.args["digest"].as_str().unwrap().to_string();
        report.args["envelope"] = json!(encoded(&other));
        let document = timber(timber_log(1, 3, vec![report]), Vec::new(), Vec::new());
        let steps = read_steps(&document);
        let step = step_of(&steps, 3);
        assert_eq!(
            step.answer,
            Answer::Fails(format!(
                "its envelope's digest is {}, and it names {named}",
                other.digest()
            ))
        );
        assert!(steps[0].signed.is_none());
    }

    #[test]
    fn step_subject_beside_another_index_fails() {
        let mut promotion = promoted(2, "stable", &index(1), None, "ci");
        promotion.args["index"] = json!(index(2));
        let document = timber(timber_log(1, 2, vec![promotion]), Vec::new(), Vec::new());
        let steps = read_steps(&document);
        assert_eq!(
            step_of(&steps, 2).answer,
            Answer::Fails(format!(
                "its claim is about {}, not the index {} it names",
                index(1),
                index(2)
            ))
        );
        // A claim of another kind than its event's fails too.
        let mut report = reported(2, &index(1), "ops");
        let promotion = sealed(ClaimKind::Promotion, &index(1), "ci");
        report.args["envelope"] = json!(encoded(&promotion));
        report.args["digest"] = json!(promotion.digest());
        let document = timber(timber_log(1, 2, vec![report]), Vec::new(), Vec::new());
        assert_eq!(
            step_of(&read_steps(&document), 2).answer,
            Answer::Fails("its claim is of the kind promotion, not report".into())
        );
    }

    #[test]
    fn step_move_after_a_move_holds() {
        let first = promoted(4, "stable", &index(1), None, "ci");
        let digest = Digest::parse(first.args["digest"].as_str().unwrap()).unwrap();
        let beta = promoted(5, "beta", &index(1), None, "ci");
        let second = promoted(7, "stable", &index(2), Some(&digest), "ci");
        let document = timber(
            timber_log(1, 8, vec![first, beta, second]),
            Vec::new(),
            Vec::new(),
        );
        let steps = read_steps(&document);
        let step = step_of(&steps, 7);
        assert_eq!(step.answer, Answer::Holds);
        assert_eq!(step.predecessor, Some(Linked::Held(4)));
        let json = serde_json::to_value(step).unwrap();
        assert_eq!(json["predecessor"], json!({"held": 4}), "{json}");
    }

    #[test]
    fn step_predecessor_the_log_does_not_hold_fails() {
        let other = index(9);
        let first = promoted(4, "beta", &index(1), None, "ci");
        let digest = Digest::parse(first.args["digest"].as_str().unwrap()).unwrap();
        let unheld = promoted(7, "stable", &index(2), Some(&other), "ci");
        let on_another_channel = promoted(8, "stable", &index(2), Some(&digest), "ci");
        let document = timber(
            timber_log(1, 8, vec![first, unheld, on_another_channel]),
            Vec::new(),
            Vec::new(),
        );
        let steps = read_steps(&document);
        assert_eq!(
            step_of(&steps, 7).answer,
            Answer::Fails(format!(
                "it follows {other}, which no promotion before it of acme/app lib on stable has"
            ))
        );
        assert!(!step_of(&steps, 8).answer.holds());
    }

    #[test]
    fn step_predecessor_before_a_snapshot_is_told() {
        let other = index(9);
        let step = promoted(7, "stable", &index(2), Some(&other), "ci");
        let events = timber_log(5, 8, vec![step]);
        let document = timber(events, vec![TreeHash([2; 32])], Vec::new());
        let steps = read_steps(&document);
        let step = step_of(&steps, 7);
        assert_eq!(step.answer, Answer::Holds);
        assert_eq!(step.predecessor, Some(Linked::BeforeTheHeldEvents));
        let json = serde_json::to_value(step).unwrap();
        assert_eq!(json["predecessor"], "before_the_held_events", "{json}");
        // A promotion held alone before the run holds the link.
        let first = promoted(2, "stable", &index(1), None, "ci");
        let digest = Digest::parse(first.args["digest"].as_str().unwrap()).unwrap();
        let mut document = timber(
            timber_log(
                5,
                8,
                vec![promoted(7, "stable", &index(2), Some(&digest), "ci")],
            ),
            vec![TreeHash([2; 32])],
            Vec::new(),
        );
        document.included = vec![Included {
            event: first,
            size: 4,
            path: Vec::new(),
        }];
        let steps = read_steps(&document);
        assert_eq!(step_of(&steps, 7).predecessor, Some(Linked::Held(2)));
        assert_eq!(step_of(&steps, 2).answer, Answer::Holds);
    }

    fn listed(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("the key of {id}"),
            kinds: kinds.to_vec(),
            checks: Vec::new(),
            root: None,
            installations: None,
        }
    }

    fn checked(steps: Steps) -> Vec<StepVerified> {
        match steps {
            Steps::Checked(steps) => steps,
            Steps::NotCheckedHere => panic!("timber's steps are checked"),
        }
    }

    fn given() -> Vec<NamedSigner> {
        vec![
            listed("ci", &[ClaimKind::Promotion, ClaimKind::Link]),
            listed("ops", &[ClaimKind::Report]),
        ]
    }

    #[test]
    fn signer_promotion_by_a_given_signer_is_made() {
        let document = timber(
            timber_log(
                1,
                4,
                vec![
                    promoted(2, "stable", &index(1), None, "ci"),
                    reported(3, &index(1), "ops"),
                    published(4, &index(1), Some("ci")),
                ],
            ),
            Vec::new(),
            Vec::new(),
        );
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        let steps = checked(steps_of(&document, &signers, &given()));
        let made: Vec<_> = steps
            .iter()
            .map(|s| (s.event, s.made_by.clone(), s.expired, s.answer.clone()))
            .collect();
        assert_eq!(
            made,
            [
                (2, Some(SignerId::new("ci")), false, Answer::Holds),
                (3, Some(SignerId::new("ops")), false, Answer::Holds),
                (4, Some(SignerId::new("ci")), false, Answer::Holds),
            ]
        );
        let json = serde_json::to_value(&steps[0]).unwrap();
        assert_eq!(json["made_by"], "ci", "{json}");
        assert!(json.get("expired").is_none(), "{json}");
    }

    /// The report of `production` that `ops` made is judged alike whether
    /// `ops` names no installation, this one, another or none at all.
    #[test]
    fn a_signers_installations_narrow_no_step() {
        let document = timber(
            timber_log(1, 3, vec![reported(3, &index(1), "ops")]),
            Vec::new(),
            Vec::new(),
        );
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        let judged = |installations: Option<Vec<String>>| {
            let ops = NamedSigner {
                installations,
                ..listed("ops", &[ClaimKind::Report])
            };
            checked(steps_of(&document, &signers, &[ops]))
        };
        let with_no_list = judged(None);
        assert_eq!(with_no_list.len(), 1, "{with_no_list:?}");
        assert_eq!(with_no_list[0].made_by, Some(SignerId::new("ops")));
        assert_eq!(with_no_list[0].answer, Answer::Holds);
        for list in [
            vec!["lib.production".to_string()],
            vec!["control-plane.staging".to_string()],
            vec![],
        ] {
            assert_eq!(judged(Some(list.clone())), with_no_list, "{list:?}");
        }
    }

    #[test]
    fn signer_expired_is_made_and_expired() {
        let document = timber(
            timber_log(1, 2, vec![promoted(2, "stable", &index(1), None, "ci")]),
            Vec::new(),
            Vec::new(),
        );
        let fake = FakeSigner::new();
        fake.expire(&SignerId::new("ci"));
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(fake)];
        let steps = checked(steps_of(&document, &signers, &given()));
        assert_eq!(steps[0].made_by, Some(SignerId::new("ci")));
        assert!(steps[0].expired);
        assert_eq!(steps[0].answer, Answer::Holds);
        let json = serde_json::to_value(&steps[0]).unwrap();
        assert_eq!(json["expired"], true, "{json}");
    }

    #[test]
    fn signer_not_given_fails() {
        let document = timber(
            timber_log(1, 3, vec![reported(3, &index(1), "stranger")]),
            Vec::new(),
            Vec::new(),
        );
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        let steps = checked(steps_of(&document, &signers, &given()));
        assert_eq!(steps[0].made_by, None);
        assert_eq!(
            steps[0].answer,
            Answer::Fails("no signer that the trusted root gives made it; checked: ci, ops".into())
        );
        // With no signer profile, no signer is found either.
        let steps = checked(steps_of(&document, &[], &given()));
        assert!(!steps[0].answer.holds());
    }

    #[test]
    fn signer_beyond_its_kinds_fails() {
        let document = timber(
            timber_log(1, 2, vec![promoted(2, "stable", &index(1), None, "ops")]),
            Vec::new(),
            Vec::new(),
        );
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        let steps = checked(steps_of(&document, &signers, &given()));
        assert_eq!(steps[0].made_by, Some(SignerId::new("ops")));
        assert_eq!(
            steps[0].answer,
            Answer::Fails("its signer ops may not make a claim of the kind promotion".into())
        );
    }

    #[test]
    fn signer_boom_store_steps_are_not_checked() {
        let mut document = timber(
            timber_log(
                1,
                2,
                vec![promoted(2, "stable", &index(1), None, "stranger")],
            ),
            Vec::new(),
            Vec::new(),
        );
        document.store = "boom_d1".into();
        document.class = "BoomStore".into();
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        let steps = steps_of(&document, &signers, &given());
        assert_eq!(steps, Steps::NotCheckedHere);
        assert!(steps.hold());
        assert_eq!(serde_json::to_value(&steps).unwrap(), "not_checked_here");
    }

    /// timber_d1's document of events 1 to 4, event 2 a promotion by
    /// `ci`, and a head over the four.
    fn timber_export() -> ExportDocument {
        let events = timber_log(1, 4, vec![promoted(2, "stable", &index(1), None, "ci")]);
        let leaves: Vec<TreeHash> = events.iter().map(leaf).collect();
        let document = timber(events, Vec::new(), vec![head_over(&leaves)]);
        ExportDocument {
            file: "timber_d1.json".into(),
            document: Ok(document),
        }
    }

    /// flume_d1's document of events 1 to 3, and a head over them.
    fn flume_export() -> ExportDocument {
        let flume = "boomdrive.dev/FlumeStore/flume_d1";
        let events = run(1, 3);
        let leaves: Vec<TreeHash> = events.iter().map(leaf).collect();
        let document = Document {
            heads: vec![head(flume, 3, mth(&leaves), STAGE)],
            ..document(events, Vec::new())
        };
        ExportDocument {
            file: "flume_d1.json".into(),
            document: Ok(document),
        }
    }

    fn verified(export: &[ExportDocument]) -> ExportVerified {
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        verify_export(&signers, &given(), export, &[stage()]).unwrap()
    }

    fn part(verified: &ExportVerified, at: usize) -> &StoreVerified {
        verified.stores[at].as_ref().unwrap()
    }

    #[test]
    fn answer_every_check_holds() {
        let answer = verified(&[timber_export()]);
        assert!(answer.holds, "{answer:?}");
        let store = part(&answer, 0);
        assert_eq!(store.store, "timber_d1");
        assert_eq!(store.heads.len(), 1);
        assert_eq!(checked(store.steps.clone()).len(), 1);
        let json = serde_json::to_value(&answer).unwrap();
        assert_eq!(json["holds"], true, "{json}");
        assert_eq!(json["stores"][0]["answer"], "ok", "{json}");
        assert_eq!(json["stores"][0]["value"]["holds"], true, "{json}");
        assert_eq!(
            json["stores"][0]["value"]["file"], "timber_d1.json",
            "{json}"
        );
        assert_eq!(
            json["stores"][0]["value"]["chain"]["answer"], "holds",
            "{json}"
        );
        // A listing that no signer profile reads is unreadable, and nothing
        // is checked.
        let fake = FakeSigner::new();
        fake.not_read("the key of ops");
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(fake)];
        let Err(SeamError::Unreadable(u)) =
            verify_export(&signers, &given(), &[timber_export()], &[stage()])
        else {
            panic!("a listing no profile reads is unreadable");
        };
        assert_eq!(u.what, "the listing the key of ops of the signer ops");
    }

    #[test]
    fn answer_one_failed_head_names_it() {
        let mut export = timber_export();
        let document = export.document.as_mut().unwrap();
        document
            .heads
            .push(head(TIMBER, 2, TreeHash([2; 32]), OTHER));
        let answer = verified(&[export, flume_export()]);
        assert!(!answer.holds);
        assert!(part(&answer, 0).holds, "flume_d1 holds");
        let timber = part(&answer, 1);
        assert!(!timber.holds);
        assert_eq!(timber.heads[1].size, Some(2));
        assert_eq!(
            timber.heads[1].answer,
            Answer::Fails("no head key that the trusted root gives signed it".into())
        );
    }

    #[test]
    fn answer_unproved_head_does_not_hold() {
        // A head at size 6, beyond the four events, with no proof.
        let (_, leaves, _) = eight();
        let mut export = timber_export();
        let document = export.document.as_mut().unwrap();
        document.heads.push(head_over(&leaves[..6]));
        let answer = verified(&[export]);
        assert!(!answer.holds);
        let timber = part(&answer, 0);
        assert!(timber.chain.answer.holds());
        assert!(matches!(timber.heads[1].answer, Answer::Unproved(_)));
        assert!(!timber.holds);
    }

    #[test]
    fn answer_unreadable_document_leaves_the_rest() {
        let bad = ExportDocument::read(
            "boom_d1.json",
            b"{\"format\": \"boomdrive-export/1\", \"store\": \"boom_d1\"}",
        );
        let answer = verified(&[timber_export(), bad]);
        assert!(!answer.holds);
        let Err(SeamError::Unreadable(u)) = &answer.stores[0] else {
            panic!("boom_d1.json does not read: {answer:?}");
        };
        assert_eq!(u.what, "the export's document boom_d1.json");
        assert_eq!(u.source, Source::host("boom_d1.json"));
        assert!(
            u.said.as_ref().unwrap().contains("missing field `class`"),
            "{u:?}"
        );
        assert!(part(&answer, 1).holds);
        let json = serde_json::to_value(&answer).unwrap();
        assert_eq!(json["stores"][0]["error"]["kind"], "unreadable", "{json}");
        assert_eq!(json["stores"][1]["answer"], "ok", "{json}");
    }

    #[test]
    fn answer_two_stores_in_file_order() {
        let answer = verified(&[timber_export(), flume_export()]);
        assert!(answer.holds, "{answer:?}");
        let stores: Vec<(&str, &str)> = answer
            .stores
            .iter()
            .map(|p| {
                let p = p.as_ref().unwrap();
                (p.file.as_str(), p.store.as_str())
            })
            .collect();
        assert_eq!(
            stores,
            [
                ("flume_d1.json", "flume_d1"),
                ("timber_d1.json", "timber_d1")
            ]
        );
        assert_eq!(part(&answer, 0).steps, Steps::NotCheckedHere);
        assert!(matches!(part(&answer, 1).steps, Steps::Checked(_)));
    }

    /// A member's signed policy over the policy whose digest is `policy`,
    /// signed by `signer`, as event `number`.
    fn policy_signed(number: u64, policy: &Digest, signer: &str) -> Event {
        let envelope = sealed(ClaimKind::PolicyChange, policy, signer);
        as_written(
            number,
            v3::PolicySigned {
                branch: "main".into(),
                digest: v3::Digest(envelope.digest().to_string()),
                envelope: v3::Envelope(encoded(&envelope)),
                policy: v3::Digest(policy.to_string()),
                repository: v3::Repository("acme/app".into()),
                revision: v3::Revision("4f2a9c1".into()),
            },
        )
    }

    /// A signed policy whose envelope, digest and policy hold is a step
    /// of the kind policy_change, its signature told by the given signers
    /// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    #[test]
    fn step_signed_policy_as_signed_holds() {
        let signed = policy_signed(2, &index(9), "chuck");
        let digest = Digest::parse(signed.args["digest"].as_str().unwrap()).unwrap();
        let document = timber(timber_log(1, 2, vec![signed]), Vec::new(), Vec::new());
        let steps = read_steps(&document);
        let step = step_of(&steps, 2);
        assert_eq!(step.answer, Answer::Holds);
        assert_eq!(step.kind, Some(ClaimKind::PolicyChange));
        assert_eq!(step.digest, Some(digest));
        assert!(steps[0].signed.is_some(), "{steps:?}");
        let signers: Vec<Box<dyn Signer>> = vec![Box::new(FakeSigner::new())];
        let given = vec![listed("chuck", &[ClaimKind::PolicyChange])];
        let steps = checked(steps_of(&document, &signers, &given));
        assert_eq!(steps[0].made_by, Some(SignerId::new("chuck")));
        assert_eq!(steps[0].answer, Answer::Holds);
    }

    /// A signed policy naming a policy digest that is not its claim's
    /// subject fails, naming both digests.
    #[test]
    fn step_signed_policy_over_another_policy_fails() {
        let mut signed = policy_signed(2, &index(9), "chuck");
        signed.args["policy"] = json!(index(8));
        let document = timber(timber_log(1, 2, vec![signed]), Vec::new(), Vec::new());
        let steps = read_steps(&document);
        let step = step_of(&steps, 2);
        assert_eq!(step.name, "v3.PolicySigned");
        assert_eq!(
            step.answer,
            Answer::Fails(format!(
                "its claim is about {}, not the policy {} it names",
                index(9),
                index(8)
            ))
        );
        assert!(steps[0].signed.is_none());
    }

    /// A promotion's envelope held as a signed policy, under that
    /// envelope's digest, fails naming the claim's kind and its event's.
    #[test]
    fn step_move_held_as_a_signed_policy_fails() {
        let mut signed = policy_signed(2, &index(9), "chuck");
        let promotion = sealed(ClaimKind::Promotion, &index(9), "chuck");
        signed.args["envelope"] = json!(encoded(&promotion));
        signed.args["digest"] = json!(promotion.digest());
        let document = timber(timber_log(1, 2, vec![signed]), Vec::new(), Vec::new());
        let steps = read_steps(&document);
        let step = step_of(&steps, 2);
        assert_eq!(step.name, "v3.PolicySigned");
        assert_eq!(
            step.answer,
            Answer::Fails("its claim is of the kind promotion, not policy_change".into())
        );
    }

    /// Each event of timber's store, as its schema names it, is a step the
    /// check reads or an event that carries no claim, and nothing else is:
    /// an event that a new version of the schema adds fails here until the
    /// check reads it (a-gate-check-fails-what-it-cannot-read).
    #[test]
    fn each_event_of_timbers_store_is_a_step_or_carries_no_claim() {
        let mut read: Vec<&str> = [PROMOTED, REPORTED, PUBLISHED, POLICY_SIGNED]
            .into_iter()
            .chain(NO_CLAIM.iter().copied())
            .collect();
        read.sort_unstable();
        let mut written = store::NAMES.to_vec();
        written.sort_unstable();
        assert_eq!(read, written);
    }

    /// An event that carries no claim is no step, and the steps of the
    /// rest hold.
    #[test]
    fn step_of_no_claim_is_none() {
        let mut events = timber_log(1, 3, vec![promoted(2, "stable", &index(1), None, "ci")]);
        for (n, name) in NO_CLAIM.iter().enumerate() {
            let number = 4 + n as u64;
            events.push(Event {
                name: (*name).into(),
                ..no_step(number)
            });
        }
        let document = timber(events, Vec::new(), Vec::new());
        let steps = read_steps(&document);
        assert_eq!(steps.len(), 1, "{steps:?}");
        assert_eq!(step_of(&steps, 2).answer, Answer::Holds);
    }

    /// An event of a name under which timber's store writes no event fails
    /// as a step, named, and is never passed over: a signed policy under
    /// the name `v1.PolicySigned`, which no version of the store's schema
    /// holds, and an event of another store's
    /// (a-gate-check-fails-what-it-cannot-read).
    #[test]
    fn step_of_a_name_the_store_writes_no_event_under_fails_naming_it() {
        let misnamed = Event {
            name: "v1.PolicySigned".into(),
            ..policy_signed(2, &index(9), "chuck")
        };
        let other = Event {
            name: "v1.Noted".into(),
            ..no_step(3)
        };
        let document = timber(
            timber_log(1, 3, vec![misnamed, other]),
            Vec::new(),
            Vec::new(),
        );
        let steps = read_steps(&document);
        let named: Vec<(u64, &str, &Answer)> = steps
            .iter()
            .map(|s| {
                (
                    s.verified.event,
                    s.verified.name.as_str(),
                    &s.verified.answer,
                )
            })
            .collect();
        let fails = Answer::Fails("verify reads no event of timber's store by this name".into());
        assert_eq!(
            named,
            [(2, "v1.PolicySigned", &fails), (3, "v1.Noted", &fails)]
        );
        assert!(steps
            .iter()
            .all(|s| s.signed.is_none() && s.verified.kind.is_none()));
    }

    /// The export of a store holding, for each of two versions, its publish
    /// with its link, `beta`'s move to it and `srv`'s report of it, what is
    /// of the version `n` signed in the `n`th of `forms`.
    fn export_in(forms: [Form; 2]) -> Document {
        use timber_seams::{
            Asker, ChannelName, ComponentName, InstallationName, Link, Moved, Promotion, Satisfied,
            Version,
        };
        let signer = FakeSigner::new();
        let gate = SignerId::new("gate");
        signer.hold(&gate);
        let mut events: Vec<Event> = vec![];
        let mut before: Option<(Moved, Digest)> = None;
        for (n, form) in (1..).zip(forms) {
            let revision = Revision::new(format!("{n:040x}"));
            let to = Moved {
                version: Version::new(format!("0.{n}.0")),
                index: index(n),
            };
            let link = Link {
                index: index(n),
                revision: revision.clone(),
                verdicts: vec![Digest::of(b"a verdict")],
            }
            .claim();
            let promotion = Promotion {
                channel: ChannelName::new("beta"),
                component: ComponentName::new("lib"),
                to: to.clone(),
                from: before.as_ref().map(|(at, _)| at.clone()),
                predecessor: before.as_ref().map(|(_, digest)| digest.clone()),
                asked_by: None,
                asker: Some(Asker::Ci),
                cause: None,
                policy: Satisfied {
                    revision: revision.clone(),
                    claims: vec![],
                },
                at: 1_793_000_000 + u64::from(n),
            };
            let report = crate::reports::Reported {
                installation: InstallationName::new("srv"),
                component: ComponentName::new("lib"),
                channel: ChannelName::new("beta"),
                version: to.version.clone(),
                index: index(n),
                runs: index(n),
                converged_at: "2026-10-26T07:33:20Z".into(),
                at: 1_793_000_000 + u64::from(n),
                credentials: BTreeMap::new(),
            };
            let sign = |claim: &Claim| signed_in(form, || signer.sign(claim, &gate)).unwrap();
            let link = sign(&link);
            let moved = sign(&promotion.claim(revision.clone()));
            let report = sign(&report.claim(revision));
            let digest = |e: &Envelope| v1::Digest(e.digest().to_string());
            let envelope = |e: &Envelope| v1::Envelope(encoded(e));
            let mut published = published(events.len() as u64 + 1, &index(n), None);
            published.args["link"] = json!(v1::PublishedLink {
                digest: digest(&link),
                envelope: envelope(&link),
            });
            events.push(published);
            events.push(as_written(
                events.len() as u64 + 1,
                v1::Promoted {
                    channel: v1::Channel("beta".into()),
                    component: v1::Component("lib".into()),
                    digest: digest(&moved),
                    envelope: envelope(&moved),
                    index: v1::Digest(index(n).to_string()),
                    predecessor: promotion.predecessor.as_ref().map(Digest::to_string),
                    repository: v1::Repository("acme/app".into()),
                },
            ));
            events.push(as_written(
                events.len() as u64 + 1,
                v1::Reported {
                    channel: v1::Channel("beta".into()),
                    component: v1::Component("lib".into()),
                    digest: digest(&report),
                    envelope: envelope(&report),
                    index: v1::Digest(index(n).to_string()),
                    installation: v1::Installation("srv".into()),
                    repository: v1::Repository("acme/app".into()),
                },
            ));
            before = Some((to, moved.digest()));
        }
        timber(events, vec![], vec![])
    }

    /// Each step of `document`, told under the gate alone.
    fn told_by_the_gate(document: &Document) -> Vec<StepVerified> {
        let signer = FakeSigner::new();
        let gate = NamedSigner {
            id: SignerId::new("gate"),
            verified_by: "gate's key".into(),
            kinds: vec![ClaimKind::Promotion, ClaimKind::Report, ClaimKind::Link],
            checks: vec![],
            root: None,
            installations: None,
        };
        match steps_of(document, &[Box::new(signer)], &[gate]) {
            Steps::Checked(steps) => steps,
            Steps::NotCheckedHere => panic!("timber's own store is checked here"),
        }
    }

    /// An export whose links, moves and reports are of both forms holds,
    /// each step told by its signer, and a move follows the one before it
    /// whatever form each is in.
    #[test]
    fn claim_form_an_export_of_both_forms_holds() {
        use Form::{Before, Stays};
        for forms in [[Before, Stays], [Stays, Before], [Stays, Stays]] {
            let document = export_in(forms);
            assert!(chain_of(&document).chain.answer.holds());
            let steps = told_by_the_gate(&document);
            assert_eq!(steps.len(), 6);
            for step in &steps {
                assert_eq!(step.answer, Answer::Holds, "{forms:?}: {step:?}");
                assert_eq!(step.made_by, Some(SignerId::new("gate")));
            }
            assert_eq!(
                steps.iter().map(|s| s.kind.unwrap()).collect::<Vec<_>>(),
                [ClaimKind::Link, ClaimKind::Promotion, ClaimKind::Report].repeat(2)
            );
            assert_eq!(steps[4].predecessor, Some(Linked::Held(2)));
        }
    }

    /// A claim in the form that stays about another index than its event
    /// names fails its step alone.
    #[test]
    fn claim_form_a_step_about_another_index_fails() {
        let mut document = export_in([Form::Before, Form::Stays]);
        document.events[5].args["index"] = json!(index(1));
        let steps = told_by_the_gate(&document);
        let Answer::Fails(why) = &steps[5].answer else {
            panic!("a report of another index held")
        };
        assert!(why.contains(index(1).as_str()), "{why}");
        assert!(steps[..5].iter().all(|s| s.answer.holds()));
    }
}
