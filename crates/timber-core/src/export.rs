//! A drive's export checked by itself, under a trusted root that it is
//! given (a-drives-export-is-verified-by-timbers-verify,
//! verify-a-drives-export-with-timbers-open-verifier,
//! a-bundle-is-verified-under-a-given-root-with-no-service): the form of
//! a store's document, each event's leaf in its store's tree, and each
//! store's chain of events with its tree's root at each size, read from
//! the tree's right edge (each-stores-log-is-proved-by-a-hash-tree).
//!
//! The check takes the export and the trusted root as data and opens
//! nothing. It uses no `git2`, reads no file and no clock, and asks no
//! seam but the signer seam, whose profiles are bound verify-only and
//! reach no service. The binary reads the export's folder and the trusted
//! root, and renders the answer.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};
use timber_seams::Digest;

/// A store's document in a drive's export: the store's id, its object's
/// class, its run of events in their order, the text of each signed head,
/// and, where it holds them, the subtrees before its first event, the
/// consistency proofs between heads and the events held alone with their
/// inclusion proofs. A member of no form makes the document unreadable,
/// naming the member, so a misspelt member is never dropped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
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
    /// read: no JSON, a member it lacks, or a member of no form.
    pub fn read(bytes: &[u8]) -> Result<Document, String> {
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
        let bare = r#"{"store":"flume_d1","class":"FlumeStore","heads":[],"events":[
            {"number":1,"parent":0,"name":"v1.Example","args":{"b":2,"a":"x"},"client":"c1","session":"s1"}]}"#;
        let timed = r#"{"store":"flume_d1","class":"FlumeStore","heads":[],"events":[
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
        let text = r#"{"store":"timber_d1","class":"TimberStore",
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
        let text = r#"{"store":"timber_d1","class":"TimberStore","events":[],"heads":[],
            "tree":[]}"#;
        let why = Document::read(text.as_bytes()).unwrap_err();
        assert!(why.contains("`tree`"), "{why}");
        for lacking in [
            r#"{"class":"TimberStore","events":[],"heads":[]}"#,
            r#"{"store":"timber_d1","events":[],"heads":[]}"#,
            r#"{"store":"timber_d1","class":"TimberStore","heads":[]}"#,
            "no JSON",
        ] {
            assert!(Document::read(lacking.as_bytes()).is_err(), "{lacking}");
        }
        let short = r#"{"store":"timber_d1","class":"TimberStore","events":[],"heads":[],
            "before":["AB"]}"#;
        let why = Document::read(short.as_bytes()).unwrap_err();
        assert!(why.contains("`AB`"), "{why}");
    }

    /// The events numbered `from` to `to`, each naming the one before it.
    fn run(from: u64, to: u64) -> Vec<Event> {
        (from..=to).map(|n| event(n, json!({"n": n}))).collect()
    }

    fn document(events: Vec<Event>, before: Vec<TreeHash>) -> Document {
        Document {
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
}
