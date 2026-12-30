//! The arguments that `timber publish --params` and `timber apply --params`
//! take from a file: one JSON object of strings with each key of the
//! command's launch, no more and no fewer. flume gives a command the path of
//! what a launch carries and reads none of it, so this is its one reading
//! (a-launch-carries-parameters-that-flume-never-reads). A wrong file is
//! unreadable, its words naming the file, each wrong key and the keys that the
//! command takes, and never a value.

use std::path::Path;

use serde_json::{Map, Value};
use timber_seams::{printable, Seam, SeamError, SeamResult, Source};

/// The text of each of `keys` in `file`, in their order, for `command`.
pub(crate) fn read<const N: usize>(
    file: &Path,
    command: &str,
    keys: [&str; N],
) -> SeamResult<[String; N]> {
    let unreadable = |why: String| {
        SeamError::unreadable(
            &Source::new(Seam::Host, "parameters"),
            file.display().to_string(),
            Some(format!(
                "{why}. {command} takes a JSON object with each of the keys {}, and no other",
                keys.join(", ")
            )),
        )
    };
    let bytes = std::fs::read(file).map_err(|not| unreadable(not.to_string()))?;
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|not| unreadable(format!("the file is not JSON: {not}")))?;
    let Value::Object(given) = value else {
        return Err(unreadable("the file holds no JSON object".into()));
    };
    let wrong = wrong(&given, &keys);
    if !wrong.is_empty() {
        return Err(unreadable(wrong.join("; ")));
    }
    Ok(keys.map(|key| text(&given, key).unwrap_or_default().to_string()))
}

/// The text that `given` holds under `key`, none where it is no string or an
/// empty one.
fn text<'g>(given: &'g Map<String, Value>, key: &str) -> Option<&'g str> {
    given.get(key)?.as_str().filter(|text| !text.is_empty())
}

/// What is wrong with each key of `given`: those of `keys` that it lacks or
/// gives no text, and then those that are none of `keys`.
fn wrong(given: &Map<String, Value>, keys: &[&str]) -> Vec<String> {
    let asked = keys.iter().filter_map(|key| {
        if !given.contains_key(*key) {
            Some(format!("{key} is missing"))
        } else if text(given, key).is_none() {
            Some(format!("{key} is not a string that holds text"))
        } else {
            None
        }
    });
    let unknown = given.keys().filter(|key| !keys.contains(&key.as_str()));
    let unknown = unknown.map(|key| format!("{} is not a key of it", printable(key)));
    asked.chain(unknown).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEYS: [&str; 2] = ["drive", "branch"];

    /// `held` written to a file, none where there is no file, and read for a
    /// publish; the file's path beside the answer.
    fn read_of(held: Option<&str>) -> (String, SeamResult<[String; 2]>) {
        let dir = tempfile::TempDir::new().unwrap();
        let file = dir.path().join("p.json");
        if let Some(held) = held {
            std::fs::write(&file, held).unwrap();
        }
        let answer = read(&file, "timber publish", KEYS);
        (file.display().to_string(), answer)
    }

    #[test]
    fn params_of_a_file_are_each_keys_text_in_the_commands_order() {
        let (_, answer) = read_of(Some(r#"{"branch": "main", "drive": "d1"}"#));
        assert_eq!(answer.unwrap(), ["d1", "main"]);
    }

    /// Each wrong file names itself, what is wrong and both keys, and no value.
    #[test]
    fn params_of_each_wrong_file_are_unreadable_naming_it() {
        let cases: [(Option<&str>, &[&str]); 9] = [
            (None, &["No such file"]),
            (Some("drive = \"s3cret\""), &["the file is not JSON"]),
            (Some("[]"), &["the file holds no JSON object"]),
            (Some("\"s3cret\""), &["the file holds no JSON object"]),
            (
                Some(r#"{"drive": "d1", "branch": "main", "revision": "s3cret"}"#),
                &["revision is not a key of it"],
            ),
            (Some("{}"), &["drive is missing", "branch is missing"]),
            (
                Some(r#"{"drive": "d1", "branch": 1}"#),
                &["branch is not a string that holds text"],
            ),
            (
                Some(r#"{"drive": "d1", "branch": ""}"#),
                &["branch is not a string that holds text"],
            ),
            (
                Some(r#"{"drive": "d1", "credentials": {"TOKEN": "s3cret"}}"#),
                &["branch is missing", "credentials is not a key of it"],
            ),
        ];
        for (held, named) in cases {
            let (file, answer) = read_of(held);
            let not = answer.expect_err("a wrong file was read");
            assert!(matches!(not, SeamError::Unreadable(_)), "{held:?}: {not:?}");
            let words = not.to_string();
            let each = [file.as_str(), "timber publish", "keys drive, branch"];
            for name in each.iter().chain(named) {
                assert!(words.contains(name), "{held:?}: no {name} in {words}");
            }
            assert!(!words.contains("s3cret"), "{held:?}: {words}");
        }
    }

    /// A key from outside breaks no line of the answer.
    #[test]
    fn params_with_a_key_that_breaks_a_line_name_it_on_one() {
        let held = r#"{"drive": "d1", "branch": "main", "a\n::error::b": "x"}"#;
        let words = read_of(Some(held)).1.unwrap_err().to_string();
        assert!(words.contains("a\\n::error::b is not a key"), "{words}");
    }
}
