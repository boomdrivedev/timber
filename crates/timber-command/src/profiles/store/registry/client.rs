//! The request path: a request sent as asked and its answer read whole,
//! a 4xx or 5xx answered as a response so the registry's words reach the
//! caller verbatim (absent-refused-and-unreadable-are-three-answers), but
//! for an answer that repeats the credential, told by its status alone; a
//! request the registry challenges answered once with the host's Docker
//! credential, reached at that moment through the host's Docker
//! configuration and the helper it names, as `Basic` or as a `Bearer`
//! token asked of the challenge's realm: a read for
//! `repository:<repository>:pull`, a delete for
//! `repository:<repository>:pull,delete`,
//! and any other write, any method but `GET`, `HEAD` and `DELETE`, for
//! `repository:<repository>:pull,push`, whatever the challenge names, as
//! a registry that names `pull` alone for a write would answer a token
//! that cannot push, and one that names another repository would answer a
//! token for that one (timber-keeps-no-credential,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed;
//! the-registry-store-on-githubs-registry-asks-to-pull-and-push).
//! `service` is the challenge's either way. What authorizes the next
//! request to each repository is held in memory by the one handle and
//! written nowhere, so a token scoped to one repository is kept beside
//! another's. The login goes to the registry's own host alone and to the
//! realm that this host names, as `login` holds each address to. The client
//! of the cloud's own registry, where a job's or a host's sign-in marks it
//! hosted, reads no Docker configuration: its credential is the job's
//! identity token for the cloud's origin, or the host's registry statement
//! for it, asked at each challenge and sent only to a realm that is at that
//! origin too, and a `Basic` challenge is answered with none
//! ([`super::hosted`]). The client of a run's push takes the login that the
//! run's own Docker configuration holds, and runs no helper.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine as _;
use docker_credential::{CredentialRetrievalError, DockerCredential};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use serde_json::json;
use timber_seams::{Digest, SeamError, SeamResult, Source, Why};
use ureq::http::{HeaderMap, Method, Request, StatusCode, Uri};
use ureq::ResponseExt as _;

use super::hosted::{none_given, Attached, Hosted};
use crate::profiles::run::{hour, Tool};
use crate::profiles::sent::{status_line, Sent};
use crate::profiles::store::oci::{self, Referrers};
use crate::profiles::store::registry::login::Home;
use crate::profiles::store::End;

/// What the registry answered: its status, headers and whole body. The body
/// is read here alone: a reader takes a type from it, and every word made of
/// it goes through [`Answered::told`].
#[derive(Debug)]
pub(super) struct Answered {
    pub status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
    /// The credential that the request was sent with.
    sent: Sent,
    /// The first address not the registry's own that the answer came from or
    /// through, as a redirect leads to one; none where the registry's own
    /// host gave it.
    elsewhere: Option<Address>,
    /// What is said before the words of a refusal where a sign-in was asked
    /// and none was given.
    unsigned: Option<String>,
}

impl Answered {
    /// The header `name`, where the registry gave it as text. It is read
    /// here alone, so an address in one is taken as an [`Address`].
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// The digest that the registry names what it answered by.
    pub(super) fn content_digest(&self) -> Option<Digest> {
        let digest = self.header("docker-content-digest")?;
        Digest::parse(digest).ok()
    }

    /// The media type that the registry gives, less its parameters.
    pub(super) fn content_type(&self) -> Option<String> {
        let given = self.header("content-type")?;
        Some(given.split(';').next().unwrap_or(given).trim().to_string())
    }

    /// What is said in place of [`Answered::content_type`] where the header
    /// that gives it holds the credential that was sent.
    pub(super) fn type_withheld(&self) -> Option<String> {
        self.withheld_in(self.header("content-type")?)
    }

    /// The length that the registry gives.
    pub(super) fn content_length(&self) -> Option<u64> {
        self.header("content-length")?.parse().ok()
    }

    /// The largest part that the registry takes in one request of the upload
    /// that it opened. None where it names none, and where what it names is
    /// no count of bytes over 0, so it says of no file that it is too large.
    pub(super) fn largest_part(&self) -> Option<u64> {
        self.part("oci-chunk-max-length")
    }

    /// The least that each part but the last holds, read as
    /// [`Answered::largest_part`] reads the largest.
    pub(super) fn least_part(&self) -> Option<u64> {
        self.part("oci-chunk-min-length")
    }

    fn part(&self, name: &str) -> Option<u64> {
        let length = self.header(name)?.trim().parse().ok();
        length.filter(|length| *length > 0)
    }

    /// Whether the registry says that it lists the manifest put among its
    /// subject's referrers.
    pub(super) fn lists_subject(&self) -> bool {
        self.header("oci-subject").is_some()
    }

    /// The registry's own words: its body, or its status line where the
    /// body is empty, as for a `HEAD`.
    ///
    /// Where a sign-in was asked and none was given, what says so stands
    /// before them.
    pub(super) fn words(&self) -> String {
        let words = self.told(match self.body.is_empty() {
            true => self.status_line(),
            false => String::from_utf8_lossy(&self.body).into_owned(),
        });
        match &self.unsigned {
            Some(unsigned) => format!("{unsigned}: {words}"),
            None => words,
        }
    }

    /// `words` made of the answer, or of what was read from it, as timber
    /// says them: what [`Answered::withheld`] says in their place where the
    /// answer repeats the credential.
    pub(super) fn told(&self, words: String) -> String {
        self.withheld().unwrap_or(words)
    }

    /// What is said in place of every word of an answer that holds the
    /// credential it was sent, as its body is written or in a string or a
    /// member's name of its JSON once the escapes are read: its status alone
    /// (no-tool-repeats-a-secret-or-a-private-name). None where it holds
    /// none.
    pub(super) fn withheld(&self) -> Option<String> {
        self.sent.withheld(self.status, &self.body)
    }

    /// What is said in place of `text`, read from an answer that was taken,
    /// where `text` itself holds the credential; none where it holds none,
    /// whatever the rest of the answer holds.
    pub(super) fn withheld_in(&self, text: &str) -> Option<String> {
        self.sent.withheld_in(self.status, text)
    }

    fn status_line(&self) -> String {
        status_line(self.status)
    }

    /// The body as JSON of the form `T`, or why it is not.
    pub(super) fn json<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_slice(&self.body).map_err(|e| self.told(e.to_string()))
    }

    /// The bytes that the manifest answered names where it is a cache
    /// manifest, as [`oci::cached`] reads them.
    pub(super) fn cached(&self) -> Result<Option<Digest>, String> {
        oci::cached(&self.body).map_err(|words| self.told(words))
    }

    /// When the cache manifest answered was put, as [`oci::cache_pushed`]
    /// reads it.
    pub(super) fn cache_pushed(&self) -> Result<Option<u64>, String> {
        oci::cache_pushed(&self.body).map_err(|words| self.told(words))
    }

    /// The referrers index answered.
    pub(super) fn referrers(&self) -> Result<Referrers, String> {
        Referrers::parse(&self.body).map_err(|words| self.told(words))
    }

    /// The digest of the body.
    pub(super) fn digest(&self) -> Digest {
        Digest::of(&self.body)
    }

    /// The body, once it is found to be the bytes of `digest`, so it holds
    /// nothing of the registry's own; the digest that it has otherwise.
    pub(super) fn bytes_of(self, digest: &Digest) -> Result<Vec<u8>, Digest> {
        match self.digest() {
            answered if &answered == digest => Ok(self.body),
            answered => Err(answered),
        }
    }
}

/// An address that is asked, whether timber made it or a header of an answer
/// gave it. Its text is read here alone, to ask it, and it is no text to any
/// other: an answer names it by [`Client::named`], since a query, a user or
/// a path can hold a secret (no-tool-repeats-a-secret-or-a-private-name).
pub(super) struct Address(String);

impl std::fmt::Debug for Address {
    /// That it is one, and none of its text.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Address")
    }
}

impl Address {
    /// `location`, or what it names at `origin` where it gives no host.
    pub(super) fn under(origin: &str, location: &str) -> Address {
        Address(
            if location.starts_with("http://") || location.starts_with("https://") {
                location.to_string()
            } else if location.starts_with('/') {
                format!("{origin}{location}")
            } else {
                format!("{origin}/{location}")
            },
        )
    }

    /// This address with `query` after the query that it has.
    pub(super) fn asking(&self, query: &str) -> Address {
        let sep = if self.0.contains('?') { '&' } else { '?' };
        Address(format!("{}{sep}{query}", self.0))
    }

    /// This address as a request to it reads it; none where it cannot be
    /// asked.
    fn uri(&self) -> Option<Uri> {
        self.0.parse().ok()
    }
}

/// The URL a `Link` header names as the next page.
fn next(link: &str) -> Option<String> {
    link.split(',').find_map(|part| {
        let (target, params) = part.split_once(';')?;
        params
            .split(';')
            .any(|p| p.trim().replace(' ', "") == "rel=\"next\"")
            .then(|| {
                target
                    .trim()
                    .trim_start_matches('<')
                    .trim_end_matches('>')
                    .to_string()
            })
    })
}

/// The host's Docker configuration file: under `named`, what `DOCKER_CONFIG`
/// holds, or under `home` where that is not set or is empty, as Docker
/// itself takes it.
fn configuration(named: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let dir = match named.filter(|named| !named.is_empty()) {
        Some(named) => PathBuf::from(named),
        None => PathBuf::from(home?).join(".docker"),
    };
    Some(dir.join("config.json"))
}

/// A challenge a registry answers a request with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Challenge {
    Basic,
    Bearer {
        realm: String,
        service: Option<String>,
        scope: Option<String>,
    },
}

/// The challenge a `WWW-Authenticate` header holds: `Basic`, or `Bearer`
/// with its realm and the service and scope it names; none for another
/// scheme or a header that is not well formed.
pub(super) fn challenge(header: &str) -> Option<Challenge> {
    let header = header.trim();
    let (scheme, rest) = header.split_once(' ').unwrap_or((header, ""));
    let params = params(rest)?;
    let param = |key: &str| {
        params
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.clone())
    };
    if scheme.eq_ignore_ascii_case("basic") {
        Some(Challenge::Basic)
    } else if scheme.eq_ignore_ascii_case("bearer") {
        Some(Challenge::Bearer {
            realm: param("realm").filter(|r| !r.is_empty())?,
            service: param("service"),
            scope: param("scope"),
        })
    } else {
        None
    }
}

/// A challenge's parameters, `key=token` or `key="quoted"` separated by
/// commas, a comma inside quotes kept; none when they are not well
/// formed.
fn params(text: &str) -> Option<Vec<(String, String)>> {
    let mut params = Vec::new();
    let mut chars = text.chars().peekable();
    loop {
        while chars.peek().is_some_and(|c| *c == ',' || c.is_whitespace()) {
            chars.next();
        }
        if chars.peek().is_none() {
            return Some(params);
        }
        let key: String =
            std::iter::from_fn(|| chars.next_if(|c| *c != '=' && *c != ',')).collect();
        let key = key.trim().to_string();
        if key.is_empty() || key.contains(char::is_whitespace) || chars.next() != Some('=') {
            return None;
        }
        let mut value = String::new();
        if chars.peek() == Some(&'"') {
            chars.next();
            loop {
                match chars.next()? {
                    '"' => break,
                    '\\' => value.push(chars.next()?),
                    c => value.push(c),
                }
            }
        } else {
            value = std::iter::from_fn(|| chars.next_if(|c| *c != ',')).collect();
            value = value.trim().to_string();
        }
        params.push((key, value));
    }
}

/// A value written into a URL's query.
pub(super) fn encoded(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Whether `error` is the connection closing under a request, the far
/// side gone before the whole answer arrived.
fn closed(error: &ureq::Error) -> bool {
    use std::io::ErrorKind;
    matches!(error, ureq::Error::Io(e) if matches!(
        e.kind(),
        ErrorKind::UnexpectedEof
            | ErrorKind::ConnectionReset
            | ErrorKind::ConnectionAborted
            | ErrorKind::BrokenPipe
    ))
}

/// The agent every request goes through: ureq's own, which connects over
/// TCP and TLS.
#[cfg(not(test))]
fn agent(config: ureq::config::ConfigBuilder<ureq::typestate::AgentScope>) -> ureq::Agent {
    ureq::Agent::new_with_config(config.build())
}

/// The agent of a unit test, which connects only to the hosts the test
/// serves in its own process, and through no proxy
/// (logic-is-tested-as-units-and-few-tests-run-the-binary).
#[cfg(test)]
fn agent(config: ureq::config::ConfigBuilder<ureq::typestate::AgentScope>) -> ureq::Agent {
    ureq::Agent::with_parts(
        config.proxy(None).build(),
        super::served::Served,
        super::served::Unresolved,
    )
}

/// A token a realm answers.
#[derive(Deserialize)]
struct Token {
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    access_token: Option<String>,
}

/// The connection to one registry host: the agent, the host the
/// credential is the host's for, what authorizes the next request to
/// each repository it has been answered for, and the job's or the attached
/// host's sign-in where the host is the cloud's own registry's.
pub(super) struct Client {
    agent: ureq::Agent,
    host: String,
    /// The registry's own host, as each address is held to it.
    home: Home,
    source: Source,
    authorization: RefCell<BTreeMap<String, String>>,
    hosted: OnceCell<Hosted>,
    /// The sign-in of a reader on an attached host, which gives `hosted` at
    /// a challenge that names the cloud's realm.
    attached: Option<Attached>,
    /// The folder of the Docker configuration that alone gives the login,
    /// with no helper run, where a pool's run gives it.
    run: Option<PathBuf>,
    /// Each credential that a request was sent with, in each form that its
    /// reader can give it back in, which no address in an answer holds. It
    /// is over with the client, as `authorization` is.
    sent: RefCell<Sent>,
    /// When each request, and each run of a credential helper, is over.
    pub(super) end: End,
}

impl Client {
    pub(super) fn new(host: &str, source: &Source) -> Client {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .save_redirect_history(true);
        Client {
            agent: agent(config),
            host: host.to_string(),
            home: Home::new(host),
            source: source.clone(),
            authorization: RefCell::new(BTreeMap::new()),
            hosted: OnceCell::new(),
            attached: None,
            run: None,
            sent: RefCell::default(),
            end: End::default(),
        }
    }

    /// The registry's scheme, host and port.
    pub(super) fn origin(&self) -> &str {
        self.home.origin()
    }

    /// The refusal of what the registry named, in `words`.
    fn barred(&self, words: String) -> SeamError {
        let words = format!("the registry {} {words}", self.host);
        SeamError::refused(&self.source, Why::Said, Some(words))
    }

    /// How every answer names `address`: its scheme, host, port and path, and
    /// never a user, a password, a query or a fragment; without the path too
    /// where that holds a credential that was sent, as it is or as an address
    /// encodes it (no-tool-repeats-a-secret-or-a-private-name).
    pub(super) fn named(&self, address: &Address) -> String {
        self.sent.borrow().named(&address.0)
    }

    /// The words of `error`, in which an address that could not be asked is
    /// named as [`Client::named`] names one.
    fn failed(&self, error: &ureq::Error) -> String {
        const LOCATION: &str = "location header is malformed: ";
        match error {
            ureq::Error::BadUri(_) => "the address cannot be asked".into(),
            ureq::Error::Protocol(protocol) => {
                let words = protocol.to_string();
                match words.strip_prefix(LOCATION) {
                    Some(given) => format!("{LOCATION}{}", self.named(&Address(given.into()))),
                    None => error.to_string(),
                }
            }
            _ => error.to_string(),
        }
    }

    /// The client signing in as the job or the host at the cloud's own
    /// registry where `hosted` is given, and through the host's Docker configuration
    /// otherwise.
    pub(super) fn signing_in(&mut self, hosted: Option<Hosted>) {
        self.hosted = hosted.map(OnceCell::from).unwrap_or_default();
    }

    /// The client of a reader on an attached host, where it is given.
    pub(super) fn attached(&mut self, attached: Option<Attached>) {
        self.attached = attached;
    }

    /// The client taking the login that the Docker configuration in `run`
    /// holds for the registry, and no other, where it is given.
    pub(super) fn taking_a_runs_login(&mut self, run: Option<PathBuf>) {
        self.run = run;
    }

    /// The address that the `Location` of `answered` gives, at the registry
    /// where it names no host; none where it gives none, and refused where
    /// another host than the registry's own gave it.
    pub(super) fn location(&self, answered: &Answered) -> SeamResult<Option<Address>> {
        self.next_address(answered, answered.header("location"))
    }

    /// The address that the `Link` of `answered` gives as the next page's, as
    /// [`Client::location`] reads one.
    pub(super) fn next_page(&self, answered: &Answered) -> SeamResult<Option<Address>> {
        let next = answered.header("link").and_then(next);
        self.next_address(answered, next.as_deref())
    }

    /// The address `given` by a header of `answered` to be asked next.
    fn next_address(
        &self,
        answered: &Answered,
        given: Option<&str>,
    ) -> SeamResult<Option<Address>> {
        let Some(given) = given else {
            return Ok(None);
        };
        let Some(elsewhere) = &answered.elsewhere else {
            return Ok(Some(Address::under(self.origin(), given)));
        };
        let given = Address(given.to_string());
        let named = match given.uri().is_some_and(|uri| uri.host().is_some()) {
            true => self.named(&given),
            false => "a path".into(),
        };
        Err(self.barred(format!(
            "sent the request on to {}, and the answer names {named} as the next address to ask; \
             that address is taken only from an answer of the registry's own host, so set the \
             registry to answer the request itself",
            self.named(elsewhere)
        )))
    }

    /// `method` of `url`, a request for `repository`, with `headers` and
    /// `body`, answered as the registry answered it; a challenge answered
    /// once with the host's credential and the request sent once more,
    /// what authorized it kept under `repository` as the caller names it,
    /// never as read back from `url`, whose path a repository's own may
    /// hold an operation's word in. An address that is not the registry's
    /// own, as an upload's can be, is asked with no credential, whatever it
    /// answers, and refused where the registry may not name it. Unreadable
    /// naming `url` in the client's words where no connection is made or the
    /// answer cannot be read.
    pub(super) fn send(
        &self,
        repository: &str,
        method: Method,
        url: &Address,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> SeamResult<Answered> {
        if let Some(other) = url.uri().filter(|uri| !self.home.holds(uri)) {
            return match self.home.bars(&other) {
                Some(why) => Err(self.barred(format!(
                    "names {} as the next address to ask, {why}",
                    self.named(url)
                ))),
                None => self.once(&method, url, headers, body, None),
            };
        }
        let held = self.authorization.borrow().get(repository).cloned();
        let mut first = self.once(&method, url, headers, body, held.as_deref())?;
        if first.status != StatusCode::UNAUTHORIZED {
            return Ok(first);
        }
        let Some(challenge) = first.header("www-authenticate").and_then(challenge) else {
            return Ok(first);
        };
        if let Challenge::Bearer { realm, .. } = &challenge {
            self.may_name(realm, first.elsewhere.as_ref())?;
        }
        let (authorization, unsigned) = self.authorize(&challenge, &method, repository)?;
        let Some(authorization) = authorization else {
            first.unsigned = unsigned;
            return Ok(first);
        };
        self.authorization
            .borrow_mut()
            .insert(repository.to_string(), authorization.clone());
        let mut second = self.once(&method, url, headers, body, Some(&authorization))?;
        if [StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN].contains(&second.status) {
            second.unsigned = unsigned;
        }
        Ok(second)
    }

    /// Refused where the login may not go to `realm`, which a 401 names: one
    /// that the registry may not name, or one that is named by an answer from
    /// `elsewhere` than the registry's own host.
    fn may_name(&self, realm: &str, elsewhere: Option<&Address>) -> SeamResult<()> {
        let realm = Address(realm.to_string());
        let named = self.named(&realm);
        if let Some(elsewhere) = elsewhere {
            return Err(self.barred(format!(
                "sent the request on to {}, and the answer names {named} as the realm of a \
                 token; the login goes only to a realm that the registry's own host names over \
                 https, so set the registry to answer the request itself, or to send it on to an \
                 address that needs no login",
                self.named(elsewhere)
            )));
        }
        let why = realm.uri().and_then(|uri| match self.home.holds(&uri) {
            true => None,
            false => self.home.bars(&uri),
        });
        match why {
            Some(why) => {
                Err(self.barred(format!("names {named} as the realm of its token, {why}")))
            }
            None => Ok(()),
        }
    }

    /// `method` of `url`, a request to another service than the registry,
    /// as GitHub's API, sent as asked with `authorization` where given and
    /// no challenge answered, its answer read whole
    /// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
    pub(super) fn plain(
        &self,
        method: Method,
        url: &Address,
        headers: &[(&str, &str)],
        authorization: Option<&str>,
    ) -> SeamResult<Answered> {
        self.once(&method, url, headers, None, authorization)
    }

    /// The token the host's Docker credential for the registry holds,
    /// reached now and kept nowhere: its password, or its identity token;
    /// none where the host holds no credential for the registry
    /// (timber-keeps-no-credential;
    /// the-registry-store-checks-a-tag-before-and-after-its-put).
    pub(super) fn token(&self) -> SeamResult<Option<String>> {
        Ok(self.credential()?.map(|credential| match credential {
            DockerCredential::UsernamePassword(_, password) => password,
            DockerCredential::IdentityToken(token) => token,
        }))
    }

    /// `method` of `url` sent and its answer read whole. A read, `GET` or
    /// `HEAD`, whose connection closed before its whole answer arrived,
    /// as a kept connection the far side closed while it idled does, is
    /// sent once more on a new connection, the redirect it follows too; a
    /// write is never sent again. Unreadable naming `url` in the client's
    /// words otherwise.
    fn once(
        &self,
        method: &Method,
        url: &Address,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        authorization: Option<&str>,
    ) -> SeamResult<Answered> {
        let sent = authorization.map(Sent::authorizing).unwrap_or_default();
        self.sent.borrow_mut().and(&sent);
        let read = [Method::GET, Method::HEAD].contains(method);
        match self.exchange(method, url, headers, body, authorization, false) {
            Err(e) if read && closed(&e) => {
                self.exchange(method, url, headers, body, authorization, true)
            }
            answered => answered,
        }
        .map_err(|e| SeamError::unreadable(&self.source, self.named(url), Some(self.failed(&e))))
    }

    /// `method` of `url` sent once and its answer read whole, on a new
    /// connection where `fresh` rather than one the agent keeps, and over by
    /// the client's end.
    fn exchange(
        &self,
        method: &Method,
        url: &Address,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        authorization: Option<&str>,
        fresh: bool,
    ) -> Result<Answered, ureq::Error> {
        let mut request = Request::builder().method(method.clone()).uri(&url.0);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(authorization) = authorization {
            request = request.header("authorization", authorization);
        }
        let mut response = match body {
            Some(body) => self
                .agent
                .run(self.connected(request.body(body)?, fresh)?)?,
            None => self.agent.run(self.connected(request.body(())?, fresh)?)?,
        };
        let through = response.get_redirect_history().unwrap_or_default();
        let elsewhere = through.iter().find(|uri| !self.home.holds(uri));
        let elsewhere = elsewhere.map(|uri| Address(uri.to_string()));
        let body = response
            .body_mut()
            .with_config()
            .limit(u64::MAX)
            .read_to_vec()?;
        Ok(Answered {
            status: response.status(),
            headers: response.headers().clone(),
            body,
            sent: authorization.map(Sent::authorizing).unwrap_or_default(),
            elsewhere,
            unsigned: None,
        })
    }

    /// `request`, sent on a new connection where `fresh`: no kept
    /// connection is young enough for it; and its answer read whole in the
    /// time that the client's end leaves.
    fn connected<S: ureq::AsSendBody>(
        &self,
        request: Request<S>,
        fresh: bool,
    ) -> Result<Request<S>, ureq::Error> {
        let mut request = self.agent.configure_request(request);
        if let Some(left) = self.end.left()? {
            request = request.timeout_global(Some(left));
        }
        if fresh {
            request = request.max_idle_age(Duration::ZERO);
        }
        Ok(request.build())
    }

    /// The one scope a token is asked for: a read's for pulling `repository`,
    /// a delete's for pulling and deleting in it, and another write's for
    /// pulling and pushing it. Refused where `repository` is no path of
    /// letters, digits, `.`, `_` and `-`, since any other character could
    /// name a second repository or action in the scope.
    fn scope(&self, method: &Method, repository: &str) -> SeamResult<String> {
        let part = |part: &str| {
            !matches!(part, "" | "." | "..")
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        };
        if !repository.split('/').all(part) {
            return Err(SeamError::refused(
                &self.source,
                Why::Said,
                Some(format!(
                    "{repository:?} is no repository's path, so no token was asked for it"
                )),
            ));
        }
        let actions = match *method {
            Method::GET | Method::HEAD => "pull",
            Method::DELETE => "pull,delete",
            _ => "pull,push",
        };
        Ok(format!("repository:{repository}:{actions}"))
    }

    /// What authorizes a `method` request for `repository` that
    /// `challenge` was answered to: the host's credential as `Basic`, or a
    /// token the realm answers for it, for [`Client::scope`] whatever scope
    /// the challenge names;
    /// none where the host holds no credential for the registry, so the
    /// challenge is the answer. The hosted registry's client answers a
    /// `Basic` challenge with none, and a realm not at the cloud's origin
    /// is refused before any token is asked. Beside it, what a refusal says
    /// where the host holds no credential ([`none_given`]).
    fn authorize(
        &self,
        challenge: &Challenge,
        method: &Method,
        repository: &str,
    ) -> SeamResult<(Option<String>, Option<String>)> {
        if let (None, Some(attached), Challenge::Bearer { realm, .. }) =
            (self.hosted.get(), &self.attached, challenge)
        {
            if let Some(hosted) = attached.at(&self.host, realm, self.end, &self.source)? {
                self.hosted.get_or_init(|| hosted);
            }
        }
        if let Some(hosted) = self.hosted.get() {
            match challenge {
                Challenge::Basic => return Ok((None, None)),
                Challenge::Bearer { realm, .. } => {
                    let named = self.named(&Address(realm.clone()));
                    hosted.admits(realm, &named, &self.source)?
                }
            }
        }
        // Before the credential is read, which a name that is refused needs not.
        let scope = match challenge {
            Challenge::Basic => None,
            Challenge::Bearer { .. } => Some(self.scope(method, repository)?),
        };
        let credential = self.credential()?;
        let unsigned = credential.is_none().then(|| {
            let realm = match challenge {
                Challenge::Basic => None,
                Challenge::Bearer { realm, .. } => Some(realm.as_str()),
            };
            none_given(&self.host, realm, self.attached.as_ref())
        });
        let authorization = match challenge {
            Challenge::Basic => match credential {
                Some(DockerCredential::UsernamePassword(user, password)) => Some(format!(
                    "Basic {}",
                    base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
                )),
                Some(DockerCredential::IdentityToken(_)) | None => None,
            },
            Challenge::Bearer { realm, service, .. } => {
                let query: Vec<String> = [("service", service.as_ref()), ("scope", scope.as_ref())]
                    .into_iter()
                    .filter_map(|(k, v)| v.map(|v| format!("{k}={}", encoded(v))))
                    .collect();
                let realm = Address(realm.clone());
                let mut asked = match credential {
                    Some(DockerCredential::IdentityToken(token)) => {
                        let mut form = query.clone();
                        form.push("grant_type=refresh_token".into());
                        form.push("client_id=timber".into());
                        form.push(format!("refresh_token={}", encoded(&token)));
                        let sent = Sent::of([encoded(&token), token]);
                        self.sent.borrow_mut().and(&sent);
                        let mut asked = self.once(
                            &Method::POST,
                            &realm,
                            &[("content-type", "application/x-www-form-urlencoded")],
                            Some(form.join("&").as_bytes()),
                            None,
                        )?;
                        asked.sent = sent;
                        asked
                    }
                    credential => {
                        let basic = match credential {
                            Some(DockerCredential::UsernamePassword(user, password)) => {
                                Some(format!(
                                    "Basic {}",
                                    base64::engine::general_purpose::STANDARD
                                        .encode(format!("{user}:{password}"))
                                ))
                            }
                            _ => None,
                        };
                        let asking = (!query.is_empty()).then(|| realm.asking(&query.join("&")));
                        let url = asking.as_ref().unwrap_or(&realm);
                        self.once(&Method::GET, url, &[], None, basic.as_deref())?
                    }
                };
                if !asked.status.is_success() {
                    asked.unsigned = unsigned;
                    // The cloud's own words come from another host than the
                    // registry's, so they name it.
                    let said = match self.hosted.get() {
                        Some(_) => format!("{}: {}", self.named(&realm), asked.words()),
                        None => asked.words(),
                    };
                    return Err(SeamError::refused(&self.source, Why::Said, Some(said)));
                }
                // With no word of the parser's, which quotes what it read: what
                // a realm answered can be a token under another name.
                // A list is no token either, though serde reads a struct of one.
                let table = asked.json::<BTreeMap<String, IgnoredAny>>().is_ok();
                let token = asked.json::<Token>().ok().filter(|_| table);
                let token = token.and_then(|token| token.token.or(token.access_token));
                match token.filter(|token| !token.is_empty()) {
                    Some(token) => Some(format!("Bearer {token}")),
                    None => {
                        let said =
                            format!("{}, and the answer holds no token", asked.status_line());
                        let realm = self.named(&realm);
                        return Err(SeamError::unreadable(&self.source, realm, Some(said)));
                    }
                }
            }
        };
        Ok((authorization, unsigned))
    }

    /// The host's credential for the registry, from its Docker
    /// configuration and the helper it names, read now and kept nowhere;
    /// none where the configuration names none for the registry. A
    /// configuration or helper that cannot be read is unreadable naming
    /// the credential, in the reader's words, and one that failed is told
    /// with none of what it printed. The hosted registry's is the job's
    /// identity token for the cloud's origin, or the host's registry
    /// statement for it, asked now and over by the client's end, and no
    /// Docker configuration is read. A run's push takes the run's own login
    /// alone ([`Client::login_of_a_run`]).
    fn credential(&self) -> SeamResult<Option<DockerCredential>> {
        if let Some(hosted) = self.hosted.get() {
            let token = hosted.token(self.end, &self.source)?;
            return Ok(Some(DockerCredential::IdentityToken(token)));
        }
        if let Some(folder) = &self.run {
            return self.login_of_a_run(folder).map(Some);
        }
        let named = std::env::var_os("DOCKER_CONFIG");
        // A test that read the host's configuration would ask the helper
        // it names, the keychain among them, which no gate check may
        // (no-gate-check-needs-a-persons-sign-in): each names a
        // configuration of its own.
        #[cfg(test)]
        assert!(
            named.as_ref().is_some_and(|named| !named.is_empty()),
            "a test reached the host's Docker configuration; run it under_docker_config"
        );
        self.credential_at(configuration(named, std::env::var_os("HOME")))
    }

    /// The login that the Docker configuration in `folder` itself holds for
    /// the registry; a helper that it names is not run. Refused naming
    /// `DOCKER_CONFIG` and the registry's host where it holds none, or where
    /// its `config.json` is a symlink or no plain file, which is not read,
    /// and unreadable naming both where it cannot be read, so a run's push
    /// never takes another login of the computer it runs on.
    pub(super) fn login_of_a_run(&self, folder: &Path) -> SeamResult<DockerCredential> {
        let file = folder.join("config.json");
        let of = |file: &Path| {
            format!(
                "the login for {} in {}, which DOCKER_CONFIG names",
                self.host,
                file.display()
            )
        };
        let unread = |said: String| SeamError::unreadable(&self.source, of(&file), Some(said));
        let none = || no_login_of_a_run(&self.source, &self.host);
        if folder.as_os_str().is_empty() {
            return Err(none());
        }
        let text = match plain(&file) {
            Ok(Some(text)) => text,
            Ok(None) => {
                let said = format!(
                    "{} is a symlink or no plain file, and a run's push reads its login in a \
                     plain file alone, so nothing was sent",
                    of(&file)
                );
                return Err(SeamError::refused(&self.source, Why::Said, Some(said)));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(none()),
            Err(e) => return Err(unread(e.to_string())),
        };
        let held = match serde_json::from_slice::<Config>(&text) {
            Ok(config) => config.held(&self.host),
            Err(_) => Err(CredentialRetrievalError::ConfigReadError),
        };
        match held {
            Ok(login) => Ok(login),
            Err(CredentialRetrievalError::NoCredentialConfigured) => Err(none()),
            Err(e) => Err(unread(unfound(&e))),
        }
    }

    /// The credential that the Docker configuration `file` gives, which both
    /// lookups are handed the text of.
    fn credential_at(&self, file: Option<PathBuf>) -> SeamResult<Option<DockerCredential>> {
        let Some(file) = file.filter(|f| f.exists()) else {
            return Ok(None);
        };
        let unread = |said: String| {
            let what = format!("the credential for {}", self.host);
            SeamError::unreadable(&self.source, what, Some(said))
        };
        // The crate starts a helper that nothing ends with timber, so in a run
        // timber starts it itself, for what is left of the hour.
        let left = self.end.left().map_err(|e| unread(e.to_string()))?;
        let left = left.or_else(hour::left);
        let asked = match (std::fs::read(file), left) {
            (Err(_), _) => Err(CredentialRetrievalError::ConfigReadError),
            (Ok(text), None) => {
                docker_credential::get_credential_from_reader(text.as_slice(), &self.host)
            }
            (Ok(text), Some(left)) => self.within(&text, left).map_err(unread)?,
        };
        match asked {
            Ok(credential) => Ok(Some(credential)),
            Err(CredentialRetrievalError::NoCredentialConfigured) => Ok(None),
            Err(CredentialRetrievalError::HelperFailure { stdout, stderr, .. })
                if format!("{stdout}{stderr}").contains("credentials not found") =>
            {
                Ok(None)
            }
            Err(e) => Err(unread(unfound(&e))),
        }
    }

    /// The credential that the Docker configuration `text` gives for the
    /// registry, as `docker_credential` finds it, but with a helper ended
    /// `left` from now, which that crate cannot do: the registry's own
    /// helper first, then what the file itself holds, then the helper of
    /// every registry. A text that the crate cannot read is unreadable here
    /// too, whichever of the three would answer. The words are of a helper
    /// that did not run to its end.
    fn within(
        &self,
        text: &[u8],
        left: Duration,
    ) -> Result<Result<DockerCredential, CredentialRetrievalError>, String> {
        let Ok(config) = serde_json::from_slice::<Config>(text) else {
            return Ok(Err(CredentialRetrievalError::ConfigReadError));
        };
        let held = config.held(&self.host);
        let own = config.cred_helpers.unwrap_or_default().remove(&self.host);
        if let Some(helper) = own.filter(|helper| !helper.is_empty()) {
            return self.helped(&helper, left);
        }
        match (held, config.creds_store) {
            (Err(CredentialRetrievalError::NoCredentialConfigured), Some(helper)) => {
                self.helped(&helper, left)
            }
            (held, _) => Ok(held),
        }
    }

    /// What the credential helper `helper` holds for the registry, asked
    /// for at most `left`.
    fn helped(
        &self,
        helper: &str,
        left: Duration,
    ) -> Result<Result<DockerCredential, CredentialRetrievalError>, String> {
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Answer {
            username: String,
            secret: String,
        }
        let program = format!("docker-credential-{helper}");
        let tool = Tool::new(&program, self.source.clone());
        let ran = tool.fed_within(left, &["get"], self.host.as_bytes())?;
        if ran.code != Some(0) {
            return Ok(Err(CredentialRetrievalError::HelperFailure {
                helper: program,
                stdout: String::from_utf8_lossy(&ran.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&ran.stderr).into_owned(),
            }));
        }
        Ok(match serde_json::from_slice(&ran.stdout) {
            Ok(Answer { username, secret }) if username == "<token>" => {
                Ok(DockerCredential::IdentityToken(secret))
            }
            Ok(Answer { username, secret }) => {
                Ok(DockerCredential::UsernamePassword(username, secret))
            }
            Err(_) => Err(CredentialRetrievalError::MalformedHelperResponse),
        })
    }
}

/// What the plain file `file` holds; none, with nothing read, where it is a
/// symlink or no plain file. What is opened is held to it too, so a file
/// that is changed for another between the two is not read, and a pipe holds
/// nothing up.
fn plain(file: &Path) -> std::io::Result<Option<Vec<u8>>> {
    use std::os::unix::fs::OpenOptionsExt as _;

    if !file.symlink_metadata()?.is_file() {
        return Ok(None);
    }
    let mut opened = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(file)?;
    if !opened.metadata()?.is_file() {
        return Ok(None);
    }
    let mut held = Vec::new();
    opened.read_to_end(&mut held)?;
    Ok(Some(held))
}

/// The refusal of a run's push that has no login of the run's for the
/// registry at `host`.
pub(super) fn no_login_of_a_run(source: &Source, host: &str) -> SeamError {
    SeamError::refused(
        source,
        Why::Said,
        Some(format!(
            "DOCKER_CONFIG names no folder whose config.json holds a login for {host}, and a \
             run's push takes that login alone, with no credential helper, so nothing was sent"
        )),
    )
}

/// A Docker configuration, in the form that `docker_credential` holds it
/// to, a member that is given twice among it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    auths: Option<BTreeMap<String, Entry>>,
    creds_store: Option<String>,
    cred_helpers: Option<BTreeMap<String, String>>,
}

#[derive(Deserialize, Serialize)]
struct Entry {
    auth: Option<String>,
    username: Option<String>,
    password: Option<String>,
    identitytoken: Option<String>,
}

impl Config {
    /// The credential that the file itself holds for the registry at
    /// `host`: with no helper given to it, the crate runs none.
    fn held(&self, host: &str) -> Result<DockerCredential, CredentialRetrievalError> {
        let itself = json!({ "auths": self.auths }).to_string();
        docker_credential::get_credential_from_reader(itself.as_bytes(), host)
    }
}

/// Why a lookup found no credential. A helper that failed is named with
/// nothing that it printed, since that can be the credential
/// (no-tool-repeats-a-secret-or-a-private-name).
fn unfound(error: &CredentialRetrievalError) -> String {
    match error {
        CredentialRetrievalError::HelperFailure { helper, .. } => format!(
            "the credential helper {helper} did not exit with 0; what it printed is not shown, \
             since it can hold a secret"
        ),
        error => error.to_string(),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;

    #[test]
    fn a_bearer_challenge_names_its_realm_service_and_scope() {
        let header = r#"Bearer realm="https://auth.example.com/token",service="registry.example.com",scope="repository:acme/timber:pull,push""#;
        assert_eq!(
            challenge(header),
            Some(Challenge::Bearer {
                realm: "https://auth.example.com/token".into(),
                service: Some("registry.example.com".into()),
                scope: Some("repository:acme/timber:pull,push".into()),
            })
        );
        assert_eq!(
            challenge(r#"Bearer realm=https://auth.example.com/token, scope="a\"b""#),
            Some(Challenge::Bearer {
                realm: "https://auth.example.com/token".into(),
                service: None,
                scope: Some("a\"b".into()),
            })
        );
    }

    #[test]
    fn a_malformed_challenge_is_none() {
        for header in [
            r#"Bearer realm="https://auth.example.com/token"#,
            r#"Bearer service="registry.example.com""#,
            "Bearer realm",
            r#"Negotiate realm="x""#,
            "",
        ] {
            assert_eq!(challenge(header), None, "{header}");
        }
    }

    #[test]
    fn a_delete_asks_to_pull_and_delete_in_its_repository() {
        use std::sync::{Arc, Mutex, OnceLock};
        let at: Arc<OnceLock<u16>> = Arc::new(OnceLock::new());
        let asked: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let (port_of, queries) = (at.clone(), asked.clone());
        let port = stub(3, move |head| {
            let first = head.lines().next().unwrap_or_default().to_string();
            let reply = |status: &str, headers: &str, body: &str| {
                format!(
                    "HTTP/1.1 {status}\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
            };
            if let Some(path) = first.split(' ').nth(1).filter(|p| p.starts_with("/token")) {
                let query = path.split_once('?').map(|(_, q)| q).unwrap_or_default();
                queries.lock().unwrap().push(query.to_string());
                return reply("200 OK", "", r#"{"token":"deleting"}"#);
            }
            if head
                .to_lowercase()
                .contains("authorization: bearer deleting")
            {
                return reply("202 Accepted", "", "");
            }
            let port = port_of.get().copied().unwrap();
            reply(
                "401 Unauthorized",
                &format!(
                    "www-authenticate: Bearer realm=\"http://127.0.0.1:{port}/token\",service=\"stub\",scope=\"repository:one:pull\"\r\n"
                ),
                "",
            )
        });
        at.set(port).unwrap();
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let url = Address(format!(
            "http://127.0.0.1:{port}/v2/one/manifests/sha256:00"
        ));
        let none = tempfile::TempDir::new().unwrap();
        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let deleted = under_docker_config(none.path(), || {
            client.send("one", Method::DELETE, &url, &[], None)
        })
        .unwrap();
        assert_eq!(deleted.status, StatusCode::ACCEPTED, "{}", deleted.words());
        assert_eq!(
            *asked.lock().unwrap(),
            ["service=stub&scope=repository%3Aone%3Apull%2Cdelete"],
            "a delete asked a token that cannot delete"
        );
    }

    #[test]
    fn a_write_asks_to_pull_and_push_its_repository() {
        use std::sync::{Arc, Mutex, OnceLock};
        let at: Arc<OnceLock<u16>> = Arc::new(OnceLock::new());
        let asked: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let (port_of, queries) = (at.clone(), asked.clone());
        let port = stub(6, move |head| {
            let first = head.lines().next().unwrap_or_default().to_string();
            let reply = |status: &str, headers: &str, body: &str| {
                format!(
                    "HTTP/1.1 {status}\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
            };
            if let Some(path) = first.split(' ').nth(1).filter(|p| p.starts_with("/token")) {
                let query = path.split_once('?').map(|(_, q)| q).unwrap_or_default();
                queries.lock().unwrap().push(query.to_string());
                return reply("200 OK", "", r#"{"token":"pushed"}"#);
            }
            if head.to_lowercase().contains("authorization: bearer pushed") {
                return reply("200 OK", "", "{}");
            }
            let port = port_of.get().copied().unwrap();
            reply(
                "401 Unauthorized",
                &format!(
                    "www-authenticate: Bearer realm=\"http://127.0.0.1:{port}/token\",service=\"stub\",scope=\"repository:one:pull\"\r\n"
                ),
                "",
            )
        });
        at.set(port).unwrap();
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let url = Address(format!("http://127.0.0.1:{port}/v2/one/manifests/x"));
        let none = tempfile::TempDir::new().unwrap();

        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let put = under_docker_config(none.path(), || {
            client.send("one", Method::PUT, &url, &[], Some(b"{}"))
        })
        .unwrap();
        assert_eq!(put.status, StatusCode::OK, "{}", put.words());
        assert_eq!(
            *asked.lock().unwrap(),
            ["service=stub&scope=repository%3Aone%3Apull%2Cpush"],
            "a put asked a token that cannot push"
        );

        let fresh = Client::new(&format!("127.0.0.1:{port}"), &source);
        let get = under_docker_config(none.path(), || {
            fresh.send("one", Method::GET, &url, &[], None)
        })
        .unwrap();
        assert_eq!(get.status, StatusCode::OK, "{}", get.words());
        assert_eq!(
            asked.lock().unwrap().last().map(String::as_str),
            Some("service=stub&scope=repository%3Aone%3Apull"),
            "a read asked other than to pull its repository"
        );
    }

    /// Each scope that a realm is asked, as a client sends `method` for
    /// `repository` to a registry whose challenge names `scope`, and what it
    /// answers.
    fn scopes(
        method: Method,
        repository: &str,
        scope: &'static str,
    ) -> (Vec<String>, SeamResult<StatusCode>) {
        use crate::profiles::store::registry::hosted::stand_ins::realm;

        let (realm, asked) = realm();
        let port = stub(1, move |_| {
            format!(
                "HTTP/1.1 401 Unauthorized\r\nwww-authenticate: Bearer \
                 realm=\"http://127.0.0.1:{realm}/token\"{scope}\r\n\
                 content-length: 0\r\nconnection: close\r\n\r\n"
            )
        });
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let url = Address(format!("http://127.0.0.1:{port}/v2/one/manifests/x"));
        let none = tempfile::TempDir::new().unwrap();
        let sent = under_docker_config(none.path(), || {
            client.send(repository, method, &url, &[], None)
        });
        let asked = asked.lock().unwrap();
        let scopes = asked.iter().filter_map(|ask| ask.field("scope")).collect();
        (scopes, sent.map(|answered| answered.status))
    }

    #[test]
    fn a_read_asks_to_pull_the_repository_it_reads_whatever_the_challenge_names() {
        for named in [
            "",
            ",scope=\"repository:one:pull\"",
            ",scope=\"repository:one:pull,push,delete\"",
            ",scope=\"repository:another:pull,push\"",
            ",scope=\"repository:one:pull repository:another:pull\"",
        ] {
            for method in [Method::GET, Method::HEAD] {
                let (asked, _) = scopes(method, "one", named);
                assert_eq!(asked, ["repository:one:pull"], "{named}");
            }
        }
    }

    #[test]
    fn a_repositorys_name_that_would_widen_a_scope_is_refused_before_a_token_is_asked() {
        for crafted in [
            "one:pull,push repository:another",
            "one repository:another",
            "one:push",
            "one,another",
            "one/../another",
            "one//another",
            "/one",
            "",
        ] {
            for method in [Method::GET, Method::PUT, Method::DELETE] {
                let (asked, sent) = scopes(method, crafted, "");
                assert!(asked.is_empty(), "{crafted}: {asked:?}");
                assert!(
                    matches!(sent, Err(SeamError::Refused(_))),
                    "{crafted}: {sent:?}"
                );
            }
        }
    }

    /// What `f` answers with DOCKER_CONFIG at `dir`, the client reading
    /// that configuration alone and never the host's or the helper it
    /// names (no-gate-check-needs-a-persons-sign-in); one test at a time,
    /// since the variable is the process's, and the variable as it was
    /// after.
    pub(crate) fn under_docker_config<T>(dir: &std::path::Path, f: impl FnOnce() -> T) -> T {
        static ENVIRONMENT: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _environment = ENVIRONMENT.lock().unwrap_or_else(|e| e.into_inner());
        let before = std::env::var_os("DOCKER_CONFIG");
        std::env::set_var("DOCKER_CONFIG", dir);
        let answer = f();
        match before {
            Some(before) => std::env::set_var("DOCKER_CONFIG", before),
            None => std::env::remove_var("DOCKER_CONFIG"),
        }
        answer
    }

    /// A host served in the test's own process answering each of its
    /// first `answers` requests with what `answer` makes of its head, its
    /// body set aside, each answer closing its connection, and closing any
    /// request after without an answer; answers its port.
    fn stub(answers: usize, answer: impl Fn(&str) -> String + Send + Sync + 'static) -> u16 {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let asked = AtomicUsize::new(0);
        super::super::served::serve(move |request| {
            (asked.fetch_add(1, Ordering::SeqCst) < answers)
                .then(|| answer(&request.head).into_bytes())
        })
    }

    /// A registry that takes a request and answers nothing: the read is
    /// given the time that is left and ended by it, and none is sent after.
    #[test]
    fn a_read_of_a_registry_that_hangs_is_ended_by_the_clients_end() {
        let (port, waits) = super::super::served::hanging();
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let mut client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let url = Address(format!("http://127.0.0.1:{port}/v2/"));
        client.end = End::after(Duration::from_secs(60));
        let read = client.send("", Method::GET, &url, &[], None);
        let Err(SeamError::Unreadable(not)) = read else {
            panic!("it answered {read:?}")
        };
        assert!(not.said.unwrap().contains("timeout"));
        let [wait] = <[Duration; 1]>::try_from(waits.lock().unwrap().clone()).unwrap();
        let minute = Duration::from_secs(50)..=Duration::from_secs(60);
        assert!(minute.contains(&wait), "{wait:?}");
        client.end = End::after(Duration::ZERO);
        assert!(client.send("", Method::GET, &url, &[], None).is_err());
        assert_eq!(waits.lock().unwrap().len(), 1, "a request was sent");
    }

    /// With an end the client runs the helper itself, in the time that is
    /// left, and finds what `docker_credential` finds with none.
    #[test]
    fn a_credential_helper_is_asked_within_the_clients_end() {
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let mut client = Client::new("reg.example", &source);
        client.end = End::after(Duration::from_secs(60));
        let auth = base64::engine::general_purpose::STANDARD.encode("file:held");
        let auths = format!(r#""auths":{{"reg.example":{{"auth":"{auth}"}}}}"#);
        let password = |user: &str, password: &str| {
            Some(DockerCredential::UsernamePassword(
                user.into(),
                password.into(),
            ))
        };
        let own = r#""credHelpers":{"reg.example":"own"}"#;
        let every = r#""credsStore":"every""#;
        for (config, found, asked) in [
            (
                format!("{{{auths},{every},{own}}}"),
                password("own", "a"),
                1,
            ),
            (format!("{{{auths},{every}}}"), password("file", "held"), 0),
            (
                format!("{{{every}}}"),
                Some(DockerCredential::IdentityToken("b".into())),
                1,
            ),
            ("{}".to_string(), None, 0),
        ] {
            let own = StandIn::new("docker-credential-own", |_| {
                Ok(Ran::exited(0, r#"{"Username":"own","Secret":"a"}"#, ""))
            });
            let every = StandIn::new("docker-credential-every", |_| {
                Ok(Ran::exited(0, r#"{"Username":"<token>","Secret":"b"}"#, ""))
            });
            let dir = tempfile::TempDir::new().unwrap();
            std::fs::write(dir.path().join("config.json"), &config).unwrap();
            let answered = under_docker_config(dir.path(), || client.credential()).unwrap();
            assert_eq!(answered, found, "{config}");
            let calls = [own.calls(), every.calls()].concat();
            assert_eq!(calls.len(), asked, "{config}");
            for call in calls {
                assert_eq!(call.args_text(), ["get"]);
                assert_eq!(call.input.as_deref(), Some(&b"reg.example"[..]));
                assert!(call.limit.unwrap() <= Duration::from_secs(60));
            }
        }
        let ended = StandIn::new("docker-credential-every", |_| {
            Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "ended"))
        });
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.json"), format!("{{{every}}}")).unwrap();
        let not = under_docker_config(dir.path(), || client.credential()).unwrap_err();
        assert!(not.to_string().contains("the credential for reg.example"));
        assert_eq!(ended.calls().len(), 1);
    }

    /// What the client finds for `reg.example`, its reads over by `end`,
    /// where the configuration is `config` and each helper that it can name
    /// answers `ran`, with how many helpers were run.
    fn found(config: &str, end: End, ran: &Ran) -> (SeamResult<Option<DockerCredential>>, usize) {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.json"), config).unwrap();
        found_at(configuration(Some(dir.path().into()), None), end, ran)
    }

    /// What [`found`] answers for the configuration `file`.
    fn found_at(
        file: Option<PathBuf>,
        end: End,
        ran: &Ran,
    ) -> (SeamResult<Option<DockerCredential>>, usize) {
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let mut client = Client::new("reg.example", &source);
        client.end = end;
        let helpers = ["docker-credential-own", "docker-credential-every"].map(|helper| {
            let ran = ran.clone();
            StandIn::new(helper, move |_| Ok(ran.clone()))
        });
        let found = client.credential_at(file);
        (found, helpers.iter().map(|h| h.calls().len()).sum())
    }

    /// A helper that prints a secret and fails is named, and neither of its
    /// outputs is in the answer. A unit test starts no program, so the lookup
    /// with no end, whose helper the crate runs, is asked in `end_to_end`.
    #[test]
    fn a_credential_helper_that_fails_is_told_without_what_it_printed() {
        let minute = End::after(Duration::from_secs(60));
        let ran = Ran::exited(1, "printed-secret", "said-secret");
        for (config, helper) in [
            (r#"{"credHelpers":{"reg.example":"own"}}"#, "own"),
            (r#"{"credsStore":"every"}"#, "every"),
        ] {
            let (found, asked) = found(config, minute, &ran);
            let said = found.unwrap_err().to_string();
            assert!(!said.contains("-secret"), "{said}");
            for named in [
                "the credential for reg.example",
                &format!("docker-credential-{helper} did not exit with 0"),
            ] {
                assert!(said.contains(named), "{said}");
            }
            assert_eq!(asked, 1);
        }
        let none = Ran::exited(1, "credentials not found in native keychain\n", "");
        let (found, _) = found(r#"{"credsStore":"every"}"#, minute, &none);
        assert_eq!(found, Ok(None));
    }

    /// In a run a read with no end of its own asks the helper through timber,
    /// which ends it with the run. The crate would start it, and no stand-in
    /// would be asked.
    #[test]
    fn a_credential_helper_of_a_run_is_started_by_timber_itself() {
        let ran = Ran::exited(0, r#"{"Username":"user","Secret":"held"}"#, "");
        hour::begins(hour::since_boot);
        let (found, asked) = found(r#"{"credsStore":"every"}"#, End::default(), &ran);
        hour::ends();
        assert!(matches!(found, Ok(Some(_))), "{found:?}");
        assert_eq!(asked, 1);
    }

    /// A hosted registry's realm at another origin is refused by its
    /// scheme, host, port and path, and never by what its query holds.
    #[test]
    fn a_realm_refused_a_jobs_token_is_named_with_no_query() {
        use crate::profiles::drive_store::drive::job::stand_ins::{standing_in_at, token_endpoint};

        let port = stub(1, |_| {
            "HTTP/1.1 401 Unauthorized\r\nwww-authenticate: Bearer \
             realm=\"https://elsewhere.example/token?key=a-secret\"\r\n\
             content-length: 0\r\nconnection: close\r\n\r\n"
                .into()
        });
        let host = format!("127.0.0.1:{port}");
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let endpoint = token_endpoint();
        let cloud = "https://cloud.example";
        let mut client = Client::new(&host, &source);
        client.signing_in(Some(Hosted::new(
            &host,
            weir_attach::Origin::of_address(cloud).unwrap(),
            crate::profiles::store::registry::Asks::Job(standing_in_at(&endpoint, cloud)),
        )));
        let url = Address(format!("http://{host}/v2/one/manifests/x"));
        let Err(SeamError::Refused(not)) = client.send("one", Method::GET, &url, &[], None) else {
            panic!("a realm elsewhere was asked")
        };
        let said = not.said.unwrap();
        assert!(said.contains("https://elsewhere.example/token,"), "{said}");
        assert!(!said.contains("a-secret"), "{said}");
    }

    /// The line of a tool that was told nothing, since its files are behind
    /// a registry whose helper fails, holds nothing that the helper printed.
    #[test]
    fn a_credential_helper_that_fails_is_not_repeated_in_an_untold_tools_line() {
        use crate::profiles::tools::tests::{bound, deploy, tracker};
        use crate::profiles::tools::{Bound, Tellers};
        use timber_seams::{DeployState, Given, SeamResult, Store, Stores, Tools, Untold};

        /// A registry that asks for a credential, its reads over by an end.
        struct Asking(u16, End);
        impl Stores for Asking {
            fn open(&self, _: &Source) -> SeamResult<Box<dyn Store>> {
                let root = format!("127.0.0.1:{}/store", self.0);
                let store = super::super::Registry::new(&root)?;
                let name = timber_seams::RepositoryName {
                    owner: "acme".into(),
                    name: "site".into(),
                };
                Ok(Box::new(store.for_repository(Ok(name)).ending(self.1)))
            }

            fn cache_of(&self, store: &Source) -> SeamResult<Box<dyn Store>> {
                self.open(store)
            }

            fn open_for(
                &self,
                store: &Source,
                _: &timber_seams::RepositoryName,
            ) -> SeamResult<Box<dyn Store>> {
                self.open(store)
            }
        }

        let port = stub(usize::MAX, |_| {
            "HTTP/1.1 401 Unauthorized\r\nwww-authenticate: Basic realm=\"stub\"\r\n\
             content-length: 0\r\nconnection: close\r\n\r\n"
                .into()
        });
        let _helper = StandIn::new("docker-credential-every", |_| {
            Ok(Ran::exited(1, "printed-secret", "said-secret"))
        });
        let held = timber_fakes::FakeStore::new();
        let (bound, _, lines) = bound(&held);
        let tools = Tellers::new(Bound {
            stores: Box::new(move |limit| Box::new(Asking(port, End::after(limit)))),
            ..bound
        });
        let program = StandIn::quiet("tracker");
        let tool = tracker(serde_json::json!({ "program": ["tracker"] }));
        let deploy = deploy(&held);
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"credsStore":"every"}"#).unwrap();
        let why = under_docker_config(dir.path(), || {
            let mut telling = tools.open(&tool, &deploy, &|| Ok(Given::none())).unwrap();
            telling.tell(&DeployState::Started).unwrap_err()
        });
        tools.untold(&Untold {
            integration: tool.integration.clone(),
            installation: deploy.installation.clone(),
            version: deploy.version.version().clone(),
            state: Some(DeployState::Started),
            why,
        });
        let lines = lines.borrow();
        let [line] = lines.as_slice() else {
            panic!("{lines:?}")
        };
        assert!(line.contains("docker-credential-every"), "{line}");
        assert!(!line.contains("-secret"), "{line}");
        assert!(program.calls().is_empty(), "it was run with no files");
    }

    /// One configuration answers the same whether or not the read has an
    /// end, and one of a wrong form is unreadable with no helper run. A unit
    /// test starts no program, so a row that runs the helper is asked here
    /// with an end alone, and of the crate in `end_to_end`.
    #[test]
    fn a_docker_configuration_is_read_alike_with_and_without_an_end() {
        let password = |user: &str, password: &str| {
            Ok(Some(DockerCredential::UsernamePassword(
                user.into(),
                password.into(),
            )))
        };
        let token = || Ok(Some(DockerCredential::IdentityToken("held".into())));
        let unread = || Err("Unable to read config");
        // `file:held`, as `auth` holds it.
        let auth = r#"{"auth":"ZmlsZTpoZWxk"}"#;
        let own = r#""credHelpers":{"reg.example":"own"}"#;
        let every = r#""credsStore":"every""#;
        for (config, answer, helpers) in [
            ("{}".to_string(), Ok(None), 0),
            ("no JSON".into(), unread(), 0),
            (r#"{"credsStore":5}"#.into(), unread(), 0),
            (r#"{"credHelpers":"own"}"#.into(), unread(), 0),
            (r#"{"credHelpers":{"reg.example":5}}"#.into(), unread(), 0),
            (
                r#"{"credHelpers":{"reg.example":"own","other.example":5}}"#.into(),
                unread(),
                0,
            ),
            (format!(r#"{{{own},"credsStore":5}}"#), unread(), 0),
            (format!(r#"{{{own},"auths":5}}"#), unread(), 0),
            (
                format!(r#"{{{own},"auths":{{"other.example":{{"auth":5}}}}}}"#),
                unread(),
                0,
            ),
            (
                format!(r#"{{{every},"auths":{{"https://reg.example/v1/":{auth}}}}}"#),
                password("file", "held"),
                0,
            ),
            (
                format!(r#"{{{every},"auths":{{"reg.example":{{"identitytoken":"held"}}}}}}"#),
                token(),
                0,
            ),
            (
                format!(
                    r#"{{"credHelpers":{{"reg.example":""}},"auths":{{"reg.example":{auth}}}}}"#
                ),
                password("file", "held"),
                0,
            ),
            (
                r#"{"auths":{"reg.example":{"auth":"b3RoZXI6b2xk","auth":"ZmlsZTpoZWxk"}}}"#.into(),
                unread(),
                0,
            ),
            (
                format!(r#"{{"auths":{{"reg.example":{{"auth":5}},"reg.example":{auth}}}}}"#),
                unread(),
                0,
            ),
            (
                format!(
                    r#"{{"auths":{{"reg.example":{{"identitytoken":"old"}},"reg.example":{auth}}}}}"#
                ),
                password("file", "held"),
                0,
            ),
            (format!("{{{every}}}"), Err("response malformed"), 1),
            (format!("{{{own}}}"), Err("response malformed"), 1),
        ] {
            let empty = Ran::exited(0, "", "");
            let (within, asked) = found(&config, End::after(Duration::from_secs(60)), &empty);
            assert_eq!(asked, helpers, "{config}");
            match &answer {
                Ok(credential) => assert_eq!(within.as_ref(), Ok(credential), "{config}"),
                Err(words) => {
                    let said = within.as_ref().unwrap_err().to_string();
                    assert!(said.contains(words), "{config}: {said}");
                }
            }
            if helpers == 0 {
                let (endless, _) = found(&config, End::default(), &empty);
                assert_eq!(endless, within, "{config}");
            }
        }
        // A `DOCKER_CONFIG` that is empty is one that is not set.
        let home = tempfile::TempDir::new().unwrap();
        let docker = home.path().join(".docker");
        std::fs::create_dir(&docker).unwrap();
        let config = format!(r#"{{"auths":{{"reg.example":{auth}}}}}"#);
        std::fs::write(docker.join("config.json"), config).unwrap();
        for named in [None, Some(OsString::new())] {
            for end in [End::default(), End::after(Duration::from_secs(60))] {
                let file = configuration(named.clone(), Some(home.path().into()));
                let (held, _) = found_at(file, end, &Ran::exited(0, "", ""));
                assert_eq!(held.ok(), password("file", "held").ok(), "{named:?}");
            }
        }
    }

    /// The JSON of an answer is searched as it reads, whatever it escapes,
    /// and an answer that repeats nothing is told in its own words.
    #[test]
    fn an_answer_that_repeats_the_credential_is_told_by_its_status() {
        let answered = |body: &str, password: &str| {
            let user = format!("user:{password}");
            let basic = base64::engine::general_purpose::STANDARD.encode(user);
            Answered {
                status: StatusCode::FORBIDDEN,
                headers: HeaderMap::new(),
                body: body.into(),
                sent: Sent::authorizing(&format!("Basic {basic}")),
                elsewhere: None,
                unsigned: None,
            }
        };
        let deep = format!(r#"{}"p\u003cq""#, "[".repeat(500));
        for (password, body) in [
            ("p<q", "denied for p<q"),
            ("p<q", r#"{"p\u003Cq":1}"#),
            ("p<q", r#"{"a":{"b":["p\u003cq"]},"a":0}"#),
            ("p<q", r#"{"a":"\ud800","b":"p\u003cq"}"#),
            ("p<q", r#"{"a":"p\u003cq","b":"#),
            ("p<q", r#""dXNlcjpwPHE\u003d""#),
            ("p<q", &deep),
            ("p/q", r#""p\/q""#),
            (r"p\q", r#""p\\q""#),
            ("pé😀", r#""p\u00e9\ud83d\ude00""#),
            ("e", r#"{"message":"denied"}"#),
        ] {
            let answered = answered(body, password);
            assert_eq!(answered.told("its text".into()), answered.words(), "{body}");
            assert_eq!(
                answered.words(),
                "403 Forbidden, and the answer repeats the credential it was sent, so its text \
                 is not shown",
                "{body}"
            );
        }
        for body in [r#"{"message":"denied for \"user\" p\u003c"}"#, "\"\\"] {
            assert_eq!(answered(body, "p<q").words(), body);
        }
        assert_eq!(answered("", "p<q").words(), "403 Forbidden");
        assert_eq!(answered("denied", "").words(), "denied");
    }

    /// A registry, or the realm of its token, that repeats what it was sent
    /// is told by its status, and a realm that answers no token is told with
    /// none of what it answered.
    #[test]
    fn a_credential_that_a_registry_repeats_is_not_in_its_words() {
        let basic = base64::engine::general_purpose::STANDARD.encode("user:held-secret");
        let user = format!(r#"{{"auth":"{basic}"}}"#);
        let token = r#"{"identitytoken":"held/secret"}"#.to_string();
        for (scheme, entry, sent) in [
            ("Basic", &user, vec![basic.as_str(), "held-secret"]),
            ("Bearer", &user, vec![basic.as_str(), "held-secret"]),
            ("Bearer", &token, vec!["held/secret", "held%2Fsecret"]),
        ] {
            let repeats = sent.join(" and ");
            for (status, body, told) in [
                ("403 Forbidden", format!("denied for {repeats}"), "repeats"),
                ("200 OK", format!("\"{repeats}\""), "no token"),
                ("200 OK", format!(r#"{{"tokens":"{repeats}"}}"#), "no token"),
            ] {
                if scheme == "Basic" && told == "no token" {
                    continue;
                }
                let first = std::sync::atomic::AtomicBool::new(true);
                let (scheme, body) = (scheme.to_string(), body.clone());
                let port = super::super::served::serve(move |request| {
                    let realm = request.head.to_lowercase();
                    let realm = realm
                        .lines()
                        .find_map(|l| l.strip_prefix("host: "))
                        .unwrap();
                    Some(
                        match first.swap(false, std::sync::atomic::Ordering::SeqCst) {
                            true => format!(
                                "HTTP/1.1 401 Unauthorized\r\nwww-authenticate: {scheme} \
                                 realm=\"http://{realm}/token\"\r\ncontent-length: 0\r\n\
                                 connection: close\r\n\r\n"
                            ),
                            false => format!(
                                "HTTP/1.1 {status}\r\ncontent-length: {}\r\n\
                                 connection: close\r\n\r\n{body}",
                                body.len()
                            ),
                        }
                        .into_bytes(),
                    )
                });
                let dir = tempfile::TempDir::new().unwrap();
                let config = format!(r#"{{"auths":{{"127.0.0.1:{port}":{entry}}}}}"#);
                std::fs::write(dir.path().join("config.json"), config).unwrap();
                let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
                let client = Client::new(&format!("127.0.0.1:{port}"), &source);
                let url = Address(format!("http://127.0.0.1:{port}/v2/"));
                let words = match under_docker_config(dir.path(), || {
                    client.send("one", Method::GET, &url, &[], None)
                }) {
                    Ok(answered) => answered.words(),
                    Err(not) => not.to_string(),
                };
                assert!(words.contains(status), "{words}");
                assert!(words.contains(told), "{words}");
                for secret in &sent {
                    assert!(!words.contains(secret), "{words}");
                }
            }
        }
    }

    /// Every answer names an address by its scheme, host, port and path, less
    /// the path where that holds what was sent.
    #[test]
    fn an_address_is_named_with_nothing_that_it_can_hide() {
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let client = Client::new("far", &source);
        client
            .sent
            .borrow_mut()
            .and(&Sent::of(["p/q secret".into(), String::new()]));
        for (address, named) in [
            ("https://far/v2/x", "https://far/v2/x"),
            ("https://far:5000/v2/x?n=1#there", "https://far:5000/v2/x"),
            ("https://far?n=/v2/x", "https://far"),
            ("https://far#a?b", "https://far"),
            ("https://one:two@far:5000/x", "https://far:5000/x"),
            ("https://one:t@wo@far/x", "https://far/x"),
            ("https://far:two/x", "https://far/x"),
            ("https://[::1]:5000/x", "https://[::1]:5000/x"),
            ("https://[::1]/x", "https://[::1]/x"),
            ("https://far/a/p/q secret/b", "https://far"),
            ("https://far/a/p%2Fq%20secret", "https://far"),
            ("https://far/a/p%2fq+secret", "https://far"),
            ("https://far/a/p%252Fq%2520secret", "https://far"),
            ("https://far/a/100%/b%zz", "https://far/a/100%/b%zz"),
            ("held", "an address that gives no scheme or no host"),
            ("https:///x", "an address that gives no scheme or no host"),
        ] {
            assert_eq!(client.named(&Address(address.into())), named, "{address}");
        }
    }

    /// A realm that answers 200 with no token that timber can use is told in
    /// one way, whatever it answered: what it answered can be a token
    /// (no-tool-repeats-a-secret-or-a-private-name).
    #[test]
    fn a_realm_that_answers_no_token_is_told_in_one_way() {
        for body in [
            r#""tok-value""#,
            r#"{"token":424242}"#,
            r#"["tok-value"]"#,
            r#"{"token":"tok-val"#,
            r#"{"tokens":"tok-value"}"#,
            r#"{"token":""}"#,
            "",
        ] {
            let port = super::super::served::serve(move |request| {
                let headers = request.headers();
                let host = &headers.iter().find(|(name, _)| name == "host").unwrap().1;
                let path = request
                    .path()
                    .split_once('?')
                    .map_or(request.path(), |(path, _)| path);
                let (status, more, body) = match path {
                    "/token" => ("200 OK", String::new(), body),
                    _ => {
                        let realm = format!("Bearer realm=\"http://{host}/token\"");
                        let more = format!("www-authenticate: {realm}\r\n");
                        ("401 Unauthorized", more, "")
                    }
                };
                Some(
                    format!(
                        "HTTP/1.1 {status}\r\n{more}content-length: {}\r\n\
                         connection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .into_bytes(),
                )
            });
            let dir = tempfile::TempDir::new().unwrap();
            std::fs::write(dir.path().join("config.json"), "{}").unwrap();
            let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
            let client = Client::new(&format!("127.0.0.1:{port}"), &source);
            let url = Address(format!("http://127.0.0.1:{port}/v2/"));
            let not = under_docker_config(dir.path(), || {
                client
                    .send("one", Method::GET, &url, &[], None)
                    .unwrap_err()
            });
            let SeamError::Unreadable(told) = not else {
                panic!("{body}: {not:?}")
            };
            assert_eq!(
                told.what,
                format!("http://127.0.0.1:{port}/token"),
                "{body}"
            );
            let said = told.said.as_deref();
            assert_eq!(
                said,
                Some("200 OK, and the answer holds no token"),
                "{body}"
            );
        }
    }

    #[test]
    fn a_basic_challenge_is_answered_once_from_the_docker_configuration_and_nothing_is_written() {
        let basic = base64::engine::general_purpose::STANDARD.encode("tester:secret");
        let expected = format!("authorization: Basic {basic}");
        let port = stub(2, move |head| {
            let body = if head.to_lowercase().contains(&expected.to_lowercase()) {
                "{}"
            } else {
                return "HTTP/1.1 401 Unauthorized\r\nwww-authenticate: Basic realm=\"stub\"\r\n\
                        content-length: 12\r\nconnection: close\r\n\r\nunauthorized"
                    .into();
            };
            format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
        });
        let dir = tempfile::TempDir::new().unwrap();
        let config = format!(r#"{{"auths":{{"127.0.0.1:{port}":{{"auth":"{basic}"}}}}}}"#);
        std::fs::write(dir.path().join("config.json"), &config).unwrap();

        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let answered = under_docker_config(dir.path(), || {
            client.send(
                "",
                Method::GET,
                &Address(format!("http://127.0.0.1:{port}/v2/")),
                &[],
                None,
            )
        })
        .unwrap();
        assert_eq!(answered.status, StatusCode::OK, "{}", answered.words());
        assert_eq!(answered.body, b"{}");
        assert_eq!(
            client.authorization.borrow().get("").map(String::as_str),
            Some(format!("Basic {basic}").as_str())
        );
        let files: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(files, ["config.json"]);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("config.json")).unwrap(),
            config
        );
    }

    /// A host served in the test's own process that keeps each
    /// connection open after an answer, answering each request with the
    /// last segment of its path, and closing a connection without an
    /// answer at a request `drops` names by the connection's number, the
    /// request's number on it and its line, as a far side that closed a
    /// kept connection while the request was on its way does. Every
    /// request is kept, with the number of the connection it came on.
    #[allow(clippy::type_complexity)]
    fn kept(
        drops: impl Fn(usize, usize, &str) -> bool + Send + Sync + 'static,
    ) -> (u16, std::sync::Arc<std::sync::Mutex<Vec<(usize, String)>>>) {
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let kept = asked.clone();
        let port = super::super::served::serve(move |request| {
            let line = request.line().to_string();
            kept.lock()
                .unwrap()
                .push((request.connection, line.clone()));
            if drops(request.connection, request.at, &line) {
                return None;
            }
            let body = request.path().rsplit('/').next().unwrap_or_default();
            let head = if request.method() == "HEAD" { "" } else { body };
            Some(
                format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{head}",
                    body.len()
                )
                .into_bytes(),
            )
        });
        (port, asked)
    }

    #[test]
    fn a_read_on_a_kept_connection_the_far_side_closed_is_sent_once_more_on_a_new_one() {
        let (port, asked) = kept(|_, at, _| at > 0);
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let url = |blob: &str| Address(format!("http://127.0.0.1:{port}/v2/acme/blobs/{blob}"));
        for (method, blob) in [(Method::GET, "one"), (Method::GET, "two")] {
            let answered = client.send("acme", method, &url(blob), &[], None).unwrap();
            assert_eq!(answered.status, StatusCode::OK, "{}", answered.words());
            assert_eq!(answered.body, blob.as_bytes());
        }
        let answered = client
            .send("acme", Method::HEAD, &url("three"), &[], None)
            .unwrap();
        assert_eq!(answered.header("content-length"), Some("5"));
        assert_eq!(
            *asked.lock().unwrap(),
            [
                (1, "GET /v2/acme/blobs/one HTTP/1.1".to_string()),
                (1, "GET /v2/acme/blobs/two HTTP/1.1".to_string()),
                (2, "GET /v2/acme/blobs/two HTTP/1.1".to_string()),
                (2, "HEAD /v2/acme/blobs/three HTTP/1.1".to_string()),
                (3, "HEAD /v2/acme/blobs/three HTTP/1.1".to_string()),
            ]
        );
    }

    #[test]
    fn a_write_on_a_kept_connection_the_far_side_closed_is_unreadable_and_not_sent_again() {
        let (port, asked) = kept(|_, at, _| at > 0);
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let blob = Address(format!("http://127.0.0.1:{port}/v2/acme/blobs/one"));
        client.send("acme", Method::GET, &blob, &[], None).unwrap();
        let tag = Address(format!("http://127.0.0.1:{port}/v2/acme/manifests/v1"));
        match client.send("acme", Method::PUT, &tag, &[], Some(b"{}")) {
            Err(SeamError::Unreadable(u)) => assert_eq!(u.what, tag.0),
            other => panic!("a put whose connection closed answered {other:?}"),
        }
        assert_eq!(
            *asked.lock().unwrap(),
            [
                (1, "GET /v2/acme/blobs/one HTTP/1.1".to_string()),
                (1, "PUT /v2/acme/manifests/v1 HTTP/1.1".to_string()),
            ]
        );
    }

    #[test]
    fn a_read_whose_new_connection_closes_too_is_unreadable_in_the_clients_words() {
        let (port, asked) = kept(|_, _, line| line.contains("/gone"));
        let source = Source::new(timber_seams::Seam::Store, "OCI registry stub");
        let client = Client::new(&format!("127.0.0.1:{port}"), &source);
        let url = Address(format!("http://127.0.0.1:{port}/v2/acme/blobs/gone"));
        match client.send("acme", Method::GET, &url, &[], None) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, source);
                assert_eq!(u.what, url.0);
                assert!(u.said.is_some_and(|w| w.starts_with("io: ")));
            }
            other => panic!("a read the far side closed twice answered {other:?}"),
        }
        assert_eq!(
            *asked.lock().unwrap(),
            [
                (1, "GET /v2/acme/blobs/gone HTTP/1.1".to_string()),
                (2, "GET /v2/acme/blobs/gone HTTP/1.1".to_string()),
            ]
        );
    }
}
