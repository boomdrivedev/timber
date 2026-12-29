//! The fields of the ledger's events that hold what is public by its kind:
//! a key's public half, a signature, a tree's root. Each looks like a
//! secret's run of letters and digits, so timber names them to weir's check
//! of a commit, which then refuses every other form of secret there, a
//! private key's text among them
//! (every-member-sees-every-public-key-and-each-change,
//! no-tool-repeats-a-secret-or-a-private-name).
//!
//! A field is found by the type that its event's published schema gives it,
//! with no list of events to add a new one to.
//!
//! Beside them, timber's own check refuses a store's head whose `writtenBy`
//! is the cloud: a computer's own ledger has none.

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use serde_json::Value;
use weir_instance::Version;
use weir_resident::check::{Fault, Fields, OwnCheck};

use super::events::{self, v1};
use super::map::HEAD;

/// The schema's shared types whose every value is public and can look like a
/// secret. A digest is none of them: it is `sha256:` and lowercase hex, which
/// weir's check takes in any field.
pub(super) const PUBLIC: [&str; 9] = [
    "credential",
    "host_key",
    "machine_key",
    "nonce",
    "passkey_key",
    "person_key",
    "root",
    "signature",
    "sshsig",
];

/// The text of each version of the ledger's schema.
pub(super) const SCHEMAS: [Version<'static>; 1] = [v1::SCHEMA];

/// Each public field, as its event's name and the field's JSON Pointer: those
/// that weir's reader of the ledger names, a head's checkpoint among them,
/// which the schema gives no type of its own, and each that the schema gives
/// a type of [`PUBLIC`].
static IDENTIFIERS: LazyLock<Vec<(&'static str, &'static str)>> = LazyLock::new(|| {
    let mut found: BTreeSet<(&'static str, &'static str)> =
        weir_ledger::fields().identifiers.iter().copied().collect();
    for version in &SCHEMAS {
        let shared = version.shared.map_or(Value::Null, parsed);
        for (event, text) in version.files {
            let named = format!("v{}.{event}", version.number);
            let Some(name) = events::NAMES.iter().find(|name| **name == named) else {
                continue;
            };
            let mut fields = BTreeSet::new();
            public(&parsed(text), &shared["$defs"], "", &mut fields);
            found.extend(fields.into_iter().map(|at| (*name, &*at.leak())));
        }
    }
    found.into_iter().collect()
});

/// What timber says of the fields of the ledger's events at its opening.
pub fn fields() -> Fields {
    Fields {
        identifiers: IDENTIFIERS.as_slice(),
        own: Some(Arc::new(NoCloud)),
        ..weir_ledger::fields()
    }
}

/// The check that refuses a store's head that the cloud wrote. Every other
/// form of `writtenBy` is the schema's check to refuse.
struct NoCloud;

impl OwnCheck for NoCloud {
    fn check(&self, name: &str, args: &Value) -> Result<(), Fault> {
        if name == HEAD && args["writtenBy"]["is"] == "cloud" {
            return Err(Fault {
                field: "/writtenBy/is",
                why: "names the cloud, and a computer's own ledger has none",
            });
        }
        Ok(())
    }
}

/// A file of the generated schema, which weir wrote as JSON.
fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("the generated schema is JSON")
}

/// Adds to `found` each field at or under `at`, whose schema is `schema`,
/// that has a type of [`PUBLIC`] among the shared types `types`.
fn public(schema: &Value, types: &Value, at: &str, found: &mut BTreeSet<String>) {
    if let Some(of) = schema["$ref"].as_str() {
        let of = of.rsplit('/').next().unwrap_or(of);
        if PUBLIC.contains(&of) {
            found.insert(at.to_string());
        } else {
            public(&types[of], types, at, found);
        }
    }
    for (name, field) in schema["properties"].as_object().into_iter().flatten() {
        let name = name.replace('~', "~0").replace('/', "~1");
        public(field, types, &format!("{at}/{name}"), found);
    }
    for each in ["items", "additionalProperties"] {
        if schema[each].is_object() {
            public(&schema[each], types, &format!("{at}/*"), found);
        }
    }
    for either in ["allOf", "anyOf", "oneOf"] {
        for one in schema[either].as_array().into_iter().flatten() {
            public(one, types, at, found);
        }
    }
}
