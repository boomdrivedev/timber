//! One group per seam, each over a rig a caller supplies, the trust
//! domain ledger's, the keys', the binding's, the host's bindings file's, and the
//! maker of targets from definitions'.

pub mod adapters;
pub mod binding;
pub mod build;
pub mod domain;
pub mod drive_store;
pub mod host;
pub mod keys;
pub mod landing;
pub mod policy;
pub mod projection;
pub mod signer;
pub mod store;
pub mod target;

use std::fmt::Debug;
use std::time::{SystemTime, UNIX_EPOCH};

use timber_seams::{Seam, SeamError, SeamResult};

/// The host's clock, in seconds since the Unix epoch: a rig's moment
/// where its profile keeps no clock of its own.
pub fn host_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// That `asked` answered unreadable, from `seam`, carrying `words`
/// unchanged (absent-refused-and-unreadable-are-three-answers).
pub(crate) fn unreadable<T: Debug>(answer: SeamResult<T>, seam: Seam, words: &str, asked: &str) {
    match answer {
        Err(SeamError::Unreadable(u)) => {
            assert_eq!(u.source.seam, seam, "{asked} answered {u:?}");
            assert_eq!(
                u.said.as_deref(),
                Some(words),
                "{asked} did not carry the {seam}'s words unchanged: {u:?}"
            );
        }
        other => panic!("{asked} of a {seam} that cannot be reached answered {other:?}"),
    }
}

/// That `asked` answered absent, from `seam`, and named `what`.
pub(crate) fn absent<T: Debug>(answer: SeamResult<T>, seam: Seam, what: &str, asked: &str) {
    match answer {
        Err(SeamError::Absent(a)) => {
            assert_eq!(a.source.seam, seam, "{asked} answered {a:?}");
            assert!(
                a.what.contains(what),
                "{asked} answered {a:?}, naming no {what}"
            );
        }
        other => panic!("{asked} answered {other:?}, not absent"),
    }
}
