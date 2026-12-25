//! A version's issues: the keys, such as `SHOP-142`, in the messages of the
//! commits that its notes were rendered from
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). An apply reads
//! them once and hands them to its target and to each tool with the version
//! (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
//! timber asks no tracker which projects it has, so a text such as `UTF-8`
//! has the form of a key and is one here.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;
use timber_seams::{ComponentName, IssueKey, SeamError, SeamResult, Seams, Source};

use crate::check::Located;
use crate::notes::{self, Noted};
use crate::{History, LOCAL};

/// A key's form, whatever stands beside it.
static KEY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("[A-Z][A-Z0-9_]+-[1-9][0-9]*").expect("a key's form"));

/// The keys that `text` names, each once and in order. A key stands alone:
/// no letter, digit or `_` is beside it, and no `-` with a digit follows it,
/// so `CVE-2025-1234` names none.
pub fn named_in(text: &str) -> BTreeSet<IssueKey> {
    let of_a_word = |c: char| c.is_alphanumeric() || c == '_';
    KEY.find_iter(text)
        .filter(|key| {
            let mut after = text[key.end()..].chars();
            let ends = match after.next() {
                Some('-') => !after.next().is_some_and(|c| c.is_ascii_digit()),
                next => !next.is_some_and(of_a_word),
            };
            ends && !text[..key.start()].ends_with(of_a_word)
        })
        .filter_map(|key| key.as_str().parse().ok())
        .collect()
}

/// The issues of the version `located`, tagged `tag`: the keys in the
/// messages of the commits that its publish recorded, or, where no record
/// names them, of those that its notes are derived from again. Unreadable
/// naming the first commit that the history lacks, as in a shallow clone,
/// which is not that the version has no issue
/// (absent-refused-and-unreadable-are-three-answers).
pub(crate) fn of(
    seams: &Seams,
    history: &History,
    located: &Located<'_>,
    component: &ComponentName,
    tag: &str,
) -> SeamResult<Vec<IssueKey>> {
    let derived: Noted;
    let noted = match &located.stored.notes {
        Some(noted) => noted,
        None => {
            // Each key that this policy is read without is one of the
            // judging revision, which the apply names already.
            let mut unknown_keys = Vec::new();
            derived = notes::noted(
                seams,
                history,
                &located.landed,
                component,
                tag,
                &mut unknown_keys,
            )?;
            &derived
        }
    };
    let mut issues = BTreeSet::new();
    for revision in &noted.commits {
        let message = history.message(revision).map_err(|not| match not {
            SeamError::Absent(_) => SeamError::unreadable(
                &Source::history(LOCAL),
                format!("the issues of {component} {}", located.version),
                Some(format!("the history holds no commit {revision}")),
            ),
            not => not,
        })?;
        issues.extend(named_in(&message));
    }
    Ok(issues.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(text: &str) -> Vec<String> {
        named_in(text).iter().map(IssueKey::to_string).collect()
    }

    #[test]
    fn text_that_holds_a_key_gives_it() {
        for text in [
            "SHOP-142",
            "SHOP-142:",
            "[SHOP-142]",
            "fix-SHOP-142",
            "Merge branch 'feature/SHOP-142-pay-by-card'",
            "feat: pay by card (SHOP-142)\n",
            "done in SHOP-142.",
            "SHOP-142-",
        ] {
            assert_eq!(named(text), ["SHOP-142"], "{text}");
        }
        assert_eq!(named("A2_B-7 and UTF-8"), ["A2_B-7", "UTF-8"]);
    }

    #[test]
    fn text_that_holds_none_gives_none() {
        for text in [
            "",
            "shop-142",
            "SHOP-0142",
            "SHOP-0",
            "X-1",
            "CVE-2025-1234",
            "SHOP-142a",
            "SHOP-142_",
            "SHOP-142\u{e9}",
            "aSHOP-142",
            "_SHOP-142",
            "1SHOP-142",
            "\u{e9}SHOP-142",
            "SHOP -142",
        ] {
            assert_eq!(named(text), [""; 0], "{text}");
        }
    }

    #[test]
    fn text_that_names_several_gives_each_once_and_in_order() {
        let text = "fix: a total\n\nRefs: SHOP-142, WEB-3, SHOP-9, SHOP-142\nAPI-200-SHOP-9";
        assert_eq!(named(text), ["API-200", "SHOP-9", "SHOP-142", "WEB-3"]);
    }
}
