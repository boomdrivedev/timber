//! The records' JSON, whose form is the proof's.

use serde_json::{json, Value};
use timber_seams::{Claim, ClaimKind, Proof};

use super::world::{revision, World, POLICY};
use super::*;

/// A world whose reader is given one index, one claim and one move.
fn records() -> Records {
    let mut world = World::under(POLICY);
    let index = b"an index".to_vec();
    let claim = Claim {
        subject: Digest::of(&index),
        kind: ClaimKind::Promotion,
        revision: revision(1),
        build: None,
        body: json!({}),
    };
    let claims = vec![world.signed(&claim, "forge")];
    let moves = vec![world.signed(&claim, "main")];
    world.records.indexes = BTreeMap::from([(Digest::of(&index), Bytes(index))]);
    world.records.claims = claims;
    world.records.moves = moves;
    world.records
}

fn base64(bytes: &[u8]) -> Value {
    json!(Bytes(bytes.to_vec()))
}

/// Each member is written as it was before the proof took the form: bytes
/// in base64, and an envelope as its own bytes in base64.
#[test]
fn proof_form_leaves_the_records_json_as_it_was() {
    let records = records();
    let envelopes = |held: &[Envelope]| -> Vec<Value> {
        let written = held.iter().map(|e| base64(e.written()));
        written.collect()
    };
    let index = Digest::of(b"an index");
    let file = Digest::of(POLICY.as_bytes());
    let written = json!({
        "repository": "acme/shop",
        "branch": "main",
        "channel": "beta",
        "moves": envelopes(&records.moves),
        "policies": envelopes(&records.policies),
        "files": { file.as_str(): base64(POLICY.as_bytes()) },
        "indexes": { index.as_str(): "YW4gaW5kZXg=" },
        "claims": envelopes(&records.claims),
    });
    assert_eq!(json!(records), written);
    assert_eq!(serde_json::from_value::<Records>(written).unwrap(), records);
}

/// The three members of a proof that a channel's records have too stand in a channel's records as they are.
#[test]
fn proof_members_are_read_as_the_records_own() {
    let records = records();
    let proof = Proof::new(
        records.indexes.clone(),
        BTreeMap::new(),
        records.claims.clone(),
        records.moves.clone(),
    );
    let proof = json!(proof);
    let mut written = json!(records);
    for member in ["indexes", "claims", "moves"] {
        assert_eq!(proof[member], written[member], "{member}");
        written[member] = proof[member].clone();
    }
    assert_eq!(serde_json::from_value::<Records>(written).unwrap(), records);
}
