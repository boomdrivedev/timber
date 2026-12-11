//! The mark a root the repository left holds, naming the root its
//! history moved to: one name of the repository's own spaces, at bytes
//! saying where (each-repository-keeps-its-own-root-in-the-store).

use serde::{Deserialize, Serialize};

use crate::{canonical, Name, RepositoryName};

/// What the mark's name is: no version's name, which is a prefix and a
/// version; no channel's, under `channel/`; no cache entry's, under
/// `cache/`; and no artifact's, under `artifact/`
/// (a-channels-store-name-is-made-by-the-seams-one-function).
const MOVED: &str = "moved";

/// The name of the mark in a root the repository left, `moved`, the one
/// function that makes it. No version's name can be it, since a version's
/// is a component's prefix then a semantic version, and none of a
/// channel's, a cache entry's or an artifact's, each under its own space,
/// `channel/`, `cache/` or `artifact/`
/// (a-channels-store-name-is-made-by-the-seams-one-function).
pub fn moved_name() -> Name {
    Name::new(MOVED)
}

/// What the mark says: the root the repository's history moved to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedTo {
    pub to: RepositoryName,
}

/// The mark's bytes as written: the root moved to, `<owner>/<name>`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    moved_to: String,
}

impl MovedTo {
    /// The mark's bytes, the canonical JSON `{"moved_to":"<owner>/<name>"}`
    /// of the root moved to, lowercased, as a store spells a root.
    pub fn to_bytes(&self) -> Vec<u8> {
        canonical(&Mark {
            moved_to: self.to.lowercased().to_string(),
        })
    }

    /// The mark `bytes` hold, or `None` where they are no mark: not that
    /// JSON, or a root that is not an owner and a name.
    pub fn of_bytes(bytes: &[u8]) -> Option<MovedTo> {
        let mark: Mark = serde_json::from_slice(bytes).ok()?;
        let (owner, name) = mark.moved_to.split_once('/')?;
        if owner.is_empty() || name.is_empty() || name.contains('/') {
            return None;
        }
        Some(MovedTo {
            to: RepositoryName {
                owner: owner.into(),
                name: name.into(),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// A mark's bytes are `{"moved_to":"<owner>/<name>"}`, the root
        /// lowercased, and read back to that root, whatever case the
        /// remote spells it in
        /// (each-repository-keeps-its-own-root-in-the-store).
        #[test]
        fn a_marks_bytes_name_the_root_lowercased_and_read_back(
            owner in "[A-Za-z][A-Za-z0-9-]{0,7}",
            name in "[A-Za-z][A-Za-z0-9.-]{0,7}",
        ) {
            let to = RepositoryName { owner, name };
            let bytes = MovedTo { to: to.clone() }.to_bytes();
            let lower = to.lowercased();
            prop_assert_eq!(
                String::from_utf8(bytes.clone()).unwrap(),
                format!(r#"{{"moved_to":"{}/{}"}}"#, lower.owner, lower.name)
            );
            prop_assert_eq!(MovedTo::of_bytes(&bytes), Some(MovedTo { to: lower }));
        }
    }

    #[test]
    fn bytes_that_are_no_mark_read_as_none() {
        for bytes in [
            &b""[..],
            b"moved",
            b"{}",
            br#"{"moved_to":"acme"}"#,
            br#"{"moved_to":"/site"}"#,
            br#"{"moved_to":"acme/"}"#,
            br#"{"moved_to":"acme/site/web"}"#,
            br#"{"moved_to":7}"#,
            br#"{"moved_to":"acme/site","by":"x"}"#,
        ] {
            assert_eq!(
                MovedTo::of_bytes(bytes),
                None,
                "{}",
                String::from_utf8_lossy(bytes)
            );
        }
    }
}
