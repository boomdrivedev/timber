//! The moment a signed claim names, read as RFC 3339 text in any zone or
//! as whole seconds since the Unix epoch, the form of before
//! (a-recorded-time-is-rfc-3339-in-a-field-named-at). In memory it is
//! seconds, and timber still writes it as seconds.

use std::fmt;

use serde::de::{Deserializer, Error, Unexpected, Visitor};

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

    /// A promotion and a fetch each name one moment in every form, and are
    /// written with it in seconds, byte for byte as before.
    #[test]
    fn claim_form_time_is_written_by_each_body_as_before() {
        for at in ["2025-12-24T01:58:00Z", "2025-12-24T03:58:00+02:00"] {
            let (before, mut body) = (promotion(), promotion());
            body["at"] = json!(at);
            let read = Promotion::of(&claim(ClaimKind::Promotion, "4f2a9c1", &body)).unwrap();
            assert_eq!(read.at, AT);
            let written = read.claim(Revision::new("4f2a9c1"));
            assert_eq!(
                written.payload(),
                claim(ClaimKind::Promotion, "4f2a9c1", &before).payload()
            );

            let (before, mut body) = (fetch(), fetch());
            body["fetched_at"] = json!(at);
            let read = FetchBody::of(&claim(ClaimKind::Fetch, "", &body)).unwrap();
            assert_eq!(read.fetched_at, AT);
            assert_eq!(
                read.claim(Digest::of(b"index")).payload(),
                claim(ClaimKind::Fetch, "", &before).payload()
            );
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
