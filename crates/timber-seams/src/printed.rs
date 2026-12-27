//! A name as a person reads it on a line of an answer: one that came from
//! outside, such as a ref's, a file's of a signer's records or a check's that
//! a record names, ends no line and is no command of a CI job, which reads a
//! line that begins with `::`, and in an older form one that holds `##[`.

/// `text` with nothing in it that ends a line, moves a terminal or begins a CI
/// job's command: each control character by its escape, as `\n` or `\u{1b}`,
/// and the second character of each `::` and `##` by its own.
pub fn printable(text: &str) -> String {
    let mut printed = String::with_capacity(text.len());
    let mut before = None;
    for c in text.chars() {
        let pair = matches!(c, ':' | '#') && before == Some(c);
        if c.is_control() {
            printed.extend(c.escape_default());
        } else if pair {
            printed.extend(c.escape_unicode());
        } else {
            printed.push(c);
        }
        before = (!pair).then_some(c);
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
            ("a\r\n::error::b", "a\\r\\n:\\u{3a}error:\\u{3a}b"),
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
            name in "[:#\n\r\t\\[a-c\u{1b}]{0,16}",
        ) {
            let printed = printable(&name);
            prop_assert!(!printed.contains(char::is_control), "{printed:?}");
            prop_assert!(!printed.contains("::") && !printed.contains("##"), "{printed:?}");
            prop_assert_eq!(printable(&printed), printed);
        }
    }
}
