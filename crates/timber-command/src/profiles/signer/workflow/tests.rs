//! The job's ask of its ID token, against a stand-in of its token
//! endpoint on the loopback.

use serde_json::json;

use super::*;
use crate::profiles::loopback::Loopback;

/// The bearer the stand-in job gives its token URL.
const BEARER: &str = "the job's bearer";

/// A stand-in token endpoint that answers each ask with the token
/// `a.b.c`, and the job's settings that name it.
fn endpoint() -> (Loopback, Job) {
    let endpoint = Loopback::start(|_| (200, json!({ "count": 1, "value": "a.b.c" }).to_string()));
    let url = format!("{}/token?api-version=2.0", endpoint.address());
    let job = Job::reading(move |name| match name {
        TOKEN_URL => Some(url.clone()),
        TOKEN_BEARER => Some(BEARER.into()),
        _ => None,
    });
    (endpoint, job)
}

#[test]
fn the_audience_given_is_the_one_the_token_endpoint_is_asked_with() {
    let (endpoint, job) = endpoint();
    assert_eq!(
        job.identity_token("https://cloud.example:8443"),
        Ok("a.b.c".to_string())
    );
    assert_eq!(job.identity_token(AUDIENCE), Ok("a.b.c".to_string()));
    let asked = endpoint.asked_at("/token");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(
        asked[0].query("audience"),
        Some("https://cloud.example:8443")
    );
    assert_eq!(asked[1].query("audience"), Some("sigstore"));
    for ask in &asked {
        assert_eq!(ask.method, "GET");
        assert!(ask.body.is_empty(), "{ask:?}");
        assert_eq!(ask.query("api-version"), Some("2.0"));
        assert_eq!(
            ask.header("authorization"),
            Some(format!("bearer {BEARER}").as_str())
        );
    }
}

#[test]
fn a_token_endpoint_that_refuses_is_told_by_its_status_alone() {
    for (status, told) in [
        (403, "it answered 403 Forbidden"),
        (500, "it answered 500 Internal Server Error"),
    ] {
        let body = json!({ "message": "no token", "asked": BEARER }).to_string();
        let endpoint = Loopback::start(move |_| (status, body.clone()));
        let url = format!("{}/token?api-version=2.0", endpoint.address());
        let job = Job::reading(move |name| match name {
            TOKEN_URL => Some(url.clone()),
            TOKEN_BEARER => Some(BEARER.into()),
            _ => None,
        });
        assert_eq!(
            job.identity_token(AUDIENCE),
            Err(Unasked::Unreadable(told.into()))
        );
    }
}

#[test]
fn a_job_that_gives_no_token_url_names_the_setting_and_reaches_nothing() {
    let job = Job::reading(|name| (name == TOKEN_BEARER).then(|| BEARER.to_string()));
    assert_eq!(job.gives_token(), Err(Unasked::NotSet(TOKEN_URL)));
    assert_eq!(
        job.identity_token("https://cloud.example"),
        Err(Unasked::NotSet(TOKEN_URL))
    );
    let words = Unasked::NotSet(TOKEN_URL).to_string();
    assert_eq!(
        words,
        "the job gives no ID token, since ACTIONS_ID_TOKEN_REQUEST_URL is not set, as outside \
         GitHub Actions or in a job without the id-token: write permission"
    );
}

// Requirement: A signature whose service is unreached or busy is made again

/// A failure of a service's client to reach it.
fn unreached() -> Box<dyn std::error::Error + Send + Sync> {
    Box::new(std::io::Error::other("operation timed out"))
}

#[test]
fn a_service_unreached_or_busy_is_tried_again_and_a_refusal_is_not() {
    use sigstore_sign::{fulcio, rekor, tsa, Error};
    assert!(tried_again(&Error::Rekor(rekor::Error::Transport(
        unreached()
    ))));
    assert!(tried_again(&Error::Fulcio(fulcio::Error::Transport(
        unreached()
    ))));
    assert!(tried_again(&Error::Tsa(tsa::Error::Transport(unreached()))));
    for status in [429, 502, 503, 504] {
        let message = String::new();
        assert!(tried_again(&Error::Rekor(rekor::Error::Status {
            status,
            message: message.clone()
        })));
        assert!(tried_again(&Error::Fulcio(fulcio::Error::Status {
            status,
            message: message.clone()
        })));
        assert!(tried_again(&Error::Tsa(tsa::Error::Status {
            status,
            message
        })));
    }
    for status in [400, 401, 403, 409, 422, 500] {
        let message = String::new();
        assert!(
            !tried_again(&Error::Rekor(rekor::Error::Status {
                status,
                message: message.clone()
            })),
            "the log's {status} was tried again"
        );
        assert!(
            !tried_again(&Error::Fulcio(fulcio::Error::Status { status, message })),
            "the certificate authority's {status} was tried again"
        );
    }
    assert!(!tried_again(&Error::Rekor(rekor::Error::InvalidResponse(
        "no entry".into()
    ))));
    assert!(!tried_again(&Error::Fulcio(
        fulcio::Error::InvalidResponse("no certificate".into())
    )));
}
