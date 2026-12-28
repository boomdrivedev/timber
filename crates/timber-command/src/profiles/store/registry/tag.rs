//! A name as a tag: every byte of the name's UTF-8 in `[A-Za-z0-9.-]`
//! kept, every other byte, `_` among them, written `_` and two lower-case
//! hex digits, and a leading `.` or `-` written the same way, so one name
//! is one tag and a version's name reads as itself; and a name as one
//! path component of a repository, as the distribution protocol allows,
//! lowercased.

use timber_seams::{Name, ALGORITHM};

/// The longest tag the distribution specification allows.
const LONGEST: usize = 128;

/// The longest repository path, host included, the distribution
/// specification lets a client rely on.
const LONGEST_PATH: usize = 255;

/// The tag `name` is held under, or the words naming why no tag can
/// hold it: an empty name, one escaping past 128 characters, and one in
/// the shape of the referrers tag, which the store keeps for a subject's
/// referrers.
pub(super) fn of(name: &Name) -> Result<String, String> {
    let mut tag = String::new();
    for (i, byte) in name.as_str().bytes().enumerate() {
        let kept = byte.is_ascii_alphanumeric() || (i > 0 && matches!(byte, b'.' | b'-'));
        if kept {
            tag.push(char::from(byte));
        } else {
            tag.push_str(&format!("_{byte:02x}"));
        }
    }
    if tag.is_empty() {
        return Err("the empty name, which no tag can hold".into());
    }
    if tag.len() > LONGEST {
        return Err(format!(
            "the name {name}, whose tag {tag} is {} characters, past the {LONGEST} a tag holds",
            tag.len()
        ));
    }
    if is_referrers(&tag) {
        return Err(format!(
            "the name {name}, whose tag {tag} is a subject's referrers tag"
        ));
    }
    Ok(tag)
}

/// `text` lowercased and written as one path component the distribution
/// protocol allows, `[a-z0-9]+((\.|_|__|-+)[a-z0-9]+)*`: each byte of
/// `[a-z0-9]` kept; a `.` or `-` kept where the byte before it was kept
/// as a letter or digit and the byte after it is one; every other byte,
/// `_` among them, written `_` and two lower-case hex digits; and a first
/// byte not in `[a-z1-9]` written so and the component begun with `0`, so
/// two texts that differ once lowercased never share one.
pub(super) fn component(text: &str) -> String {
    let lower = text.to_lowercase();
    let bytes = lower.as_bytes();
    let alnum = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    let mut out = String::new();
    let mut kept_alnum = false;
    for (i, &byte) in bytes.iter().enumerate() {
        let keep = if i == 0 {
            byte.is_ascii_lowercase() || matches!(byte, b'1'..=b'9')
        } else if matches!(byte, b'.' | b'-') {
            kept_alnum && alnum(bytes.get(i + 1))
        } else {
            alnum(Some(&byte))
        };
        if keep {
            out.push(char::from(byte));
        } else {
            if i == 0 {
                out.push('0');
            }
            out.push_str(&format!("_{byte:02x}"));
        }
        kept_alnum = keep && alnum(Some(&byte));
    }
    out
}

/// The repository path `parts` make under `root`, the store's root or a
/// repository under it, each written as one path component, for what
/// `held` names as written; refused naming it, the path and its length
/// where the path runs, with `host` before it, past 255 characters.
pub(super) fn repository(
    host: &str,
    root: &str,
    parts: &[&str],
    held: &str,
) -> Result<String, String> {
    let mut path = root.to_string();
    for part in parts {
        path.push('/');
        path.push_str(&component(part));
    }
    let length = host.len() + 1 + path.len();
    if length > LONGEST_PATH {
        return Err(format!(
            "{held} is held in the repository {host}/{path}, which is {length} characters, past \
             the {LONGEST_PATH} a repository's path holds"
        ));
    }
    Ok(path)
}

/// [`of`] read back: the text of the name `tag` was written for, each
/// `_` and two hex digits its byte; none for a tag `of` could not have
/// written.
pub(super) fn read(tag: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = tag.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        if first == b'_' {
            let hex = std::str::from_utf8(after.get(..2)?).ok()?;
            if hex.bytes().any(|b| b.is_ascii_uppercase()) {
                return None;
            }
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            rest = &after[2..];
        } else {
            bytes.push(first);
            rest = after;
        }
    }
    let text = String::from_utf8(bytes).ok()?;
    (of(&Name::new(&text)).ok()? == tag).then_some(text)
}

/// The referrers tag of the digest whose hex is `hex`.
pub(super) fn referrers(hex: &str) -> String {
    format!("{ALGORITHM}-{hex}")
}

/// Whether `tag` is in the shape of a subject's referrers tag,
/// `sha256-<hex>`, which no name's tag takes.
pub(super) fn is_referrers(tag: &str) -> bool {
    tag.strip_prefix(ALGORITHM)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|hex| {
            hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use timber_seams::Digest;

    use super::*;

    fn tag(name: &str) -> String {
        of(&Name::new(name)).unwrap()
    }

    /// What the distribution specification lets a tag be.
    fn valid(tag: &str) -> bool {
        let mut bytes = tag.bytes();
        let first = bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_');
        first
            && tag.len() <= LONGEST
            && bytes.all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    }

    /// What the distribution specification lets a path component be,
    /// `[a-z0-9]+((\.|_|__|-+)[a-z0-9]+)*`.
    fn a_component(text: &str) -> bool {
        let alnum = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        let bytes = text.as_bytes();
        let mut i = 0;
        loop {
            let run = bytes[i..].iter().take_while(|b| alnum(b)).count();
            if run == 0 {
                return false;
            }
            i += run;
            let separator = match bytes.get(i) {
                None => return true,
                Some(b'.') => 1,
                Some(b'_') if bytes.get(i + 1) == Some(&b'_') => 2,
                Some(b'_') => 1,
                Some(b'-') => bytes[i..].iter().take_while(|b| **b == b'-').count(),
                Some(_) => return false,
            };
            i += separator;
        }
    }

    /// [`component`] read back: a leading `0` set aside, each `_` and two
    /// hex digits its byte, and every other byte itself.
    fn component_read(written: &str) -> Option<String> {
        let mut rest = written.strip_prefix('0').unwrap_or(written).as_bytes();
        let mut bytes = Vec::new();
        while let Some((&first, after)) = rest.split_first() {
            if first == b'_' {
                let hex = std::str::from_utf8(after.get(..2)?).ok()?;
                bytes.push(u8::from_str_radix(hex, 16).ok()?);
                rest = &after[2..];
            } else {
                bytes.push(first);
                rest = after;
            }
        }
        String::from_utf8(bytes).ok()
    }

    /// How long `name`'s tag runs: one character for each byte a tag
    /// keeps, and three for every other.
    fn escaped_length(name: &str) -> usize {
        name.bytes()
            .enumerate()
            .map(|(i, b)| {
                if b.is_ascii_alphanumeric() || (i > 0 && matches!(b, b'.' | b'-')) {
                    1
                } else {
                    3
                }
            })
            .sum()
    }

    proptest! {
        /// Every name is held under one tag the distribution
        /// specification allows, which reads back to the name, so no two
        /// names share a tag and a version reads as itself; a name is
        /// refused only where it is empty, its tag runs past 128
        /// characters or it takes the referrers tag's shape; and a tag
        /// reads back only as a name that writes it, so a tag another tool
        /// put is never read as a version
        /// (an-artifacts-name-points-at-its-versions-index).
        #[test]
        fn every_name_is_one_valid_tag_that_reads_back_to_it(
            name in prop_oneof!["\\PC{0,24}", "[a-z0-9._/+-]{100,140}"],
            found in "[A-Za-z0-9._-]{0,12}",
        ) {
            let refused =
                name.is_empty() || escaped_length(&name) > LONGEST || is_referrers(&name);
            match of(&Name::new(&name)) {
                Ok(tag) => {
                    prop_assert!(!refused, "{} was held under {}", name, tag);
                    prop_assert!(valid(&tag), "{} wrote {}", name, tag);
                    prop_assert_eq!(read(&tag), Some(name));
                }
                Err(words) => prop_assert!(refused, "{} was refused: {}", name, words),
            }
            if let Some(name) = read(&found) {
                prop_assert_eq!(of(&Name::new(&name)), Ok(found));
            }
        }

        /// Every text is written as one path component the distribution
        /// specification allows, which reads back to the text lowercased,
        /// so two texts that differ once lowercased never share a
        /// repository
        /// (a-registry-keeps-names-artifacts-and-cache-entries-in-spaces-of-their-own).
        #[test]
        fn every_text_is_one_valid_path_component_that_reads_back_lowercased(
            text in prop_oneof!["\\PC{1,16}", "[A-Za-z0-9._-]{1,16}"],
        ) {
            let written = component(&text);
            prop_assert!(a_component(&written), "{} wrote {}", text, written);
            prop_assert_eq!(component_read(&written), Some(text.to_lowercase()));
        }
    }

    #[test]
    fn a_version_is_its_own_tag_and_a_scoped_name_one_component() {
        for name in ["lib-v1.3.0", "v0.1.0", "web-v1.0.0-rc.1"] {
            assert_eq!(tag(name), name);
        }
        assert_eq!(tag("1.0.0+build.1"), "1.0.0_2bbuild.1");
        assert_eq!(component("@acme/site"), "0_40acme_2fsite");
        assert_eq!(component("Lib"), "lib");
    }

    #[test]
    fn a_name_no_tag_can_hold_is_refused_naming_it() {
        let long = format!("{}/", "a".repeat(126));
        let words = of(&Name::new(&long)).unwrap_err();
        assert!(words.contains(&long), "{words}");
        assert!(words.contains("129 characters"), "{words}");
        assert_eq!(tag(&"a".repeat(128)).len(), 128);

        let subject = Digest::of(b"site");
        let shaped = referrers(subject.hex());
        assert_eq!(shaped, format!("sha256-{}", subject.hex()));
        let words = of(&Name::new(&shaped)).unwrap_err();
        assert!(words.contains(&shaped), "{words}");
        assert!(words.contains("referrers tag"), "{words}");
        assert_eq!(tag("sha256-abc"), "sha256-abc");

        assert!(of(&Name::new("")).unwrap_err().contains("empty name"));
    }
}
