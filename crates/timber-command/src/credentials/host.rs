//! A host's names for an installation's store and its token: the entry of
//! SecretSpec's own file, and the name weir's store keeps the token under,
//! which `timber init` writes and an apply reads.

use sha2::{Digest, Sha256};

/// weir's tool name for each secret that timber keeps there.
pub const TOOL: &str = "timber";

/// The entry of SecretSpec's own file that names the store of
/// `installation` of `component`.
pub fn entry(component: &str, installation: &str) -> String {
    format!("{component}-{installation}")
}

/// The name of the token of the store that `entry` names, in weir's
/// store: `store-` and the first 26 hexadecimal digits of the entry's
/// SHA-256, since weir takes 32 lowercase letters, digits and hyphens and
/// an entry may be longer or hold another character.
pub fn token_name(entry: &str) -> String {
    let digest: String = Sha256::digest(entry.as_bytes())
        .iter()
        .take(13)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("store-{digest}")
}
