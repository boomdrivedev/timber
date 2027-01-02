//! What the last run of a read printed: its answer, one JSON document, and the
//! words that a program can print before it on the same standard output. Alchemy
//! logs there which key it uses, and up to 2.0.0-beta.85 each step of its state
//! store, and the repository's own program prints there what it likes, so no
//! switch of the tool's keeps its words away from its answer
//! (timber-meets-each-system-through-an-adapter@f7b08d953a1b).

use serde_json::{Deserializer, Error, Value};
use timber_seams::without_keys;

/// The most characters of a program's words that an answer of timber's repeats.
const MOST: usize = 500;

/// The answer in `printed`: all of it where that is one JSON document, and else
/// the last whole document that begins and ends with a line, what stands around it
/// being the program's words. Where it holds none, why all of it is no document.
pub(super) fn answer(printed: &[u8]) -> Result<Value, Error> {
    serde_json::from_slice(printed).or_else(|not| last(printed).ok_or(not))
}

/// The last whole document of `printed`. One begins at a line's first character, so
/// no inner line of a document that was cut off is taken for one.
fn last(printed: &[u8]) -> Option<Value> {
    let mut last = None;
    let mut rest = printed;
    while !rest.is_empty() {
        let mut documents = Deserializer::from_slice(rest).into_iter::<Value>();
        let begins = !rest[0].is_ascii_whitespace();
        if let (true, Some(Ok(document))) = (begins, documents.next()) {
            let after = &rest[documents.byte_offset()..];
            if line(after).trim_ascii().is_empty() {
                last = Some(document);
                rest = after;
            }
        }
        rest = &rest[line(rest).len()..];
    }
    last
}

/// The first line of `text`, with its end.
fn line(text: &[u8]) -> &[u8] {
    let end = text.iter().position(|byte| *byte == b'\n');
    &text[..end.map_or(text.len(), |at| at + 1)]
}

/// `printed` as an answer of timber's repeats it: with no key that timber read,
/// hidden before the cut so that no part of one stays, and at most [`MOST`]
/// characters of it.
pub(super) fn shown(printed: &str) -> String {
    let words = without_keys(printed.trim().to_string());
    match words.char_indices().nth(MOST) {
        Some((at, _)) => format!("{}\u{2026} (cut to {MOST} characters)", &words[..at]),
        None => words,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_last_whole_document_is_the_answer() {
        for (printed, held) in [
            ("{\"a\": 1}", json!({ "a": 1 })),
            ("  {\"a\": 1}\n\n", json!({ "a": 1 })),
            ("null\n", Value::Null),
            ("[10:00] INFO: a key\nnull\n", Value::Null),
            (
                "{\"log\": 1}\n{\n  \"a\": {\n    \"b\": 1\n  }\n}\n",
                json!({ "a": { "b": 1 } }),
            ),
            ("words\r\n{\"a\": 1}\r\n", json!({ "a": 1 })),
            ("{\"a\": 1}\nmore words\n", json!({ "a": 1 })),
            ("{ no document\n{\"a\": 1}", json!({ "a": 1 })),
        ] {
            assert_eq!(answer(printed.as_bytes()).ok(), Some(held), "{printed}");
        }
    }

    #[test]
    fn words_and_a_document_that_is_cut_off_are_no_answer() {
        for printed in [
            "",
            "Error: no stage\n",
            "url: {\"a\": 1}\n",
            "{\"a\": 1} and more\n",
            "{\n  \"a\": [\n    {}\n  ],\n  \"b\": [\n    {\"c\": 1}\n",
        ] {
            assert!(answer(printed.as_bytes()).is_err(), "{printed}");
        }
    }

    /// A key at the cut is hidden whole.
    #[test]
    fn shown_words_are_cut_and_hold_no_key() {
        let shown = std::thread::spawn(|| {
            timber_seams::keep_out_of_words(b"cf-token-1a2b3c");
            let words = "é".repeat(MOST - 12);
            shown(&format!("{words}cf-token-1a2b3c{words}"))
        });
        let shown = shown.join().unwrap();
        assert!(shown.contains("<secret>"), "{shown}");
        assert!(!shown.contains("cf-token"), "{shown}");
        assert!(
            shown.ends_with("\u{2026} (cut to 500 characters)"),
            "{shown}"
        );
        assert_eq!(super::shown(" no stage\n"), "no stage");
    }
}
