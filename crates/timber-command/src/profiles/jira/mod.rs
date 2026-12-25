//! Jira Cloud as timber asks it: one request over HTTPS and its answer, for
//! the target that keeps a version there and the telling of a deploy alike
//! (each-seam-is-reached-through-one-interface). It knows two hosts, the
//! site that the policy names and [`API`], and a [`Key`] goes to those that
//! it was made for and to no other: no redirect is followed. The body of an
//! answer is read here alone, so each word said of one goes through what
//! was [sent](Sent) (no-tool-repeats-a-secret-or-a-private-name).
//!
//! Jira's documentation is read at
//! <https://developer.atlassian.com/cloud/jira/platform/rest/v3/> and
//! <https://developer.atlassian.com/cloud/jira/software/integrate-jsw-cloud-with-onpremises-tools/>.

#[cfg(test)]
pub(crate) mod stand_in;
#[cfg(test)]
mod tests;

use std::time::Duration;

use base64::Engine as _;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use timber_seams::Secret;
use ureq::http::{Method, Request, StatusCode};

use crate::credentials::sign_in::trimmed;
use crate::profiles::sent::{one_line, status_line, Sent};

/// The host of Atlassian's own, which every site is asked through by the id
/// of its cloud.
pub(crate) const API: &str = "api.atlassian.com";

/// Two texts of one credential, `<one>:<other>`, as an entry of an
/// installation's place holds them.
pub(crate) struct Credential {
    one: String,
    other: String,
}

impl Credential {
    /// The credential that `secret` holds, split at its first `:`; or that
    /// it is not of the `form` named, in words with none of its text.
    pub fn read(secret: &Secret, form: &str) -> Result<Credential, String> {
        let text = trimmed(secret.as_bytes());
        std::str::from_utf8(text.as_bytes())
            .ok()
            .and_then(|text| text.split_once(':'))
            .filter(|(one, other)| !one.is_empty() && !other.is_empty())
            .map(|(one, other)| Credential {
                one: one.into(),
                other: other.into(),
            })
            .ok_or_else(|| format!("it is not of the form {form}"))
    }

    /// Both sides as one text in the form that basic credentials take.
    fn encoded(&self) -> String {
        base64::engine::general_purpose::STANDARD.encode(self.text())
    }

    fn text(&self) -> String {
        format!("{}:{}", self.one, self.other)
    }

    fn sent(&self) -> Sent {
        Sent::of([
            self.text(),
            self.encoded(),
            self.one.clone(),
            self.other.clone(),
        ])
    }

    /// The key of an account, sent with each request as basic credentials, to
    /// `site` and [`API`] alone.
    pub fn basic(&self, site: &str) -> Key {
        Key {
            hosts: vec![site.into(), API.into()],
            authorization: format!("Basic {}", self.encoded()),
            sent: self.sent(),
        }
    }
}

/// What a request is let in by, and the hosts that it may reach.
pub(crate) struct Key {
    hosts: Vec<String>,
    authorization: String,
    sent: Sent,
}

impl Key {
    /// `text`, read from an answer that was taken, as timber says it: other
    /// words in its place where it repeats the key.
    pub fn shown(&self, text: &str) -> String {
        let repeats = self.sent.withheld_in(StatusCode::OK, text);
        repeats.map_or_else(
            || one_line(text),
            |_| "a text that repeats the credential, which is not shown".into(),
        )
    }
}

/// One request.
pub(crate) struct Ask<'a> {
    pub method: Method,
    pub host: &'a str,
    /// The path, and the query where it has one.
    pub path: &'a str,
    pub key: Option<&'a Key>,
    pub body: Option<Value>,
    /// When the answer is over.
    pub within: Duration,
}

/// What Jira answered to one request.
#[derive(Debug)]
pub(crate) struct Answered {
    status: StatusCode,
    body: Vec<u8>,
    sent: Sent,
}

impl Answered {
    pub fn status(&self) -> u16 {
        self.status.as_u16()
    }

    /// Whether Jira took the request.
    pub fn is_taken(&self) -> bool {
        self.status.is_success()
    }

    /// The status and Jira's own words on one line, or the status alone
    /// where the answer gives none or repeats the credential.
    pub fn said(&self) -> String {
        if let Some(unshown) = self.sent.withheld(self.status, &self.body) {
            return unshown;
        }
        let status = status_line(self.status);
        match words(&self.body) {
            Some(words) => format!("{status}: {words}"),
            None => status,
        }
    }

    /// The body as JSON of the form `T`, or why it is not.
    pub fn read<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_slice(&self.body).map_err(|e| {
            self.sent
                .withheld(self.status, &self.body)
                .unwrap_or_else(|| {
                    let status = status_line(self.status);
                    format!("{status}, and the answer is of another form than Jira's: {e}")
                })
        })
    }
}

/// The words of an answer that is not the one asked for, as each of Jira's
/// interfaces writes them: `errorMessages` and `errors`, `message`, or a list
/// of messages.
fn words(body: &[u8]) -> Option<String> {
    fn said(value: &Value) -> Vec<String> {
        match value {
            Value::String(text) => vec![text.clone()],
            Value::Array(items) => items.iter().flat_map(said).collect(),
            Value::Object(object) => object
                .get("message")
                .and_then(Value::as_str)
                .map(|text| vec![text.to_string()])
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }
    let answer: Value = serde_json::from_slice(body).ok()?;
    let mut words = said(&answer["errorMessages"]);
    match &answer["errors"] {
        Value::Object(errors) => {
            words.extend(errors.iter().flat_map(|(key, value)| {
                said(value).into_iter().map(move |e| format!("{key}: {e}"))
            }))
        }
        errors => words.extend(said(errors)),
    }
    if !answer.is_string() {
        words.extend(said(&answer));
    }
    let words = one_line(&words.join("; "));
    (!words.is_empty()).then_some(words)
}

/// The connection to Jira.
pub struct Client {
    agent: ureq::Agent,
    /// The address of a test's [stand-in](stand_in), which each host is
    /// asked at by its name.
    #[cfg(test)]
    over: Option<String>,
}

impl Client {
    pub fn new() -> Client {
        Client {
            agent: agent(),
            #[cfg(test)]
            over: None,
        }
    }

    /// The client of a test, which asks the stand-in at `base` for each host.
    #[cfg(test)]
    pub fn over(base: &str) -> Client {
        Client {
            agent: agent(),
            over: Some(base.into()),
        }
    }

    /// The address that a request to `host` for `path` goes to.
    #[cfg(not(test))]
    fn address(&self, host: &str, path: &str) -> String {
        format!("https://{host}{path}")
    }

    #[cfg(test)]
    fn address(&self, host: &str, path: &str) -> String {
        let base = self.over.as_ref();
        let base = base.expect("a test asked Jira itself; make its client over a stand-in");
        format!("{base}/{host}{path}")
    }

    /// What Jira answers to `ask`, whatever its status; or, where no answer
    /// was read, why, with the address named.
    pub(crate) fn ask(&self, ask: &Ask<'_>) -> Result<Answered, String> {
        self.sent(ask, ask.key.map(|key| key.sent.clone()).unwrap_or_default())
    }

    /// [`Client::ask`] of a request that carries `sent`.
    fn sent(&self, ask: &Ask<'_>, sent: Sent) -> Result<Answered, String> {
        let Ask { host, path, .. } = ask;
        let named = sent.named(&format!("https://{host}{path}"));
        if ask
            .key
            .is_some_and(|key| !key.hosts.iter().any(|to| to == host))
        {
            return Err(format!("{named}: its host is none that the key is sent to"));
        }
        if ask.within.is_zero() {
            return Err(format!("{named}: no time is left to ask it"));
        }
        match self.exchange(ask) {
            Ok((status, body)) => Ok(Answered { status, body, sent }),
            Err(e) => {
                // An address in the words is one that an answer gave.
                let why = match e {
                    ureq::Error::BadUri(_) => "the address cannot be asked".to_string(),
                    ureq::Error::Protocol(_) => "the answer is none of HTTP".into(),
                    e => one_line(&e.to_string()),
                };
                Err(format!("{named}: {why}"))
            }
        }
    }

    fn exchange(&self, ask: &Ask<'_>) -> Result<(StatusCode, Vec<u8>), ureq::Error> {
        let mut request = Request::builder()
            .method(ask.method.clone())
            .uri(self.address(ask.host, ask.path))
            .header("accept", "application/json");
        if let Some(key) = ask.key {
            request = request.header("authorization", &key.authorization);
        }
        let mut response = match &ask.body {
            Some(body) => {
                let request = request.header("content-type", "application/json");
                self.run(request.body(body.to_string().into_bytes())?, ask.within)?
            }
            None => self.run(request.body(())?, ask.within)?,
        };
        let body = response.body_mut().read_to_vec()?;
        Ok((response.status(), body))
    }

    fn run<S: ureq::AsSendBody>(
        &self,
        request: Request<S>,
        within: Duration,
    ) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
        let request = self.agent.configure_request(request);
        self.agent.run(request.timeout_global(Some(within)).build())
    }

    /// The id of the cloud that `site` is, which the site tells anyone.
    pub fn cloud_id(&self, site: &str, within: Duration) -> Result<String, String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Tenant {
            cloud_id: String,
        }
        let answered = self.ask(&Ask {
            method: Method::GET,
            host: site,
            path: "/_edge/tenant_info",
            key: None,
            body: None,
            within,
        })?;
        let named = format!("the cloud id of {site}");
        if !answered.is_taken() {
            return Err(format!("{named}: {}", answered.said()));
        }
        let Tenant { cloud_id } = answered.read().map_err(|e| format!("{named}: {e}"))?;
        // It becomes a part of a path that a key is sent to.
        let id = |b: u8| b.is_ascii_alphanumeric() || b"-_".contains(&b);
        match !cloud_id.is_empty() && cloud_id.bytes().all(id) {
            true => Ok(cloud_id),
            false => Err(format!("{named}: the site answered none")),
        }
    }

    /// A key made with `credential`, the id and the secret of a client of the
    /// site's, which [`API`] alone is sent and which ends by itself in some
    /// minutes. It holds back `over` too, the token that Jira took no more,
    /// where there was one, since an answer can still repeat that.
    pub(crate) fn token(
        &self,
        credential: &Credential,
        over: Option<&Key>,
        within: Duration,
    ) -> Result<Key, String> {
        #[derive(Deserialize)]
        struct Token {
            access_token: String,
        }
        const NAMED: &str = "the token for deployments";
        let ask = Ask {
            method: Method::POST,
            host: API,
            path: "/oauth/token",
            key: None,
            body: Some(json!({
                "audience": API,
                "grant_type": "client_credentials",
                "client_id": credential.one,
                "client_secret": credential.other,
            })),
            within,
        };
        let mut sent = credential.sent();
        if let Some(over) = over {
            sent.and(&over.sent);
        }
        let answered = self.sent(&ask, sent.clone())?;
        if !answered.is_taken() {
            return Err(format!("{NAMED}: {}", answered.said()));
        }
        // With no word of the answer's, which can be a token under another
        // name.
        let token = answered
            .read()
            .ok()
            .map(|Token { access_token }| access_token);
        let token = token.filter(|token| !token.is_empty());
        let token = token.ok_or_else(|| {
            let status = status_line(answered.status);
            format!("{NAMED}: {status}, and the answer holds no token")
        })?;
        sent.and(&Sent::of([token.clone()]));
        Ok(Key {
            hosts: vec![API.into()],
            authorization: format!("Bearer {token}"),
            sent,
        })
    }
}

/// The agent that each request goes through. A status is an answer, a
/// redirect among them, so no key follows one.
fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0);
    // A test asks its own stand-in, through no proxy.
    #[cfg(test)]
    let config = config.proxy(None);
    ureq::Agent::new_with_config(config.build())
}
