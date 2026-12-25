//! The request path: a request sent as asked and its answer read whole,
//! a 4xx or 5xx answered as a response so the registry's words reach the
//! caller verbatim (absent-refused-and-unreadable-are-three-answers), but
//! for an answer that repeats the credential, told by its status alone; a
//! request the registry challenges answered once with the host's Docker
//! credential, reached at that moment through the host's Docker
//! configuration and the helper it names, as `Basic` or as a `Bearer`
//! token asked of the challenge's realm: a read for the scope the
//! challenge names, a delete for `repository:<repository>:pull,delete`,
//! and any other write, any method but `GET`, `HEAD` and `DELETE`, for
//! `repository:<repository>:pull,push`, whatever the challenge names, as
//! a registry that names `pull` alone for a write would answer a token
//! that cannot push (timber-keeps-no-credential,
//! prune-removes-each-cache-entry-once-its-keeping-time-has-passed;
//! the-registry-store-on-githubs-registry-asks-to-pull-and-push).
//! `service` is the challenge's either way. What authorizes the next
//! request to each repository is held in memory by the one handle and
//! written nowhere, so a token scoped to one repository is kept beside
//! another's.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use base64::Engine as _;
use docker_credential::{CredentialRetrievalError, DockerCredential};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use serde_json::json;
use timber_seams::{Digest, SeamError, SeamResult, Source, Why};
use ureq::http::{HeaderMap, Method, Request, StatusCode};

use crate::profiles::run::Tool;
use crate::profiles::store::oci::{self, Referrers};
use crate::profiles::store::End;

/// What the registry answered: its status, headers and whole body. The body
/// is read here alone: a reader takes a type from it, and every word made of
/// it goes through [`Answered::told`].
#[derive(Debug)]
pub(super) struct Answered {
    pub status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
    /// The credential that the request was sent with, in each form that the
    /// registry saw or can read it in.
    sent: Vec<String>,
}

impl Answered {
    /// The header `name`, where the registry gave it as text. It is read
    /// here alone, so an address in one is taken as an [`Address`].
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// The address that `Location` gives, of the registry at `origin` where
    /// it names no host of its own.
    pub(super) fn location(&self, origin: &str) -> Option<Address> {
        let location = self.header("location")?;
        Some(Address::under(origin, location))
    }

    /// The address that `Link` gives as the next page's, as
    /// [`Answered::location`] reads one.
    pub(super) fn next_page(&self, origin: &str) -> Option<Address> {
        let next = self.header("link").and_then(next)?;
        Some(Address::under(origin, &next))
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

    /// Whether the registry says that it lists the manifest put among its
    /// subject's referrers.
    pub(super) fn lists_subject(&self) -> bool {
        self.header("oci-subject").is_some()
    }

    /// The registry's own words: its body, or its status line where the
    /// body is empty, as for a `HEAD`.
    pub(super) fn words(&self) -> String {
        self.told(match self.body.is_empty() {
            true => self.status_line(),
            false => String::from_utf8_lossy(&self.body).into_owned(),
        })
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
        let body = String::from_utf8_lossy(&self.body);
        let holds = self.repeated_in(&body) || strings(&body).any(|text| self.repeated_in(&text));
        holds.then(|| self.unshown())
    }

    /// What is said in place of `text`, read from an answer that was taken,
    /// where `text` itself holds the credential; none where it holds none,
    /// whatever the rest of the answer holds.
    pub(super) fn withheld_in(&self, text: &str) -> Option<String> {
        self.repeated_in(text).then(|| self.unshown())
    }

    /// Whether `text` holds the credential that the request was sent with.
    fn repeated_in(&self, text: &str) -> bool {
        let mut sent = self.sent.iter().filter(|sent| !sent.is_empty());
        sent.any(|sent| text.contains(sent.as_str()))
    }

    fn unshown(&self) -> String {
        format!(
            "{}, and the answer repeats the credential it was sent, so its text is not shown",
            self.status_line()
        )
    }

    fn status_line(&self) -> String {
        let reason = self.status.canonical_reason().unwrap_or("");
        format!("{} {reason}", self.status.as_u16())
            .trim_end()
            .to_string()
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

/// An address that is asked, whether timber made it or a header of an answer
/// gave it. Its text is read here alone, to ask it, and it is no text to any
/// other: an answer names it by [`Client::named`], since a query, a user or
/// a path can hold a secret (no-tool-repeats-a-secret-or-a-private-name).
pub(super) struct Address(String);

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

    /// The scheme, the host and the port, and the path; none where it gives
    /// no scheme or no host. A port that is no number is left out.
    fn parts(&self) -> Option<(String, &str)> {
        let (scheme, rest) = self.0.split_once("://")?;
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
/// credential is the host's for, and what authorizes the next request
/// to each repository it has been answered for.
pub(super) struct Client {
    agent: ureq::Agent,
    host: String,
    source: Source,
    authorization: RefCell<BTreeMap<String, String>>,
    /// Each credential that a request was sent with, in each form that its
    /// reader can give it back in, which no address in an answer holds. It
    /// is over with the client, as `authorization` is.
    sent: RefCell<BTreeSet<String>>,
    /// When each request, and each run of a credential helper, is over.
    pub(super) end: End,
}

impl Client {
    pub(super) fn new(host: &str, source: &Source) -> Client {
        let config = ureq::Agent::config_builder().http_status_as_error(false);
        Client {
            agent: agent(config),
            host: host.to_string(),
            source: source.clone(),
            authorization: RefCell::new(BTreeMap::new()),
            sent: RefCell::new(BTreeSet::new()),
            end: End::default(),
        }
    }

    /// How every answer names `address`: its scheme, host, port and path, and
    /// never a user, a password, a query or a fragment; without the path too
    /// where that holds a credential that was sent, as it is or as an address
    /// encodes it (no-tool-repeats-a-secret-or-a-private-name).
    pub(super) fn named(&self, address: &Address) -> String {
        let Some((host, path)) = address.parts() else {
            return "an address that gives no scheme or no host".into();
        };
        let read = decoded(path);
        let texts = [path, &read, &read.replace('+', " ")];
        let sent = self.sent.borrow();
        let mut sent = sent.iter().filter(|sent| !sent.is_empty());
        match sent.any(|sent| texts.iter().any(|text| text.contains(sent.as_str()))) {
            true => host,
            false => format!("{host}{path}"),
        }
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

    /// `method` of `url`, a request for `repository`, with `headers` and
    /// `body`, answered as the registry answered it; a challenge answered
    /// once with the host's credential and the request sent once more,
    /// what authorized it kept under `repository` as the caller names it,
    /// never as read back from `url`, whose path a repository's own may
    /// hold an operation's word in. Unreadable naming `url` in the
    /// client's words where no connection is made or the answer cannot be
    /// read.
    pub(super) fn send(
        &self,
        repository: &str,
        method: Method,
        url: &Address,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> SeamResult<Answered> {
        let held = self.authorization.borrow().get(repository).cloned();
        let first = self.once(&method, url, headers, body, held.as_deref())?;
        if first.status != StatusCode::UNAUTHORIZED {
            return Ok(first);
        }
        let Some(challenge) = first.header("www-authenticate").and_then(challenge) else {
            return Ok(first);
        };
        let Some(authorization) = self.authorize(&challenge, &method, repository)? else {
            return Ok(first);
        };
        self.authorization
            .borrow_mut()
            .insert(repository.to_string(), authorization.clone());
        self.once(&method, url, headers, body, Some(&authorization))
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
        let sent = authorization.map(credential_in).unwrap_or_default();
        self.sent.borrow_mut().extend(sent);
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
        let body = response
            .body_mut()
            .with_config()
            .limit(u64::MAX)
            .read_to_vec()?;
        Ok(Answered {
            status: response.status(),
            headers: response.headers().clone(),
            body,
            sent: authorization.map(credential_in).unwrap_or_default(),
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

    /// What authorizes a `method` request for `repository` that
    /// `challenge` was answered to: the host's credential as `Basic`, or a
    /// token the realm answers for it, a read's for the scope the
    /// challenge names, a delete's for pulling and deleting in
    /// `repository` and another write's for pulling and pushing it;
    /// none where the host holds no credential for the registry, so the
    /// challenge is the answer.
    fn authorize(
        &self,
        challenge: &Challenge,
        method: &Method,
        repository: &str,
    ) -> SeamResult<Option<String>> {
        let credential = self.credential()?;
        match challenge {
            Challenge::Basic => Ok(match credential {
                Some(DockerCredential::UsernamePassword(user, password)) => Some(format!(
                    "Basic {}",
                    base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
                )),
                Some(DockerCredential::IdentityToken(_)) | None => None,
            }),
            Challenge::Bearer {
                realm,
                service,
                scope,
            } => {
                let scope = if *method == Method::DELETE {
                    Some(format!("repository:{repository}:pull,delete"))
                } else if ![Method::GET, Method::HEAD].contains(method) {
                    Some(format!("repository:{repository}:pull,push"))
                } else {
                    scope.clone()
                };
                let query: Vec<String> = [("service", service), ("scope", &scope)]
                    .into_iter()
                    .filter_map(|(k, v)| v.as_ref().map(|v| format!("{k}={}", encoded(v))))
                    .collect();
                let realm = Address(realm.clone());
                let asked = match credential {
                    Some(DockerCredential::IdentityToken(token)) => {
                        let mut form = query.clone();
                        form.push("grant_type=refresh_token".into());
                        form.push("client_id=timber".into());
                        form.push(format!("refresh_token={}", encoded(&token)));
                        let sent = [encoded(&token), token];
                        self.sent.borrow_mut().extend(sent.clone());
                        let mut asked = self.once(
                            &Method::POST,
                            &realm,
                            &[("content-type", "application/x-www-form-urlencoded")],
                            Some(form.join("&").as_bytes()),
                            None,
                        )?;
                        asked.sent = sent.to_vec();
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
                    return Err(SeamError::refused(
                        &self.source,
                        Why::Said,
                        Some(asked.words()),
                    ));
                }
                // With no word of the parser's, which quotes what it read: what
                // a realm answered can be a token under another name.
                // A list is no token either, though serde reads a struct of one.
                let table = asked.json::<BTreeMap<String, IgnoredAny>>().is_ok();
                let token = asked.json::<Token>().ok().filter(|_| table);
                let token = token.and_then(|token| token.token.or(token.access_token));
                match token.filter(|token| !token.is_empty()) {
                    Some(token) => Ok(Some(format!("Bearer {token}"))),
                    None => {
                        let said =
                            format!("{}, and the answer holds no token", asked.status_line());
                        let realm = self.named(&realm);
                        Err(SeamError::unreadable(&self.source, realm, Some(said)))
                    }
                }
            }
        }
    }

    /// The host's credential for the registry, from its Docker
    /// configuration and the helper it names, read now and kept nowhere;
    /// none where the configuration names none for the registry. A
    /// configuration or helper that cannot be read is unreadable naming
    /// the credential, in the reader's words, and one that failed is told
    /// with none of what it printed.
    fn credential(&self) -> SeamResult<Option<DockerCredential>> {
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
        let left = self.end.left().map_err(|e| unread(e.to_string()))?;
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
        /// The file, in the form that the crate holds it to, a member that
        /// is given twice among it.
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
        let Ok(config) = serde_json::from_slice::<Config>(text) else {
            return Ok(Err(CredentialRetrievalError::ConfigReadError));
        };
        // With no helper in it, the crate runs none.
        let itself = json!({ "auths": config.auths }).to_string();
        let held = docker_credential::get_credential_from_reader(itself.as_bytes(), &self.host);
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
            "a read asked other than the challenge's scope"
        );
    }

    /// What `f` answers with DOCKER_CONFIG at `dir`, the client reading
    /// that configuration alone and never the host's or the helper it
    /// names (no-gate-check-needs-a-persons-sign-in); one test at a time,
    /// since the variable is the process's, and the variable as it was
    /// after.
    pub(in crate::profiles::store::registry) fn under_docker_config<T>(
        dir: &std::path::Path,
        f: impl FnOnce() -> T,
    ) -> T {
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
                sent: credential_in(&format!("Basic {basic}")),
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
                    client.send("", Method::GET, &url, &[], None)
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
            .extend(["p/q secret".into(), String::new()]);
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
                let (status, more, body) = match request.path() {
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
                client.send("", Method::GET, &url, &[], None).unwrap_err()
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
