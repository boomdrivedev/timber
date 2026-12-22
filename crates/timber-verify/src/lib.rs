//! timber's check of a drive's export, and what the check needs and
//! nothing else: the export's form and its checks, the reading of the
//! trusted root, and the verify half of each signer that the root gives.
//! `timber verify --export` runs it natively, through timber-core, and the
//! page runs the same source built as WebAssembly to check each link of a
//! history as it opens (the-page-checks-each-link-of-a-history-as-it-opens).
//! It is a crate of its own, as Boom's judge is
//! (booms-judge-is-one-crate-that-the-page-runs-as-webassembly), because
//! timber-core takes git and the binary takes a runtime and a cloud SDK,
//! none of which builds for WebAssembly, and a second checker in the
//! page's own language would be a copy that drifts.

pub mod check;
pub mod checking;
pub mod crypto;
// timber's store's events, as `weir schema gen
// "$TIMBER_PUBLISHED_SCHEMAS/stores/timber" --rust
// crates/timber-verify/src/events` writes them, here as in Boom's judge so
// that the store writes and the check reads each event by the one
// definition (weir-generates-timbers-store-events-into-the-check-of-a-drives-export).
// cli:schema-generated checks them byte for byte, so neither rustfmt nor a
// person edits them.
#[rustfmt::skip]
pub mod events;
pub mod export;
pub mod followed;
pub mod index;
pub mod landed;
pub mod module;
pub mod policy;
pub mod profiles;
pub mod provenance;
pub mod reports;
pub mod soak;
pub mod told;
pub mod trust;
#[cfg(target_arch = "wasm32")]
mod wasm;
