//! A digest: the name bytes have by their content alone, and the
//! canonical JSON a value is digested in.

use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// The one algorithm a digest is computed with. A second is an addition
/// to [`Digest::parse`], never a change to [`Digest::of`].
pub const ALGORITHM: &str = "sha256";

const HEX_LEN: usize = 64;

/// The name of bytes by their content alone, the same on every host and
/// in every store: `sha256:` and 64 lowercase hex digits.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Digest(String);

impl Digest {
    /// The digest of `bytes`, computed from them alone.
    pub fn of(bytes: &[u8]) -> Self {
        let hash = Sha256::digest(bytes);
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        Digest(format!("{ALGORITHM}:{hex}"))
    }

    /// A digest read from its text, which is only ever `sha256:` and 64
    /// lowercase hex digits; any other text is rejected, naming it.
    pub fn parse(text: &str) -> Result<Self, BadDigest> {
        let bad = |problem| BadDigest {
            text: text.to_string(),
            problem,
        };
        let hex = match text.split_once(':') {
            Some((ALGORITHM, hex)) => hex,
            _ => return Err(bad(Problem::Algorithm)),
        };
        if hex.len() != HEX_LEN {
            return Err(bad(Problem::Length(hex.len())));
        }
        if let Some(c) = hex.chars().find(|c| !matches!(c, '0'..='9' | 'a'..='f')) {
            return Err(bad(Problem::Character(c)));
        }
        Ok(Digest(text.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The algorithm the digest names.
    pub fn algorithm(&self) -> &str {
        ALGORITHM
    }

    /// The hex digits after the algorithm.
    pub fn hex(&self) -> &str {
        &self.0[ALGORITHM.len() + 1..]
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Digest {
    type Error = BadDigest;

    fn try_from(text: String) -> Result<Self, BadDigest> {
        Digest::parse(&text)
    }
}

impl From<Digest> for String {
    fn from(digest: Digest) -> String {
        digest.0
    }
}

/// A text read as a digest that is not one, named as it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadDigest {
    pub text: String,
    pub problem: Problem,
}

/// What is wrong with a text read as a digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// It names no algorithm, or one other than `sha256`.
    Algorithm,
    /// Its hex is this many digits, not 64.
    Length(usize),
    /// Its hex holds this character, outside `0-9a-f`.
    Character(char),
}

impl fmt::Display for BadDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not a digest: ", self.text)?;
        match self.problem {
            Problem::Algorithm => write!(f, "it names no `{ALGORITHM}:` algorithm"),
            Problem::Length(n) => write!(f, "its hex is {n} digits, not {HEX_LEN}"),
            Problem::Character(c) => write!(f, "its hex holds `{c}`, outside 0-9a-f"),
        }
    }
}

impl std::error::Error for BadDigest {}

/// The canonical JSON of a value: its fields in the order its type
/// declares them, and every map's keys sorted, so the same value gives
/// the same bytes, and so the same digest, wherever it is written.
pub fn canonical(value: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(value).expect("a type that crosses a seam serializes to JSON")
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn the_empty_input_has_its_known_digest() {
        assert_eq!(
            Digest::of(b"").as_str(),
            "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    /// Texts near a digest's form and far from it: a digest of any bytes,
    /// one character off it, another algorithm, another length, and any
    /// text at all.
    fn text() -> impl Strategy<Value = String> {
        let digest = prop::collection::vec(any::<u8>(), 0..8).prop_map(|b| Digest::of(&b).0);
        let off = (digest.clone(), 7..71usize, "[0-9a-zA-Z:]")
            .prop_map(|(d, at, c)| format!("{}{c}{}", &d[..at], &d[at + 1..]));
        prop_oneof![
            digest,
            off,
            "[a-z0-9]{0,7}:[0-9a-f]{64}",
            "sha256:[0-9a-fA-F]{62,66}",
            "\\PC{0,20}",
        ]
    }

    proptest! {
        /// A digest is read from `sha256:` and 64 lowercase hex digits
        /// alone, as its text and as JSON, and reads back to that text;
        /// any other text is refused naming it
        /// (every-act-resolves-a-name-to-a-digest-first).
        #[test]
        fn a_digest_is_sha256_and_64_lowercase_hex_digits_and_nothing_else(text in text()) {
            let is_one = text.strip_prefix("sha256:").is_some_and(|hex| {
                hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            });
            let json = serde_json::Value::String(text.clone());
            match Digest::parse(&text) {
                Ok(digest) => {
                    prop_assert!(is_one, "{text} was read as a digest");
                    prop_assert_eq!(digest.as_str(), text.as_str());
                    prop_assert_eq!(serde_json::to_value(&digest).unwrap(), json.clone());
                    prop_assert_eq!(serde_json::from_value::<Digest>(json).unwrap(), digest);
                }
                Err(bad) => {
                    prop_assert!(!is_one, "{text} was refused: {bad}");
                    prop_assert_eq!(&bad.text, &text);
                    prop_assert!(bad.to_string().contains(&text), "{bad}");
                    let read = serde_json::from_value::<Digest>(json).unwrap_err();
                    prop_assert!(read.to_string().contains(&text), "{read}");
                }
            }
        }
    }
}
