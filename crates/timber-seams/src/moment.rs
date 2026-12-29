//! The moment a signed claim names, read as RFC 3339 text in any zone or
//! as whole seconds since the Unix epoch, the form of before
//! (a-recorded-time-is-rfc-3339-in-a-field-named-at). In memory and in a
//! JSON answer it is seconds, and a claim is signed with it as text.

use std::fmt;

use serde::de::{Deserializer, Error, Unexpected, Visitor};
use serde::Serialize;
use serde_json::Value;

use crate::utc;

struct Moment;

impl Visitor<'_> for Moment {
    type Value = u64;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a moment, as RFC 3339 text or as whole seconds since the Unix epoch")
    }

    fn visit_u64<E: Error>(self, seconds: u64) -> Result<u64, E> {
        Ok(seconds)
    }

    fn visit_i64<E: Error>(self, seconds: i64) -> Result<u64, E> {
        u64::try_from(seconds).map_err(|_| E::invalid_value(Unexpected::Signed(seconds), &self))
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<u64, E> {
        text.parse::<jiff::Timestamp>()
            .ok()
            .and_then(|at| u64::try_from(at.as_second()).ok())
            .ok_or_else(|| E::invalid_value(Unexpected::Str(text), &self))
    }
}

/// The seconds since the Unix epoch of the moment that a claim's body
/// names, for a field's `deserialize_with`.
pub fn seconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    deserializer.deserialize_any(Moment)
}

/// `text`, an RFC 3339 time in any zone, as the same moment in UTC, with
/// the fraction of a second that it gives; none for text of another form.
pub fn in_utc(text: &str) -> Option<String> {
    let (start, rest) = text.split_at_checked("yyyy-mm-ddThh:mm:ss".len())?;
    let to_the_second = start
        .bytes()
        .zip(*b"dddd-dd-ddTdd:dd:dd")
        .all(|(byte, want)| match want {
            b'd' => byte.is_ascii_digit(),
            b'T' => matches!(byte, b'T' | b't'),
            _ => byte == want,
        });
    let zone = match rest.strip_prefix('.') {
        Some(fraction) => {
            let zone = fraction.trim_start_matches(|c: char| c.is_ascii_digit());
            (zone.len() < fraction.len()).then_some(zone)?
        }
        None => rest,
    };
    let zoned = match zone.as_bytes() {
        [b'Z' | b'z'] => true,
        [b'+' | b'-', h, h2, b':', m, m2] => [h, h2, m, m2].iter().all(|d| d.is_ascii_digit()),
        _ => false,
    };
    if !to_the_second || !zoned {
        return None;
    }
    let at = text.parse::<jiff::Timestamp>().ok()?;
    Some(at.to_string())
}

/// `body` as a claim signs it: its own JSON with the member `named`, whose
/// moment is `at`, as RFC 3339 text in UTC.
pub fn timed(body: &impl Serialize, named: &str, at: u64) -> Value {
    let mut signed = serde_json::to_value(body).expect("a claim's body is plain data");
    signed[named] = utc(at).into();
    signed
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{json, Value};

    use super::*;
    use crate::{Claim, ClaimKind, Digest, FetchBody, Promotion, Revision};

    const AT: u64 = 1_766_541_480;

    #[derive(Debug, Deserialize)]
    struct Timed {
        #[serde(deserialize_with = "seconds")]
        at: u64,
    }

    fn read(at: Value) -> Option<u64> {
        serde_json::from_value::<Timed>(json!({ "at": at }))
            .ok()
            .map(|timed| timed.at)
    }

    /// One moment as text in two zones and as seconds reads the same, and
    /// so does one written as JSON text.
    #[test]
    fn claim_form_time_reads_one_moment_in_each_form() {
        for at in [
            json!("2025-12-24T01:58:00Z"),
            json!("2025-12-24T03:58:00+02:00"),
            json!("2025-12-23T20:58:00-05:00"),
            json!(AT),
        ] {
            assert_eq!(read(at.clone()), Some(AT), "{at}");
        }
        let written = r#"{"at":"2025-12-24T01:58:00Z"}"#;
        assert_eq!(serde_json::from_str::<Timed>(written).unwrap().at, AT);
    }

    #[test]
    fn claim_form_time_refuses_what_is_no_moment() {
        for at in [
            json!("yesterday"),
            json!("2025-12-24"),
            json!("2025-12-24T01:58:00"),
            json!("1766541480"),
            json!("1969-12-31T23:59:59Z"),
            json!(-1),
            json!(1.5),
            json!(null),
            json!({ "seconds": AT }),
        ] {
            assert_eq!(read(at.clone()), None, "{at}");
        }
    }

    /// A time in any zone is one moment in UTC, its fraction kept, and text
    /// that is no RFC 3339 time is none.
    #[test]
    fn names_lasting_time_of_any_zone_is_text_in_utc() {
        for (text, utc) in [
            ("2026-11-06T18:04:11Z", "2026-11-06T18:04:11Z"),
            ("2026-11-06t18:04:11z", "2026-11-06T18:04:11Z"),
            ("2026-11-06T20:04:11+02:00", "2026-11-06T18:04:11Z"),
            ("2026-11-06T13:04:11.250-05:00", "2026-11-06T18:04:11.25Z"),
        ] {
            assert_eq!(in_utc(text).as_deref(), Some(utc), "{text}");
        }
        for text in [
            "",
            "yesterday",
            "2026-11-06",
            "2026-11-06T18:04:11",
            "2026-11-06T18:04Z",
            "2026-11-06 18:04:11Z",
            "2026-11-06T18:04:11.Z",
            "2026-11-06T18:04:11+0200",
            "2026-11-06T18:04:11Z[Etc/UTC]",
            "2026-11-31T18:04:11Z",
            "2026-11-06T25:04:11Z",
            "1762452251",
            "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}Z",
        ] {
            assert_eq!(in_utc(text), None, "{text}");
        }
    }

    fn promotion() -> Value {
        json!({
            "channel": "stable",
            "component": "web",
            "to": { "version": "1.4.0", "index": Digest::of(b"index") },
            "from": null,
            "predecessor": null,
            "asker": "ci",
            "policy": { "revision": "4f2a9c1", "claims": [] },
            "at": AT,
        })
    }

    fn fetch() -> Value {
        json!({
            "ecosystem": "npm",
            "name": "left-pad",
            "version": "1.3.0",
            "upstream": "https://registry.example.com",
            "address": "https://registry.example.com/left-pad-1.3.0.tgz",
            "checksum": { "sha512": "ab".repeat(64) },
            "fetched_at": AT,
        })
    }

    fn claim(kind: ClaimKind, revision: &str, body: &Value) -> Claim {
        Claim {
            subject: Digest::of(b"index"),
            kind,
            revision: Revision::new(revision),
            build: None,
            body: body.clone(),
        }
    }

    /// A promotion and a fetch each name one moment, read in every form, and
    /// are signed with it as text in UTC and answered with it in seconds.
    #[test]
    fn names_lasting_time_is_signed_by_each_body_as_text_in_utc() {
        for at in [
            json!("2025-12-24T01:58:00Z"),
            json!("2025-12-24T03:58:00+02:00"),
            json!(AT),
        ] {
            let (mut signed, mut body) = (promotion(), promotion());
            signed["at"] = json!("2025-12-24T01:58:00Z");
            body["at"] = at.clone();
            let read = Promotion::of(&claim(ClaimKind::Promotion, "4f2a9c1", &body)).unwrap();
            assert_eq!(read.at, AT);
            let written = read.claim(Revision::new("4f2a9c1"));
            assert_eq!(
                written.payload(),
                claim(ClaimKind::Promotion, "4f2a9c1", &signed).payload()
            );
            assert_eq!(serde_json::to_value(&read).unwrap(), promotion());

            let (mut signed, mut body) = (fetch(), fetch());
            signed["fetched_at"] = json!("2025-12-24T01:58:00Z");
            body["fetched_at"] = at;
            let read = FetchBody::of(&claim(ClaimKind::Fetch, "", &body)).unwrap();
            assert_eq!(read.fetched_at, AT);
            assert_eq!(
                read.claim(Digest::of(b"index")).payload(),
                claim(ClaimKind::Fetch, "", &signed).payload()
            );
            assert_eq!(serde_json::to_value(&read).unwrap(), fetch());
        }
    }

    #[test]
    fn claim_form_time_that_is_none_makes_no_body_of_its_kind() {
        let mut body = promotion();
        body["at"] = json!("yesterday");
        assert_eq!(
            Promotion::of(&claim(ClaimKind::Promotion, "4f2a9c1", &body)),
            None
        );
        let mut body = fetch();
        body["fetched_at"] = json!("yesterday");
        assert_eq!(FetchBody::of(&claim(ClaimKind::Fetch, "", &body)), None);
    }
}
