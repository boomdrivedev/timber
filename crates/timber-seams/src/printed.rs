//! A name as a person reads it on a line of an answer: one that came from
//! outside, such as a ref's, a file's of a signer's records or a check's that
//! a record names, ends no line and is no command of a CI job, which reads a
//! line that begins with `::` after its whitespace, and in an older form one
//! that holds `##[` anywhere. All else, an address such as `[::1]` among it, is
//! printed as it is.

/// `text` with nothing in it that ends a line, moves a terminal or begins a CI
/// job's command: each control character by its escape, as `\n` or `\u{1b}`,
/// and by its own the second character of each `##`, and of a `::` that only
/// whitespace that is no control character comes before. Every other `::` is
/// kept, since a line's end before it is printed as its escape and so it
/// begins no line.
pub fn printable(text: &str) -> String {
    let begun = text.trim_start_matches(|c: char| c.is_whitespace() && !c.is_control());
    let command = begun
        .starts_with("::")
        .then(|| text.len() - begun.len() + 1);
    let mut printed = String::with_capacity(text.len());
    let mut hash = false;
    for (at, c) in text.char_indices() {
        let pair = c == '#' && hash;
        if c.is_control() {
            printed.extend(c.escape_default());
        } else if pair || command == Some(at) {
            printed.extend(c.escape_unicode());
        } else {
            printed.push(c);
        }
        hash = c == '#' && !pair;
    }
    printed
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn a_name_keeps_all_but_what_ends_a_line_or_begins_a_command() {
        for (name, printed) in [
            ("cli:dist-x86_64-linux", "cli:dist-x86_64-linux"),
            ("site/\u{fc} #1", "site/\u{fc} #1"),
            ("a\r\n::error::b", "a\\r\\n::error::b"),
            ("::error::b", ":\\u{3a}error::b"),
            ("  ::error::b", "  :\\u{3a}error::b"),
            (
                "could not read https://[::1]:5000/v2/",
                "could not read https://[::1]:5000/v2/",
            ),
            (":::", ":\\u{3a}:"),
            ("##[error]", "#\\u{23}[error]"),
            ("\u{1b}[2J\u{85}", "\\u{1b}[2J\\u{85}"),
        ] {
            assert_eq!(printable(name), printed);
        }
    }

    proptest! {
        #[test]
        fn a_printed_name_is_on_one_line_and_printed_again_as_it_is(
            name in "[ :#\n\r\t\\[a-c\u{1b}]{0,16}",
        ) {
            let printed = printable(&name);
            prop_assert!(!printed.contains(char::is_control), "{printed:?}");
            prop_assert!(!printed.contains("##"), "{printed:?}");
            prop_assert!(!printed.trim_start().starts_with("::"), "{printed:?}");
            prop_assert_eq!(printable(&printed), printed);
        }

        #[test]
        fn a_text_with_nothing_to_escape_is_printed_as_it_is(
            text in "[ :#/\\[\\]a-c\u{fc}]{0,16}",
        ) {
            prop_assume!(!text.contains("##") && !text.trim_start().starts_with("::"));
            prop_assert_eq!(printable(&text), text);
        }
    }
}
