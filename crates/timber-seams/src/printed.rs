//! A name as a person reads it on a line of an answer: one that came from
//! outside, such as a ref's, a file's of a signer's records or a check's that
//! a record names, ends no line and is no command of a CI job, which reads a
//! line that begins with `::` after its whitespace, and in an older form one
//! that holds `##[` anywhere. All else, an address such as `[::1]` among it, is
//! printed as it is. And an address as an answer shows it, with no secret of
//! its own ([`without_secrets`]).

/// Whether `c` changes the line that it is on rather than being read there: a
/// control character, a line's or a paragraph's separator, U+2028 or U+2029,
/// or one of the twelve marks that set the direction of the text after them,
/// Unicode's property `Bidi_Control`.
pub fn moves_text(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

/// `text` with nothing in it that ends a line, moves a terminal, turns the
/// text's direction or begins a CI job's command: each character that
/// [`moves_text`] by its escape, as `\n` or `\u{202e}`, and by its own the
/// second character of each `##`, and of a `::` that only whitespace that is
/// printed as it is comes before. Every other `::` is
/// kept, since a line's end before it is printed as its escape and so it
/// begins no line.
pub fn printable(text: &str) -> String {
    let begun = text.trim_start_matches(|c: char| c.is_whitespace() && !moves_text(c));
    let command = begun
        .starts_with("::")
        .then(|| text.len() - begun.len() + 1);
    let mut printed = String::with_capacity(text.len());
    let mut hash = false;
    for (at, c) in text.char_indices() {
        let pair = c == '#' && hash;
        if moves_text(c) {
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

/// The bytes at the start of `after`, what follows an address's `://`, that are
/// a user and a password of which a `/`, `?` or `#` is written as it is: up to
/// the last `@` of the word where what follows the `:` is no port. git takes
/// no such address, and names it in its error. A password that reads as a port
/// up to its `/` can't be told from one.
fn unescaped_password(after: &str) -> usize {
    let word = &after[..after.find(char::is_whitespace).unwrap_or(after.len())];
    let host = &word[..word.find(['/', '?', '#']).unwrap_or(word.len())];
    // The colons of an IPv6 host stand in its brackets, before its port's.
    let bracket = host
        .find(':')
        .filter(|at| host[..*at].rsplit('@').next() == Some("["))
        .and_then(|_| host.find(']'));
    let from = bracket.unwrap_or(0);
    let Some(colon) = host[from..].find(':').map(|at| from + at + 1) else {
        return 0;
    };
    let port = &host[colon..];
    if port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok() {
        return 0;
    }
    word[colon..].rfind('@').map_or(0, |at| colon + at + 1)
}

/// `text`, an address or words that hold some, with no user, password, query or
/// fragment in an address that has a scheme: a token stands in any of the four.
/// The user that an SSH address names stays where no password is beside it,
/// since it is a name and the address does not work without it.
pub fn without_secrets(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let (scheme, after) = rest.split_at(at + "://".len());
        shown.push_str(scheme);
        let after = &after[unescaped_password(after)..];
        let ends = |c: char| matches!(c, '/' | '?' | '#') || c.is_whitespace();
        let (host, after) = after.split_at(after.find(ends).unwrap_or(after.len()));
        let host = match host.rsplit_once('@') {
            Some((user, _)) if scheme.ends_with("ssh://") && !user.contains(':') => host,
            Some((_, host)) => host,
            None => host,
        };
        shown.push_str(host);
        let ends = |c: char| matches!(c, '"' | '\'' | '`' | '<' | '>') || c.is_whitespace();
        let (path, after) = after.split_at(after.find(ends).unwrap_or(after.len()));
        let (path, query) = path.split_once(['?', '#']).unwrap_or((path, ""));
        shown.push_str(path);
        // The mark that ends the words around it is none of the query's or the fragment's.
        let mark = query.trim_end_matches([':', ',', '.', ';', ')']);
        shown.push_str(&query[mark.len()..]);
        rest = after;
    }
    shown.push_str(rest);
    shown
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn no_secret_of_an_address_is_shown() {
        for (text, shown) in [
            ("https://t0ken@far/o/r.git", "https://far/o/r.git"),
            ("https://me:t0k@en@far/o/r.git", "https://far/o/r.git"),
            ("https://far/o/r.git?key=t0ken#top", "https://far/o/r.git"),
            ("https://t0ken@", "https://"),
            ("ssh://me:t0ken@far/o/r.git", "ssh://far/o/r.git"),
            ("ssh://git@far/o/r.git", "ssh://git@far/o/r.git"),
            ("git@far:o/r.git", "git@far:o/r.git"),
            ("/srv/o/r@2.git?", "/srv/o/r@2.git?"),
            (
                "git ls-remote https://t0ken@far/r refs/heads/*: no 'https://a:t0ken@far', \
                 'https://far/r?t0ken' or https://far?t0ken: ann@far",
                "git ls-remote https://far/r refs/heads/*: no 'https://far', \
                 'https://far/r' or https://far: ann@far",
            ),
        ] {
            assert_eq!(without_secrets(text), shown);
        }
    }

    #[test]
    fn no_password_with_an_unescaped_mark_is_shown() {
        for (text, shown) in [
            ("https://me:ab/t0ken@far/o/r.git", "https://far/o/r.git"),
            ("https://me:ab#t0ken@far/o/r.git", "https://far/o/r.git"),
            ("https://me:ab?t0ken@far/o/r.git", "https://far/o/r.git"),
            ("https://me:/t0ken@far/o/r.git", "https://far/o/r.git"),
            ("https://me:123456/t0ken@far/r", "https://far/r"),
            ("https://me:a@b/t0k@en@far:80/r", "https://far:80/r"),
            ("https://me@corp:ab/t0ken@far/r", "https://far/r"),
            ("ssh://me:ab/t0ken@far/o/r.git", "ssh://far/o/r.git"),
            (
                "git remote add origin https://me:a'b/t0ken@far/r: ann@far",
                "git remote add origin https://far/r: ann@far",
            ),
            // A port, and the path after it, stay.
            ("https://far:5000/o/r@2.git", "https://far:5000/o/r@2.git"),
            ("https://[::1]:5000/r@2.git", "https://[::1]:5000/r@2.git"),
            ("https://t0ken@[::1]/r@2.git", "https://[::1]/r@2.git"),
            ("ssh://git@far:22/o/r@2.git", "ssh://git@far:22/o/r@2.git"),
            ("https://far: ann@far", "https://far: ann@far"),
        ] {
            assert_eq!(without_secrets(text), shown);
        }
    }

    #[test]
    fn no_fragment_of_an_address_is_shown() {
        for (text, shown) in [
            ("https://far/o/r.git#t0ken", "https://far/o/r.git"),
            ("https://far/o/r.git#t0ken?a", "https://far/o/r.git"),
            ("https://far#t0ken", "https://far"),
            (
                "no 'https://far/r#t0ken', or https://far/r#t0ken: gone",
                "no 'https://far/r', or https://far/r: gone",
            ),
        ] {
            assert_eq!(without_secrets(text), shown);
        }
    }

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
            ("a\u{202e}b\u{2028}::c", "a\\u{202e}b\\u{2028}::c"),
        ] {
            assert_eq!(printable(name), printed);
        }
    }

    #[test]
    fn each_mark_that_turns_or_ends_a_line_is_printed_as_its_escape() {
        for mark in [
            '\u{61c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}',
            '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{2028}', '\u{2029}',
        ] {
            let escape = format!("a\\u{{{:x}}}b", u32::from(mark));
            assert_eq!(printable(&format!("a{mark}b")), escape);
        }
        // Letters written from right to left, and the characters beside the
        // marks, are read as they are.
        for text in ["\u{5d0}\u{5d1}", "a\u{200d}b", "a\u{202f}b"] {
            assert_eq!(printable(text), text);
        }
    }

    proptest! {
        #[test]
        fn a_printed_name_is_on_one_line_and_printed_again_as_it_is(
            name in "[ :#\n\r\t\\[a-c\u{1b}\u{2028}\u{202e}]{0,16}",
        ) {
            let printed = printable(&name);
            prop_assert!(!printed.contains(moves_text), "{printed:?}");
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
