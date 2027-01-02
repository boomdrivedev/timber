//! The seams of timber: exactly eight, one trait each
//! (each-seam-is-reached-through-one-interface).
//!
//! | seam | trait | claims |
//! |---|---|---|
//! | the store | [`Store`] | |
//! | the build | [`Build`] | a-host-pushes-only-the-cache-entries-of-its-own-tasks |
//! | the landing | [`Landing`] | |
//! | the signer | [`Signer`] | a-lapsed-signers-signature-is-made-and-expired |
//! | the policy | [`Policy`] | a-version-belongs-to-a-declared-component, a-channel-is-its-component-and-its-name |
//! | a projection | [`Projection`] | sync-renders-each-ecosystems-own-layout-under-the-policy, the-core-closes-a-layout-through-the-projection-and-the-store |
//! | a target | [`Target`] | |
//! | the drive store | [`DriveStore`] | |
//!
//! Beside them, the trust domain's ledger is one interface of its own,
//! [`domain::Ledger`], holding `entries` and `append`, declared as the
//! module [`domain`] and not re-exported here
//! (each-account-has-one-ledger-of-its-keys-and-its-stores-heads).
//!
//! The keys of the ledgers that the host holds, its own and its copy of
//! each account's, are another, [`keys::LedgerKeys`], holding `holder` and
//! `standing`, declared as the module [`keys`]
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! The core is handed them as one [`Seams`]
//! (the-host-binds-its-seams-in-one-file). A profile implements one of
//! these traits and nothing of the core, and the core reaches every seam
//! through these traits alone, so the types that cross a seam are defined
//! here and nowhere else, each readable by a program.
//!
//! Every operation answers a [`SeamResult`]: what was asked, or [`SeamError`],
//! which is absent, refused or unreadable, naming the seam and profile
//! that answered and carrying the source's own words verbatim where it
//! gave any (absent-refused-and-unreadable-are-three-answers). No
//! operation answers an error of any other kind, an empty value for a
//! failed read, or unknown.

/// A type for one kind of name, such as a revision's, a branch's or a
/// signer's, held as its text.
macro_rules! text {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(
            Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(text: impl Into<String>) -> Self {
                $name(text.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

pub mod address;
pub mod artifact;
pub mod bind;
pub mod build;
pub mod catalogue;
pub mod cause;
pub mod claim;
pub mod credential;
pub mod declarations;
pub mod digest;
pub mod domain;
pub mod drive_store;
pub mod envelope;
pub mod error;
pub mod executor;
pub mod issue;
pub mod kept;
pub mod keys;
pub mod landing;
pub mod merge;
pub mod misnamed;
pub mod moment;
pub mod naming;
pub mod once;
pub mod policy;
pub mod printed;
pub mod projection;
pub mod proof;
pub mod read_keys;
pub mod root;
pub mod runs;
pub mod secrets;
pub mod shared;
pub mod signer;
pub mod standing;
pub mod store;
pub mod taken;
pub mod target;
pub mod tool;

pub use address::*;
pub use artifact::*;
pub use bind::*;
pub use build::*;
pub use cause::{Bump, Mark, Takes};
pub use claim::*;
pub use credential::*;
pub use declarations::*;
pub use digest::*;
pub use drive_store::*;
pub use envelope::*;
pub use error::*;
pub use executor::*;
pub use issue::*;
pub use kept::*;
pub use landing::*;
pub use merge::*;
pub use misnamed::*;
pub use naming::{NamedRepository, Origin};
pub use policy::*;
pub use printed::{moves_text, printable, without_secrets};
pub use projection::*;
pub use proof::Proof;
pub use read_keys::*;
pub use root::*;
pub use runs::*;
pub use secrets::*;
pub use shared::*;
pub use signer::*;
pub use standing::*;
pub use store::*;
pub use taken::*;
pub use target::*;
pub use tool::*;

/// A value written in its machine-readable form and read back is the same
/// value.
#[cfg(test)]
pub(crate) fn round_trip<T>(value: T)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(serde_json::from_str::<T>(&json).unwrap(), value, "{json}");
}

#[cfg(test)]
mod arbitrary;
