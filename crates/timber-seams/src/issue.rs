//! The key of an issue of a tracker, as a commit's message names it and a
//! version carries it
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// The key of one issue, in Jira's form, such as `SHOP-142`: its project's
/// key, an uppercase letter and one or more uppercase letters, digits or
/// `_`; a `-`; and a number that begins with no zero. Ordered by project,
/// then by number, however many digits it has.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct IssueKey {
    project: String,
    /// The number's digits, so one of any length is held as written.
    number: String,
}

impl IssueKey {
    /// The key of the project, such as `SHOP`.
    pub fn project(&self) -> &str {
        &self.project
    }

    /// Whether `text` has the form of a project's key.
    pub fn is_project(text: &str) -> bool {
        let mut chars = text.chars();
        chars.next().is_some_and(|c| c.is_ascii_uppercase())
            && text.len() > 1
            && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    }
}

/// A text that is no issue's key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoIssueKey(pub String);

impl fmt::Display for NoIssueKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is no issue's key, such as SHOP-142", self.0)
    }
}

impl std::error::Error for NoIssueKey {}

impl FromStr for IssueKey {
    type Err = NoIssueKey;

    fn from_str(text: &str) -> Result<IssueKey, NoIssueKey> {
        text.split_once('-')
            .filter(|(project, number)| {
                IssueKey::is_project(project)
                    && !number.is_empty()
                    && !number.starts_with('0')
                    && number.bytes().all(|b| b.is_ascii_digit())
            })
            .map(|(project, number)| IssueKey {
                project: project.into(),
                number: number.into(),
            })
            .ok_or_else(|| NoIssueKey(text.into()))
    }
}

impl TryFrom<String> for IssueKey {
    type Error = NoIssueKey;

    fn try_from(text: String) -> Result<IssueKey, NoIssueKey> {
        text.parse()
    }
}

impl From<IssueKey> for String {
    fn from(key: IssueKey) -> String {
        key.to_string()
    }
}

impl fmt::Display for IssueKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.project, self.number)
    }
}

impl Ord for IssueKey {
    fn cmp(&self, other: &IssueKey) -> Ordering {
        // No number begins with a zero, so the longer one is the greater.
        let by = |key: &IssueKey| (key.project.clone(), key.number.len(), key.number.clone());
        by(self).cmp(&by(other))
    }
}

impl PartialOrd for IssueKey {
    fn partial_cmp(&self, other: &IssueKey) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;
    use crate::{arbitrary, round_trip, Digest, Seam, SeamError, Source, Verified, Version};

    fn key(text: &str) -> IssueKey {
        text.parse().unwrap()
    }

    proptest! {
        #[test]
        fn issue_key_reads_back_from_its_text_and_its_json(key in arbitrary::issue_key()) {
            prop_assert_eq!(key.to_string().parse(), Ok(key.clone()));
            round_trip(key);
        }

        #[test]
        fn issue_key_of_a_verified_version_reads_back_from_its_json(
            issues in prop::result::maybe_ok(
                prop::collection::vec(arbitrary::issue_key(), 0..3),
                arbitrary::not(),
            ),
        ) {
            round_trip(verified().with_issues(issues));
        }
    }

    fn verified() -> Verified {
        Verified::new(
            Digest::of(b"index"),
            Version::new("1.2.0"),
            "v1.2.0",
            Source::new(Seam::Store, "fake"),
        )
    }

    #[test]
    fn issue_key_in_another_form_is_refused() {
        for text in [
            "",
            "SHOP",
            "SHOP-",
            "-1",
            "X-1",
            "shop-142",
            "Shop-142",
            "SHOP-0",
            "SHOP-0142",
            "SHOP-142a",
            "SHOP-1-2",
            "1SHOP-1",
            "_SHOP-1",
            "SHÖP-1",
            " SHOP-1",
            "SHOP-+1",
        ] {
            assert_eq!(text.parse::<IssueKey>(), Err(NoIssueKey(text.into())));
            assert!(serde_json::from_value::<IssueKey>(json!(text)).is_err());
        }
        assert_eq!(key("A2_B-7").project(), "A2_B");
    }

    #[test]
    fn issue_key_is_ordered_by_project_and_then_by_number() {
        let long = "SHOP-99999999999999999999999";
        let mut keys = [long, "SHOP-142", "WEB-3", "SHOP-9", "API-200"].map(key);
        keys.sort();
        assert_eq!(
            keys.map(|k| k.to_string()),
            ["API-200", "SHOP-9", "SHOP-142", long, "WEB-3"]
        );
    }

    /// A version made without issues holds none, and is written as it was
    /// before a version held any.
    #[test]
    fn issue_key_none_where_a_version_is_made_without_them() {
        assert_eq!(verified().issues(), Ok(&[][..]));
        assert_eq!(json!(verified()).get("issues"), None);
        let keys = vec![key("SHOP-9"), key("SHOP-142")];
        let with = verified().with_issues(Ok(keys.clone()));
        assert_eq!(with.issues(), Ok(&keys[..]));
        let not = SeamError::unreadable(&Source::history("local"), "commit c1", None);
        let unread = verified().with_issues(Err(not.clone()));
        assert_eq!(unread.issues(), Err(not));
    }
}
