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
