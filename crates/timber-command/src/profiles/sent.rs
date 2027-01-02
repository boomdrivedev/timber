//! What a request of timber's was sent with, so no word that timber says of
//! its answer repeats it (no-tool-repeats-a-secret-or-a-private-name): the
//! credential in each form that an answer can hold, the words said in place
//! of an answer that repeats one, and the name of an address, which can hold
//! one too. The clients of the registry and of Jira say each answer through
//! it.

use std::collections::BTreeSet;
use std::fmt;

use base64::Engine as _;
use serde::Deserialize;
use ureq::http::StatusCode;

/// The credential that a request, or each request of a client, was sent
/// with, in each form that the service saw or can read it in; none for a
/// request sent with none.
#[derive(Clone, Default)]
pub(crate) struct Sent(BTreeSet<String>);

impl fmt::Debug for Sent {
    /// How many forms it holds, and none of them.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sent({})", self.0.len())
    }
}

impl Sent {
    /// The credential in `forms`; one with no character is in every text and
    /// is left out.
    pub fn of(forms: impl IntoIterator<Item = String>) -> Sent {
        Sent(forms.into_iter().filter(|form| !form.is_empty()).collect())
    }

    /// The credential that an `Authorization` header's value holds.
    pub fn authorizing(value: &str) -> Sent {
        Sent::of(credential_in(value))
    }

    /// `other`'s forms beside these.
    pub fn and(&mut self, other: &Sent) {
        self.0.extend(other.0.iter().cloned());
    }

    /// Whether `text` holds the credential.
    fn repeated_in(&self, text: &str) -> bool {
        self.0.iter().any(|sent| text.contains(sent.as_str()))
    }

    /// Whether `text` holds the credential as it is written, or in a string of
    /// its JSON once the escapes are read.
    pub fn repeated(&self, text: &str) -> bool {
        self.repeated_in(text) || strings(text).any(|text| self.repeated_in(&text))
    }

    /// What is said in place of every word of an answer of `status` whose
    /// `body` holds the credential, as it is written or in a string or a
    /// member's name of its JSON once the escapes are read: its status alone.
    /// None where it holds none.
    pub fn withheld(&self, status: StatusCode, body: &[u8]) -> Option<String> {
        let body = String::from_utf8_lossy(body);
        self.repeated(&body).then(|| unshown(status))
    }

    /// What is said in place of `text`, read from an answer of `status`,
    /// where `text` itself holds the credential; none where it holds none.
    pub fn withheld_in(&self, status: StatusCode, text: &str) -> Option<String> {
        self.repeated_in(text).then(|| unshown(status))
    }

    /// How every answer names `address`: its scheme, host, port and path, and
    /// never a user, a password, a query or a fragment; without the path too
    /// where that holds the credential, as it is or as an address encodes it.
    pub fn named(&self, address: &str) -> String {
        let Some((host, path)) = parts(address) else {
            return "an address that gives no scheme or no host".into();
        };
        let read = decoded(path);
        let texts = [path, &read, &read.replace('+', " ")];
        match texts.iter().any(|text| self.repeated_in(text)) {
            true => host,
            false => format!("{host}{path}"),
        }
    }
}

fn unshown(status: StatusCode) -> String {
    format!(
        "{}, and the answer repeats the credential it was sent, so its text is not shown",
        status_line(status)
    )
}

/// `status` as its number and its name.
pub(crate) fn status_line(status: StatusCode) -> String {
    let reason = status.canonical_reason().unwrap_or("");
    format!("{} {reason}", status.as_u16())
        .trim_end()
        .to_string()
}

/// `text` on one line, each run of whitespace and control characters one
/// space, so a tool's words neither break a line nor move a terminal.
pub(crate) fn one_line(text: &str) -> String {
    let words = text.split(|c: char| c.is_whitespace() || c.is_control());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(" ")
}

/// The credential in an `Authorization` header's value: what follows its
/// scheme, and the password that a `Basic` one holds.
fn credential_in(authorization: &str) -> Vec<String> {
    let Some((scheme, value)) = authorization.split_once(' ') else {
        return vec![authorization.to_string()];
    };
    let mut held = vec![value.to_string()];
    if scheme == "Basic" {
        let decoded = base64::engine::general_purpose::STANDARD.decode(value);
        let decoded = decoded.ok().and_then(|text| String::from_utf8(text).ok());
        let password = decoded.as_deref().and_then(|text| text.split_once(':'));
        held.extend(password.map(|(_, password)| password.to_string()));
    }
    held
}

/// Each string of the JSON `text`, a member's name among them, with its
/// escapes read. The strings are found by their quotes, so each of two
/// members of one name is read, at any depth, and so is a text cut short.
fn strings(text: &str) -> impl Iterator<Item = String> + '_ {
    /// A string's bytes, since JSON can escape half of a character.
    struct Bytes(Vec<u8>);
    impl<'de> Deserialize<'de> for Bytes {
        fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Bytes, D::Error> {
            struct Read;
            impl serde::de::Visitor<'_> for Read {
                type Value = Bytes;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("a string")
                }
                fn visit_bytes<E>(self, bytes: &[u8]) -> Result<Bytes, E> {
                    Ok(Bytes(bytes.to_vec()))
                }
            }
            from.deserialize_bytes(Read)
        }
    }
    let mut rest = text;
    std::iter::from_fn(move || loop {
        rest = &rest[rest.find('"')?..];
        let mut read = serde_json::Deserializer::from_str(rest).into_iter::<Bytes>();
        if let Some(Ok(Bytes(string))) = read.next() {
            rest = &rest[read.byte_offset()..];
            return Some(String::from_utf8_lossy(&string).into_owned());
        }
        rest = &rest[1..];
    })
}

/// The scheme, the host and the port of `address`, and its path; none where it gives
/// no scheme or no host. A port that is no number is left out.
fn parts(address: &str) -> Option<(String, &str)> {
    let (scheme, rest) = address.split_once("://")?;
    let (rest, _) = rest.split_once(['?', '#']).unwrap_or((rest, ""));
    let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let (_, at) = authority.rsplit_once('@').unwrap_or(("", authority));
    let host = match at.rsplit_once(':') {
        // The colons of an IPv6 host that no port follows.
        Some(_) if at.ends_with(']') => at,
        Some((_, port)) if port.parse::<u16>().is_ok() => at,
        Some((host, _)) => host,
        None => at,
    };
    (!scheme.is_empty() && !host.is_empty()).then(|| (format!("{scheme}://{host}"), path))
}

/// `text` with each `%` and two hex digits read as its byte, read again
/// until none is left, as an address that holds another one encodes it.
fn decoded(text: &str) -> String {
    let mut read = text.to_string();
    loop {
        let mut bytes = Vec::new();
        let mut rest = read.as_bytes();
        while let Some((&first, after)) = rest.split_first() {
            let hex = after.get(..2).filter(|_| first == b'%');
            let hex = hex.filter(|hex| hex.iter().all(u8::is_ascii_hexdigit));
            let hex = hex.and_then(|hex| std::str::from_utf8(hex).ok());
            match hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                Some(byte) => {
                    bytes.push(byte);
                    rest = &after[2..];
                }
                None => {
                    bytes.push(first);
                    rest = after;
                }
            }
        }
        let next = String::from_utf8_lossy(&bytes).into_owned();
        if next == read {
            return read;
        }
        read = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNSHOWN: &str =
        "400 Bad Request, and the answer repeats the credential it was sent, so its text is not shown";

    fn encoded(text: &str) -> String {
        base64::engine::general_purpose::STANDARD.encode(text)
    }

    /// An answer that holds the credential in any of its forms, as written or
    /// in JSON's escapes, is said by its status, and any other is not.
    #[test]
    fn an_answer_that_repeats_what_was_sent_is_said_by_its_status() {
        let sent = Sent::authorizing(&format!("Basic {}", encoded("me:p<q/r")));
        for body in [
            "no p<q/r here",
            r#"{"errors":{"p\u003cq\/r":"unknown"}}"#,
            r#"["cut short p\u003Cq/r", "and"#,
            &encoded("me:p<q/r"),
        ] {
            let said = sent.withheld(StatusCode::BAD_REQUEST, body.as_bytes());
            assert_eq!(said.as_deref(), Some(UNSHOWN), "{body}");
        }
        for body in ["", "no p here", r#"{"me":"p\u003c"}"#] {
            let said = sent.withheld(StatusCode::BAD_REQUEST, body.as_bytes());
            assert_eq!(said, None, "{body}");
        }
        let said = sent.withheld_in(StatusCode::BAD_REQUEST, "x p<q/r x");
        assert_eq!(said.as_deref(), Some(UNSHOWN));
        assert_eq!(sent.withheld_in(StatusCode::BAD_REQUEST, "x"), None);
    }

    #[test]
    fn nothing_sent_is_repeated_by_no_answer() {
        for sent in [Sent::default(), Sent::of([String::new()])] {
            assert_eq!(sent.withheld(StatusCode::OK, b"any text"), None);
            assert_eq!(sent.named("https://far/any"), "https://far/any");
        }
    }

    /// The credentials of two requests of one client, and none of them in
    /// what a debugger is shown.
    #[test]
    fn what_was_sent_is_kept_beside_what_was_sent_before() {
        let mut sent = Sent::authorizing("Bearer first");
        sent.and(&Sent::of(["second".into()]));
        assert_eq!(sent.named("https://far/a/first"), "https://far");
        assert_eq!(sent.named("https://far/a/sec%6Fnd?b"), "https://far");
        assert_eq!(sent.named("https://me:it@far/a?b#c"), "https://far/a");
        assert_eq!(format!("{sent:?}"), "Sent(2)");
    }
}
