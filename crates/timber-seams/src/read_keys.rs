//! Every key that timber read, so that no word of an answer repeats one
//! (no-tool-repeats-a-secret-or-a-private-name). A program that is handed a key
//! can say it in its error, in an answer or in an address. A key has no form of
//! its own that tells it from other words, so it is known by its value alone:
//! whoever reads one hands it to [`keep_out_of_words`], and [`SeamError`] and
//! whoever runs a program take it out of words with [`without_keys`].
//!
//! The keys are the thread's: a command makes its applies on one thread, and
//! each word of them is made there. They are in memory alone, and wiped.
//!
//! [`SeamError`]: crate::SeamError

use std::cell::RefCell;
use std::ops::Range;

use base64::engine::general_purpose::{STANDARD, URL_SAFE};
use base64::Engine;
use zeroize::Zeroizing;

/// What stands in the place of a key: weir's word for a secret, which its own
/// cleaning of what a store records leaves as it is.
const SECRET: &str = "<secret>";

/// How many characters a key, or a line of a longer one, has at the least to be
/// hidden: a shorter one, such as a port or the `{` of a key in JSON, is in too many
/// words.
const LINE: usize = 4;

/// One form in which a program can write a key.
type Form = Zeroizing<Vec<u8>>;

thread_local! {
    /// Each form of each key that this thread read.
    static KEYS: RefCell<Vec<Form>> = const { RefCell::new(Vec::new()) };
}

/// `key` is in no word that this thread makes from now on, nor is a line of it, as
/// it is and as JSON, Base64 and an address write it; a key of fewer than four
/// characters stays ([`is_too_short_to_hide`]).
pub fn keep_out_of_words(key: &[u8]) {
    KEYS.with_borrow_mut(|keys| {
        for form in forms(key) {
            if !keys.contains(&form) {
                keys.push(form);
            }
        }
    });
}

/// `words` with `<secret>` for each key that this thread read.
pub fn without_keys(words: String) -> String {
    match cleaned(words.as_bytes()) {
        Some(cleaned) => String::from_utf8_lossy(&cleaned).into_owned(),
        None => words,
    }
}

/// [`without_keys`] of what a program printed, which can be no text.
pub fn without_keys_in(printed: Vec<u8>) -> Vec<u8> {
    cleaned(&printed).unwrap_or(printed)
}

/// Each line of `key` that is hidden by itself, without the whitespace around it:
/// each of four characters or more.
pub fn lines_of_a_key(key: &[u8]) -> impl Iterator<Item = &[u8]> {
    let lines = key.split(|byte| matches!(byte, b'\n' | b'\r'));
    lines.map(<[u8]>::trim_ascii).filter(|line| is_long(line))
}

/// Whether `key` holds fewer than four characters, so that it stays in words.
pub fn is_too_short_to_hide(key: &[u8]) -> bool {
    !is_long(key.trim_ascii())
}

fn is_long(text: &[u8]) -> bool {
    String::from_utf8_lossy(text).chars().count() >= LINE
}

/// Each form of `key` and of each of its lines.
fn forms(key: &[u8]) -> Vec<Form> {
    let whole = key.trim_ascii();
    let mut forms = Vec::new();
    for text in std::iter::once(whole).chain(lines_of_a_key(key)) {
        if !is_long(text) {
            continue;
        }
        forms.push(Zeroizing::new(text.to_vec()));
        if let Ok(text) = std::str::from_utf8(text) {
            let json = Zeroizing::new(serde_json::to_string(text).expect("a text is JSON"));
            forms.push(Zeroizing::new(json[1..json.len() - 1].into()));
        }
        forms.extend(in_an_address(text));
        for engine in [STANDARD, URL_SAFE] {
            forms.push(Zeroizing::new(engine.encode(text).into_bytes()));
            forms.extend((0..3).map(|before| inside_base64(&engine, text, before)));
        }
    }
    forms
}

/// `text` as an address writes it, its codes in capitals and in small letters, and
/// as a form does, a space as `+`.
fn in_an_address(text: &[u8]) -> [Form; 4] {
    let written = |small: bool, plus: bool| {
        let mut written = Zeroizing::new(Vec::new());
        for byte in text {
            match byte {
                b if b.is_ascii_alphanumeric() || b"-._~".contains(b) => written.push(*b),
                b' ' if plus => written.push(b'+'),
                b if small => written.extend(format!("%{b:02x}").bytes()),
                b => written.extend(format!("%{b:02X}").bytes()),
            }
        }
        written
    };
    [
        written(false, false),
        written(true, false),
        written(false, true),
        written(true, true),
    ]
}

/// The characters that `text` alone makes in the Base64 of a longer text that
/// holds it, as `user:key` does, where `before` bytes of a group of three come
/// before it.
fn inside_base64(engine: &impl Engine, text: &[u8], before: usize) -> Form {
    let mut longer = Zeroizing::new(vec![0; before]);
    longer.extend_from_slice(text);
    let all = Zeroizing::new(engine.encode(&*longer));
    let (from, to) = ((before * 8).div_ceil(6), longer.len() * 8 / 6);
    Zeroizing::new(all.as_bytes()[from..to].to_vec())
}

/// `words` with no key in it, or none where it holds none.
fn cleaned(words: &[u8]) -> Option<Vec<u8>> {
    let mut found: Vec<Range<usize>> = KEYS.with_borrow(|keys| {
        let places = keys.iter().flat_map(|key| {
            let at = words.windows(key.len()).enumerate();
            at.filter(|(_, part)| *part == key.as_slice())
                .map(|(at, _)| at..at + key.len())
        });
        places.collect()
    });
    if found.is_empty() {
        return None;
    }
    // Two that overlap go as one, so no part of either stays.
    found.sort_by_key(|place| place.start);
    let (mut cleaned, mut done) = (Vec::with_capacity(words.len()), 0);
    let mut places = found.into_iter().peekable();
    while let Some(mut place) = places.next() {
        while let Some(next) = places.next_if(|next| next.start < place.end) {
            place.end = place.end.max(next.end);
        }
        cleaned.extend_from_slice(&words[done..place.start]);
        cleaned.extend_from_slice(SECRET.as_bytes());
        done = place.end;
    }
    cleaned.extend_from_slice(&words[done..]);
    Some(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Seam, SeamError, Source};

    /// On a thread of its own, since the keys are the thread's.
    fn clean(key: &'static [u8], words: &str) -> String {
        let words = words.to_string();
        let cleaned = move || {
            keep_out_of_words(key);
            without_keys(words)
        };
        std::thread::spawn(cleaned).join().unwrap()
    }

    // Requirement: No answer and no record repeats a key that timber read

    #[test]
    fn each_form_of_a_key_is_taken_out() {
        const KEY: &[u8] = b"a\"b/c +d?e\n";
        let key = "a\"b/c +d?e";
        let words = |text: &str| format!("before {text} after");
        for form in [
            key.to_string(),
            r#"a\"b/c +d?e"#.into(),
            "a%22b%2Fc%20%2Bd%3Fe".into(),
            "a%22b%2fc%20%2bd%3fe".into(),
            "a%22b%2Fc+%2Bd%3Fe".into(),
            STANDARD.encode(key),
        ] {
            assert_eq!(clean(KEY, &words(&form)), words(SECRET), "{form}");
        }
        for before in ["", "u", "me", "me:", "user:"] {
            let said = STANDARD.encode(format!("{before}{key}, and more"));
            let core = clean(KEY, &said);
            assert!(core.contains(SECRET), "{before}: {core} of {said}");
        }
    }

    #[test]
    fn each_line_of_a_key_is_taken_out_but_a_short_one() {
        let key = b"{\n  \"secret\": \"00aa11\"\n}\n";
        assert_eq!(
            clean(key, "{ \"secret\": \"00aa11\" }"),
            format!("{{ {SECRET} }}")
        );
        assert_eq!(clean(b" \n", "no abc"), "no abc");
    }

    // Requirement: A key of fewer than four characters is not hidden

    #[test]
    fn a_key_of_fewer_than_four_characters_changes_no_word() {
        let said = "2 of 3 tries on port 443 at 2026-12-22T21:09:00Z";
        for short in [
            &b"1"[..],
            b"443",
            b"2\n",
            b"2\n3",
            "\u{e9}t\u{e9}".as_bytes(),
        ] {
            assert_eq!(clean(short, said), said);
        }
        assert_eq!(clean(b"2026", "in 2026"), format!("in {SECRET}"));
    }

    #[test]
    fn keys_that_overlap_go_as_one() {
        let words = std::thread::spawn(|| {
            keep_out_of_words(b"abcd1234");
            keep_out_of_words(b"1234wxyz");
            without_keys("x abcd1234wxyz x".into())
        });
        assert_eq!(words.join().unwrap(), format!("x {SECRET} x"));
    }

    #[test]
    fn an_answer_holds_no_key_in_what_it_names_or_says() {
        let source = Source::new(Seam::Target, "alchemy");
        let not = std::thread::spawn(move || {
            keep_out_of_words(b"00aa11bb");
            let said = Some("00aa11bb is not taken".into());
            SeamError::unreadable(&source, "deploy --key 00aa11bb", said)
        });
        let not = not.join().unwrap().to_string();
        assert!(!not.contains("00aa11bb"), "{not}");
        assert_eq!(not.matches(SECRET).count(), 2, "{not}");
    }
}
