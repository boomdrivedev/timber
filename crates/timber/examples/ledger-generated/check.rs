//! The one decision of whether the trust domain's ledger's generated
//! events are fresh: they are what weir's generator writes from the
//! pinned published set's `stores/ledger/` now
//! (each-stores-events-have-one-schema-and-one-generator,
//! each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
//! The task `cli:ledger-generated` makes it through
//! `examples/ledger-generated.rs`, and the profile's unit test through
//! this file.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use weir_schema::{check, Form, Outputs};

/// The variable the shell names the pinned published set's folder in.
pub const PUBLISHED: &str = "TIMBER_PUBLISHED_SCHEMAS";

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder weir writes the ledger's events into:
/// `src/profiles/domain/events/`.
pub fn generated() -> PathBuf {
    crate_dir().join("src/profiles/domain/events")
}

/// The ledger's schema, `stores/ledger/` of the published set the shell
/// pins and names in [`PUBLISHED`]; an error naming the variable where it
/// is unset.
pub fn schema() -> Result<PathBuf, String> {
    schema_in(std::env::var_os(PUBLISHED))
}

/// The ledger's schema, `stores/ledger/` of the published set `set`, the
/// value of [`PUBLISHED`]; an error naming the variable where it is unset
/// or empty.
pub fn schema_in(set: Option<OsString>) -> Result<PathBuf, String> {
    match set {
        Some(set) if !set.is_empty() => Ok(PathBuf::from(set).join("stores/ledger")),
        _ => Err(format!(
            "{PUBLISHED} is unset: run in the devenv shell, which names the published set it pins"
        )),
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
