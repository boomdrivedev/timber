//! A drive's export checked by itself, under a trusted root that it is
//! given (a-drives-export-is-verified-by-timbers-verify,
//! verify-a-drives-export-with-timbers-open-verifier,
//! a-bundle-is-verified-under-a-given-root-with-no-service): the form of
//! a store's document, and each event's leaf in its store's tree.
//!
//! The check takes the export and the trusted root as data and opens
//! nothing. It uses no `git2`, reads no file and no clock, and asks no
//! seam but the signer seam, whose profiles are bound verify-only and
//! reach no service. The binary reads the export's folder and the trusted
//! root, and renders the answer.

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
}
