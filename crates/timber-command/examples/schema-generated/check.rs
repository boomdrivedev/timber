//! The one decision of whether timber's generated events are fresh: they
//! are what weir's generator writes now from timber's store in the
//! published schema set that the shell pins, `stores/timber` of the folder
//! `TIMBER_PUBLISHED_SCHEMAS` names
//! (each-stores-events-have-one-schema-and-one-generator,
//! each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published). The
//! task `command:schema-generated` makes it through
//! `examples/schema-generated.rs`, and the drive profile's unit test
//! through this file.

use std::path::{Path, PathBuf};

use weir_schema::{check, Form, Outputs};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder weir writes timber's events into, in the crate of the check
/// of a drive's export, which reads them as the store writes them:
/// `crates/timber-verify/src/events/`.
pub fn generated() -> PathBuf {
    crate_dir().join("../timber-verify/src/events")
}

/// The variable that names the published schema sets' folder, the pinned
/// copy in the Nix store that the shell sets.
pub const PUBLISHED: &str = "TIMBER_PUBLISHED_SCHEMAS";

/// The store's schema: `stores/timber` of the published schema set the
/// shell pins. Outside the shell no variable names it, and the panic names
/// the variable.
pub fn schema() -> PathBuf {
    match std::env::var_os(PUBLISHED) {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder).join("stores/timber"),
        _ => panic!(
            "{PUBLISHED} names no folder: run this in timber's shell, which pins the published \
             schema sets (devenv.yaml's input schemas)"
        ),
    }
}

/// Each file of the folder `rust` that differs from what weir writes from
/// `schema`, is missing, or names no version, by its path, with how. weir
/// writes the Rust in memory and compares, so the check writes nothing and
/// needs no network, no `weir` binary and no Node. It is an error where
/// weir cannot read or refuses the schema.
pub fn differences(schema: &Path, rust: &Path) -> Result<Vec<String>, String> {
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    };
    check(schema, &outputs)
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}
