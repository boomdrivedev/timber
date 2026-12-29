//! timber's checks that need nothing but what they are given, and what
//! they need and nothing else.
//!
//! - The check of a drive's export ([`export`]): its form and its checks,
//!   and the reading of the trusted root ([`trust`]). The hash tree of a
//!   store's log and the reading of its heads are weir's crate
//!   `weir-tree`'s. `timber verify
//!   --export` runs it natively, through timber-core, and the page runs the
//!   same source built as WebAssembly to check each link of a history as it
//!   opens (the-page-checks-each-link-of-a-history-as-it-opens).
//! - The check of a move ([`check`]), over a view of the records
//!   ([`checking`]) that timber-core gathers from the publisher's store and
//!   drive store, and [`followed`] from signed records alone
//!   (a-follower-counts-a-followed-move-only-where-the-publishers-check-would).
//! - How each check that a channel requires of a version stands
//!   ([`checks`]), which the check of a move and `timber status` ask
//!   (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
//! - The policy file's reading ([`policy`]), from its text and each root
//!   file's bytes at one revision, whoever holds them.
//! - The verify half of each signer ([`profiles`]).
//!
//! It is a crate of its own, as Boom's judge is
//! (booms-judge-is-one-crate-that-the-page-runs-as-webassembly), because
//! timber-core takes git and the binary takes a runtime and a cloud SDK,
//! none of which builds for WebAssembly, and a second checker in the
//! page's own language would be a copy that drifts.

pub mod check;
pub mod checking;
pub mod checks;
pub mod crypto;
pub mod entries;
// timber's store's events, as `weir schema gen
// "$TIMBER_PUBLISHED_SCHEMAS/stores/timber" --rust
// crates/timber-verify/src/events` writes them, here as in Boom's judge so
// that the store writes and the check reads each event by the one
// definition (weir-generates-timbers-store-events-into-the-check-of-a-drives-export).
// command:test checks them byte for byte, so neither rustfmt nor a
// person edits them.
#[rustfmt::skip]
pub mod events;
pub mod export;
pub mod followed;
pub mod index;
pub mod landed;
pub mod module;
pub mod names;
pub mod policy;
pub mod profiles;
pub mod proof;
pub mod provenance;
pub mod reports;
pub mod run;
pub mod soak;
pub mod told;
pub mod trust;
#[cfg(target_arch = "wasm32")]
mod wasm;
pub mod written;
