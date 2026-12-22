//! The keys of the host's ledgers.

pub mod account;

use timber_seams::{Digest, Seam, SeamError, Source};

/// The source of an answer that no one ledger gives.
pub const LEDGERS: &str = "ledgers";

/// The domain `domain` held by no ledger of this host, with why: unreadable
/// naming it, and never an absence or a ledger that holds no key.
pub fn unheld(domain: &Digest, why: impl Into<String>) -> SeamError {
    SeamError::unreadable(
        &Source::new(Seam::Domain, LEDGERS),
        format!("the ledger of the domain {domain}"),
        Some(why.into()),
    )
}

#[cfg(test)]
pub(crate) mod stand_in;
