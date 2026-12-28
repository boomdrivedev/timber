//! What caused a version and the way each cause came: a component's
//! opaque mark, the causes an index names, and the two trailers of a
//! bump's commit, with the one function that writes them and the one that
//! reads them (each-version-carries-the-path-of-what-caused-it,
//! a-rule-two-tools-apply-has-one-owner). It is read as `cause::Cause`,
//! since [`crate::Cause`] is what caused a channel's move.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Digest, Name, RepositoryName, Version};

/// A component's mark: 32 lowercase hexadecimal digits that say nothing
/// of the component or its repository
/// (each-version-carries-the-path-of-what-caused-it).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Mark(String);

impl Mark {
    /// The digits a mark holds.
    const DIGITS: usize = 32;

    /// The mark `text` writes, or refused naming the text.
    pub fn parse(text: &str) -> Result<Mark, BadCause> {
        if text.len() == Mark::DIGITS && lowercase_hex(text) {
            Ok(Mark(text.to_string()))
        } else {
            Err(BadCause::Mark(text.to_string()))
        }
    }

    /// The mark whose digits write `bytes`, as its maker's random source
    /// gave them.
    pub fn of(bytes: [u8; 16]) -> Mark {
        Mark(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn lowercase_hex(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl TryFrom<String> for Mark {
    type Error = BadCause;

    fn try_from(text: String) -> Result<Mark, BadCause> {
        Mark::parse(&text)
    }
}

impl From<Mark> for String {
    fn from(mark: Mark) -> String {
        mark.0
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A version that brought something new, and the marks of the components
/// it came through in their order, the first its maker's own; never an
/// empty path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawCause")]
pub struct Cause {
    path: Vec<Mark>,
    version: Version,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCause {
    path: Vec<Mark>,
    version: Version,
}

impl TryFrom<RawCause> for Cause {
    type Error = BadCause;

    fn try_from(raw: RawCause) -> Result<Cause, BadCause> {
        Cause::new(raw.version, raw.path)
    }
}

impl Cause {
    /// `version` with the path it came by, or refused where the version
    /// or the path is empty.
    pub fn new(version: Version, path: Vec<Mark>) -> Result<Cause, BadCause> {
        if version.as_str().is_empty() {
            return Err(BadCause::NoVersion);
        }
        if path.is_empty() {
            return Err(BadCause::NoPath(version));
        }
        Ok(Cause { path, version })
    }

    pub fn version(&self) -> &Version {
        &self.version
    }

    pub fn path(&self) -> &[Mark] {
        &self.path
    }

    /// The mark of the component that made the version.
    pub fn maker(&self) -> &Mark {
        &self.path[0]
    }

    /// What one cause is known by: its maker's mark and its version.
    pub fn key(&self) -> (&Mark, &Version) {
        (self.maker(), &self.version)
    }
}

/// A mark or a cause that cannot be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BadCause {
    /// A text that is no mark.
    Mark(String),
    /// A cause that names no version.
    NoVersion,
    /// A cause whose path holds no mark.
    NoPath(Version),
}

impl fmt::Display for BadCause {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BadCause::Mark(text) => write!(
                f,
                "\"{text}\" is no mark, which is {} lowercase hexadecimal digits",
                Mark::DIGITS
            ),
            BadCause::NoVersion => f.write_str("a cause names no version"),
            BadCause::NoPath(version) => write!(f, "the path of the cause {version} is empty"),
        }
    }
}

impl std::error::Error for BadCause {}

/// The trailer that names one version a commit moved a pin to.
pub const TAKES: &str = "Timber-Takes";

/// The trailer that names the tree a bump made.
pub const TREE: &str = "Timber-Tree";

/// One version a bump moved a pin to: the registry and root it was read
/// in, its repository, its name in the store, its index's digest, and the
/// version the pin left.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Takes {
    /// `<registry>/<root>`.
    pub registry: String,
    pub repository: RepositoryName,
    pub name: Name,
    pub index: Digest,
    pub after: Version,
}

impl Takes {
    /// The version a trailer's value names; none where a part is missing,
    /// empty or of another form.
    fn parse(value: &str) -> Option<Takes> {
        let parts: Vec<&str> = value.split_whitespace().collect();
        let [registry, repository, name, index, "after", after] = parts[..] else {
            return None;
        };
        let (host, root) = registry.split_once('/')?;
        let (owner, repository) = repository.split_once('/')?;
        if [host, root, owner, repository].contains(&"") || repository.contains('/') {
            return None;
        }
        Some(Takes {
            registry: registry.to_string(),
            repository: RepositoryName {
                owner: owner.to_string(),
                name: repository.to_string(),
            },
            name: Name::new(name),
            index: Digest::parse(index).ok()?,
            after: Version::new(after),
        })
    }
}

impl fmt::Display for Takes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {} {} after {}",
            self.registry, self.repository, self.name, self.index, self.after
        )
    }
}

/// What a bump's commit says of itself: each version it moved a pin to,
/// and the id of the tree it made. A commit whose own tree is another one
/// holds more than its bump.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bump {
    pub takes: Vec<Takes>,
    pub tree: String,
}

impl Bump {
    /// The trailers that say this bump, one to a line, for the last
    /// paragraph of its commit's message.
    pub fn trailers(&self) -> String {
        let mut written = String::new();
        for takes in &self.takes {
            written.push_str(&format!("{TAKES}: {takes}\n"));
        }
        written.push_str(&format!("{TREE}: {}\n", self.tree));
        written
    }

    /// The bump a commit's `message` says, read from its trailers; none
    /// where it names no version taken, where one it names is of another
    /// form, or where it names no tree, more than one or one that is no
    /// git id.
    pub fn of_message(message: &str) -> Option<Bump> {
        let mut takes = Vec::new();
        let mut trees = Vec::new();
        for (key, value) in trailers(message) {
            if key.eq_ignore_ascii_case(TAKES) {
                takes.push(Takes::parse(&value)?);
            } else if key.eq_ignore_ascii_case(TREE) {
                trees.push(value);
            }
        }
        let [tree] = &trees[..] else { return None };
        if takes.is_empty() || !matches!(tree.len(), 40 | 64) || !lowercase_hex(tree) {
            return None;
        }
        Some(Bump {
            takes,
            tree: tree.clone(),
        })
    }
}

/// The prefixes git itself writes trailers with, one of which lets a
/// paragraph hold lines that are none.
const GITS_OWN: [&str; 2] = ["Signed-off-by: ", "(cherry picked from commit "];

/// The key and value of a trailer's line; none for any other line.
fn trailer(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    let key = key.trim_end_matches([' ', '\t']);
    let named = !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    named.then(|| (key, value.trim()))
}

/// The trailers of `message` as `git interpret-trailers --no-divider`
/// reads them: the lines of its last paragraph, never its first, where
/// each line is a trailer or carries one on, or where git wrote one of
/// them and a quarter of the lines are trailers.
fn trailers(message: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = message
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect();
    let blank = |line: &&str| line.trim().is_empty();
    let Some(last) = lines.iter().rposition(|line| !blank(line)) else {
        return Vec::new();
    };
    let Some(before) = lines[..last].iter().rposition(blank) else {
        return Vec::new();
    };
    if lines[..before].iter().all(blank) {
        return Vec::new();
    }

    let mut read: Vec<(String, String)> = Vec::new();
    let (mut held, mut others, mut gits) = (0, 0, false);
    // Whether the line before is a trailer, which an indented line after
    // it carries on.
    let mut open = false;
    for line in &lines[before + 1..=last] {
        let own = GITS_OWN.iter().any(|prefix| line.starts_with(prefix));
        gits |= own;
        if line.starts_with([' ', '\t']) {
            match read.last_mut().filter(|_| open) {
                Some((_, value)) => {
                    value.push(' ');
                    value.push_str(line.trim());
                }
                None => others += 1,
            }
        } else if let Some((key, value)) = trailer(line) {
            read.push((key.to_string(), value.to_string()));
            (held, open) = (held + 1, true);
        } else {
            if own {
                held += 1;
            } else {
                others += 1;
            }
            open = false;
        }
    }
    if others == 0 || (gits && held * 3 >= others) {
        read
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::arbitrary;

    #[test]
    fn a_mark_is_thirty_two_lowercase_hex_digits_or_refused() {
        let mark = Mark::of([0x0f; 16]);
        assert_eq!(mark.as_str(), "0f".repeat(16));
        assert_eq!(Mark::parse(mark.as_str()), Ok(mark.clone()));
        crate::round_trip(mark);
        for bad in [
            String::new(),
            "0f".repeat(15),
            "0f".repeat(17),
            "0F".repeat(16),
            "0g".repeat(16),
            format!(" {}", "0".repeat(31)),
        ] {
            assert_eq!(Mark::parse(&bad), Err(BadCause::Mark(bad.clone())));
            let read = serde_json::from_value::<Mark>(serde_json::json!(bad));
            assert!(read.unwrap_err().to_string().contains(&bad), "{bad}");
        }
    }

    proptest! {
        /// A bump of two versions, its trailers written beneath any
        /// message and beside another's, reads back as it was
        /// (each-version-carries-the-path-of-what-caused-it).
        #[test]
        fn a_bumps_trailers_read_back(
            first in arbitrary::takes(),
            second in arbitrary::takes(),
            tree in "[0-9a-f]{40}",
            body in "[a-z ]{0,20}",
            signed in any::<bool>(),
        ) {
            let bump = Bump { takes: vec![first, second], tree };
            let signed = if signed { "Signed-off-by: A. Uthor <a@example.com>\n" } else { "" };
            let message = format!("chore(deps): tool\n\n{body}\n\n{}{signed}", bump.trailers());
            prop_assert_eq!(Bump::of_message(&message), Some(bump), "{}", message);
        }
    }

    #[test]
    fn a_message_with_a_malformed_trailer_is_no_bump() {
        let index = Digest::of(b"an index");
        let takes = |rest: &str| {
            format!("{TAKES}: registry.example.com/acme acme/tools lint:lint-v0.4.0 {rest}\n")
        };
        let whole = takes(&format!("{index} after 0.1.0"));
        let tree = format!("{TREE}: {}\n", "9c".repeat(20));
        let message = |trailers: &str| format!("chore(deps): lint 0.4.0\n\n{trailers}");
        assert!(Bump::of_message(&message(&format!("{whole}{tree}"))).is_some());
        for (case, bad) in [
            ("no digest", message(&(takes("after 0.1.0") + &tree))),
            ("no version left", message(&(takes(index.as_str()) + &tree))),
            ("no tree", message(&whole)),
            ("two trees", message(&format!("{whole}{tree}{tree}"))),
            ("no version taken", message(&tree)),
            (
                "a tree that is no id",
                message(&format!("{whole}{TREE}: HEAD\n")),
            ),
            (
                "one of two versions malformed",
                message(&format!("{whole}{}{tree}", takes("after 0.1.0"))),
            ),
            (
                "trailers above the last paragraph",
                message(&format!("{whole}{tree}\nMore words.\n")),
            ),
            ("trailers in the first paragraph", format!("{whole}{tree}")),
        ] {
            assert_eq!(Bump::of_message(&bad), None, "{case}: {bad}");
        }
    }
}
