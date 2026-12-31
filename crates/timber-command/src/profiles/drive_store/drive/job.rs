//! A CI job's sync of its drive's store: in a GitHub Actions job, a
//! process where `GITHUB_ACTIONS` is `true`, the store of a drive other
//! than `local` syncs with its object at the cloud's address, as the job's
//! principal, with sync tokens that timber trades for the job's identity
//! token. timber reads no `host.toml`, reads and makes no host key, and
//! keeps each token in memory alone
//! (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity,
//! a-store-syncs-with-the-sync-its-tool-gives).
//!
//! The cloud's address is `TIMBER_CLOUD`, else timber's cloud,
//! `https://app.timber.dev`, taken as weir takes a cloud's address: an
//! `https` origin, or an `http` one on the loopback. The job's principal
//! is `job:gh-repo-<GITHUB_REPOSITORY_ID>`, as the cloud names it. The
//! job's identity token is asked as the workflow signer asks it, of the
//! job's token URL, which a job gives only with the `id-token: write`
//! permission.
//!
//! Each sync token is a trade: the job's identity token, asked with the
//! cloud's origin as its audience, sent as the bearer of
//! `POST <origin>/ci/v2/sync-token`, version 2 of the trade, with the
//! store's id, and the cloud's token taken back, or its refusal with its
//! words, which weir keeps as the store's token refusal
//! (a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour).
//! weir asks a trade only where the token it holds is due, and each trade
//! asks an identity token of its own, since the cloud takes each once.
//!
//! A job's runner ends with the job, so a job's command waits: before its
//! first act, until its store is read from its source, by the rule a
//! read follows, its copy caught up with its object as well as connected
//! with nothing waiting, since a new runner's copy holds nothing until its
//! first pull lands
//! (timbers-store-is-read-from-its-source-only-while-its-sync-is-connected-with-nothing-waiting,
//! a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up),
//! and after each write, until the store's object has taken its events.
//! Each wait is a function of the sync's health at each look, and the
//! cloud's refusal ends it at once.
//!
//! A trade's 200 answer names the drive's registry too, as the cloud
//! writes it: an object of the registry the account names, `name`, the
//! drive's `path` in it, and whether it is the cloud's own, `hosted`, with
//! no other field, whose root is `<name>/<path>`; or `null` where the
//! account names none. Any other value is the cloud naming no registry,
//! kept as its JSON text. The job keeps the newest answer's, and no
//! answer's registry fails the trade, so the store syncs whatever it names
//! (timber-binds-the-registry-of-the-checkouts-drive).

use std::fmt;
use std::future::Future;
use std::pin::{pin, Pin};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Poll;
use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use timber_seams::{Seam, SeamError, SeamResult, Source, Why};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_attach::{Call, CallError, Failure, Origin, SyncToken};
use weir_bounded::Halt;
use weir_resident::health::SyncHealth;
use weir_resident::sync::{Given, Tokens};

use super::live::read_of;
use crate::profiles::signer::workflow::{Job, Unasked, WITHIN};
use crate::profiles::store::registry::Registry;

/// The setting GitHub Actions gives every step of a job, `true`.
pub const GITHUB_ACTIONS: &str = "GITHUB_ACTIONS";

/// The setting that names the cloud's address in a job.
pub const TIMBER_CLOUD: &str = "TIMBER_CLOUD";

/// The setting GitHub Actions gives a job, its repository's id.
pub const GITHUB_REPOSITORY_ID: &str = "GITHUB_REPOSITORY_ID";

/// timber's cloud, the address of a job that sets no `TIMBER_CLOUD`.
pub const CLOUD: &str = "https://app.timber.dev";

/// The origin of timber's cloud, in a job as on a host: `setting`, the value
/// of `TIMBER_CLOUD`, else [`CLOUD`] where it is unset or empty; and words
/// naming `TIMBER_CLOUD`, the address and weir's words where weir does not
/// take it.
pub fn cloud_of(setting: Option<&str>) -> Result<Origin, String> {
    match setting.filter(|address| !address.is_empty()) {
        None => Ok(Origin::of_address(CLOUD).expect("timber's cloud is an origin weir takes")),
        Some(address) => {
            Origin::of_address(address).map_err(|error| format!("{TIMBER_CLOUD}: {error}"))
        }
    }
}

/// The refusal of a cloud's address in `words`, [`cloud_of`]'s.
pub fn cloud_refused(words: &str) -> SeamError {
    SeamError::refused(&cloud_source(), Why::Said, Some(words.to_string()))
}

/// The source a cloud's address that weir does not take is refused as.
pub fn cloud_source() -> Source {
    Source::new(Seam::Host, "cloud")
}

/// The registry that the cloud names for a drive: in a job's trade answer,
/// or, on an attached host, with the store's sync token
/// (timber-binds-the-registry-of-the-checkouts-drive).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobRegistry {
    /// The registry the drive's account names and the drive's path in it,
    /// whose root `[store] registry` takes as a registry's host and root.
    Named(SignedIn),
    /// `null`: the drive's account names no registry.
    None,
    /// The cloud named none: its answer held no `registry`, or a value
    /// other than a registry's `name`, `path` and `hosted` whose root is a
    /// registry's host and root, which is kept as its JSON text; and no
    /// answer yet, before the job's first trade.
    Unnamed(Option<String>),
}

/// A drive's registry as `/ci/v2/sync-token` answers it: the registry the
/// drive's account names, a host and its path such as `ghcr.io/acme-inc`;
/// the drive's path in that registry, such as `shop`; and whether the
/// registry is the cloud's own. A job binds the root whatever `hosted`
/// says. No other field is read, so a field the cloud adds comes in a new
/// version of its answer (a-released-schema-version-only-grows).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedIn {
    /// The registry the account names, such as `ghcr.io/acme-inc`.
    pub name: String,
    /// The drive's path in the registry, such as `shop`.
    pub path: String,
    /// Whether the registry is the cloud's own.
    pub hosted: bool,
}

impl SignedIn {
    /// The drive's root, `<name>/<path>`, such as `ghcr.io/acme-inc/shop`.
    pub fn root(&self) -> String {
        format!("{}/{}", self.name, self.path)
    }

    /// The registry's host, the part of its name before its first `/`.
    pub fn host(&self) -> &str {
        self.name.split('/').next().unwrap_or(&self.name)
    }
}

impl JobRegistry {
    /// The registry `answered` names, the `registry` of a trade's 200
    /// answer: an object of `name`, `path` and `hosted` alone, whose root
    /// [`Registry::new`] takes; `null`; none where the answer holds no
    /// such key; and any other value kept as its JSON text.
    pub(super) fn of(answered: Option<&Value>) -> JobRegistry {
        match answered {
            None => JobRegistry::Unnamed(None),
            Some(Value::Null) => JobRegistry::None,
            Some(value) => {
                let signed = match value {
                    Value::Object(_) => SignedIn::deserialize(value).ok(),
                    _ => None,
                };
                match signed.filter(|signed| Registry::new(&signed.root()).is_ok()) {
                    Some(signed) => JobRegistry::Named(signed),
                    None => JobRegistry::Unnamed(Some(value.to_string())),
                }
            }
        }
    }
}

/// A GitHub Actions job's sync of its drive's store: the cloud's origin,
/// or the words that refuse `TIMBER_CLOUD`; the job's principal, or the
/// words that name `GITHUB_REPOSITORY_ID`; how the job's identity token is
/// asked; the registry the newest trade's answer named, which every clone
/// and the job's source of tokens share; and whether its store syncs,
/// which every job's does but a test's that stands in for its cloud.
#[derive(Clone)]
pub struct JobSync {
    cloud: Result<Origin, String>,
    principal: Result<String, String>,
    job: Job,
    registry: Arc<Mutex<JobRegistry>>,
    syncs: bool,
}

impl fmt::Debug for JobSync {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobSync")
            .field("cloud", &self.cloud)
            .field("principal", &self.principal)
            .field("registry", &self.registry())
            .finish_non_exhaustive()
    }
}

impl JobSync {
    /// The job of this process's settings: none outside a job.
    pub fn process() -> Option<JobSync> {
        JobSync::reading(|name| std::env::var(name).ok())
    }

    /// The job whose settings `setting` answers, as [`Job::reading`] reads
    /// them: none where `GITHUB_ACTIONS` is not `true`. The cloud's
    /// origin is `TIMBER_CLOUD`'s, else [`CLOUD`] where it is unset or
    /// empty, and refused naming `TIMBER_CLOUD`, the address and weir's
    /// words where weir does not take it. The principal is
    /// `job:gh-repo-<GITHUB_REPOSITORY_ID>`, and words naming
    /// `GITHUB_REPOSITORY_ID` where it is not digits. Nothing is reached.
    pub fn reading(
        setting: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
    ) -> Option<JobSync> {
        let setting = Arc::new(setting);
        if setting(GITHUB_ACTIONS).as_deref() != Some("true") {
            return None;
        }
        let cloud = cloud_of(setting(TIMBER_CLOUD).as_deref());
        let principal = match setting(GITHUB_REPOSITORY_ID) {
            Some(id) if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => {
                Ok(format!("job:gh-repo-{id}"))
            }
            Some(id) => Err(format!(
                "{GITHUB_REPOSITORY_ID} is `{id}`, which is no repository's id of digits, and the \
                 job's principal is job:gh-repo- and that id"
            )),
            None => Err(format!(
                "{GITHUB_REPOSITORY_ID} is not set, and the job's principal is job:gh-repo- and \
                 the repository's id it gives"
            )),
        };
        let job = Job::reading(move |name| setting(name));
        Some(JobSync {
            cloud,
            principal,
            job,
            registry: Arc::new(Mutex::new(JobRegistry::Unnamed(None))),
            syncs: true,
        })
    }

    /// A job at timber's cloud whose trades answered `registry`, with no
    /// cloud: its store syncs with none, so it is reached at once, for a
    /// test of what a job binds by its registry. Its settings are
    /// `GITHUB_ACTIONS`, its repository's id `7`, and `more`.
    #[cfg(test)]
    pub(crate) fn answered(registry: JobRegistry, more: &[(&str, &str)]) -> JobSync {
        let more: std::collections::BTreeMap<String, String> = more
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect();
        let job = JobSync::reading(move |name| match name {
            GITHUB_ACTIONS => Some("true".into()),
            GITHUB_REPOSITORY_ID => Some("7".into()),
            other => more.get(other).cloned(),
        })
        .expect("GITHUB_ACTIONS is true");
        *job.registry.lock().unwrap_or_else(PoisonError::into_inner) = registry;
        JobSync {
            syncs: false,
            ..job
        }
    }

    /// The registry the newest trade's 200 answer named for the drive,
    /// [`JobRegistry::Unnamed`] with no value before any trade.
    pub fn registry(&self) -> JobRegistry {
        self.registry
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Whether the job's store syncs with its cloud: every job's but a
    /// test's that stands in with no cloud ([`JobSync::answered`]).
    pub fn syncs(&self) -> bool {
        self.syncs
    }

    /// The cloud's origin; refused naming `TIMBER_CLOUD`, the address and
    /// weir's words where weir does not take the address.
    pub fn cloud(&self) -> SeamResult<&Origin> {
        self.cloud.as_ref().map_err(|words| cloud_refused(words))
    }

    /// The job's principal, `job:gh-repo-<id>`; or words naming
    /// `GITHUB_REPOSITORY_ID` where it gives no id of digits.
    pub fn principal(&self) -> Result<&str, &str> {
        self.principal.as_deref().map_err(String::as_str)
    }

    /// Whether the job gives the means to ask its identity token: nothing,
    /// or the setting not set where it does not, as in a job without the
    /// `id-token: write` permission. Nothing is reached.
    pub fn gives_token(&self) -> Result<(), Unasked> {
        self.job.gives_token()
    }

    /// The job's identity token for the cloud's origin, asked now, as a
    /// trade asks it: its own token, which the cloud's token service takes
    /// for a registry's token, and the credential helper answers
    /// (docker-credential-timber-signs-in-to-the-clouds-registry). The
    /// words that refuse `TIMBER_CLOUD`, and nothing asked, where weir
    /// does not take the cloud's address; the setting not set where the
    /// job gives no means to ask a token; and the token endpoint's words
    /// where it cannot be reached or answers no token. The token is kept
    /// nowhere (timber-keeps-no-credential).
    pub fn identity_token(&self) -> Result<String, Unasked> {
        self.identity_token_within(WITHIN)
    }

    /// [`JobSync::identity_token`], asked for at most `limit`, and never
    /// for more than [`WITHIN`].
    pub fn identity_token_within(&self, limit: Duration) -> Result<String, Unasked> {
        let cloud = self
            .cloud
            .as_ref()
            .map_err(|words| Unasked::Unreadable(words.clone()))?;
        self.job.identity_token_within(limit, cloud.as_str())
    }

    /// The source of the store's sync tokens, each a trade of the job's
    /// identity token at the cloud's origin; or the words that refuse
    /// `TIMBER_CLOUD`.
    pub fn tokens(&self) -> Result<JobTokens, String> {
        Ok(JobTokens {
            origin: self.cloud.clone()?,
            job: self.job.clone(),
            registry: self.registry.clone(),
        })
    }

    /// The sync weir-resident opens the store with, in place of
    /// `host.toml`: the cloud's origin, the job's principal and its source
    /// of tokens; or the words that refuse `TIMBER_CLOUD`, that name the
    /// setting not set where the job gives no means to ask its identity
    /// token, or that name `GITHUB_REPOSITORY_ID`. Nothing is reached.
    pub fn given(&self) -> Result<Given, String> {
        let tokens = self.tokens()?;
        self.gives_token().map_err(|unasked| unasked.to_string())?;
        let principal = self.principal()?.to_string();
        Ok(Given {
            origin: tokens.origin.clone(),
            principal,
            tokens: Arc::new(tokens),
        })
    }
}

/// The path of the cloud's trade of a job's identity token for a sync
/// token, under its origin.
pub const TRADE: &str = "/ci/v2/sync-token";

/// A job's source of sync tokens: each ask a trade, at the cloud's origin,
/// of an identity token the job is asked for then, the registry each 200
/// answer names kept where the job reads it.
#[derive(Clone)]
pub struct JobTokens {
    origin: Origin,
    job: Job,
    registry: Arc<Mutex<JobRegistry>>,
}

impl fmt::Debug for JobTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobTokens")
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

/// The cloud's answer to a trade it gives: its token, its store, its end,
/// and the drive's registry, `None` where the answer holds no `registry`
/// and its value, `null` among them, otherwise.
#[derive(Deserialize)]
struct Traded {
    token: String,
    store: String,
    expires_at: String,
    #[serde(default, deserialize_with = "present")]
    registry: Option<Value>,
}

/// A key's value, held where the key is there, `null` among them.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

/// The cloud's refusal of a trade: the check that refused it and its
/// words for a person.
#[derive(Deserialize)]
struct Refusal {
    refused: String,
    words: String,
}

impl JobTokens {
    /// The failure of the trade, its one try, as `failure`.
    fn failed(&self, failure: Failure) -> CallError {
        CallError::Failed {
            call: Call::SyncToken,
            origin: self.origin.as_str().to_string(),
            failure,
            tries: 1,
        }
    }

    /// One trade for the store `store`, blocking: the job's identity token
    /// for the cloud's origin, sent as the bearer of the trade with the
    /// body `{"store": store}` within [`WITHIN`], and the answer read. A
    /// 200 is the cloud's token, its store and its end in RFC 3339, and the
    /// drive's registry, kept as the job's whatever it names; 429,
    /// 502, 503 and 504 are busy, whatever their body; any other status
    /// whose body is `{ refused, words }` is the cloud's refusal; no
    /// connection is unreached; and any other answer is unreadable. No
    /// failure's words hold a part of either token. An identity token not
    /// had sends nothing, and fails the ask with the job's words.
    fn trade(&self, store: &str) -> Result<SyncToken, CallError> {
        let identity = self
            .job
            .identity_token(self.origin.as_str())
            .map_err(|unasked| {
                CallError::Given(format!(
                    "the job's identity token for {}: {unasked}",
                    self.origin.as_str()
                ))
            })?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(WITHIN))
            .http_status_as_error(false)
            .build()
            .into();
        let body = serde_json::json!({ "store": store }).to_string();
        let mut response = agent
            .post(&format!("{}{TRADE}", self.origin.as_str()))
            .header("Authorization", format!("Bearer {identity}"))
            .header("content-type", "application/json")
            .send(body.as_str())
            .map_err(|error| {
                self.failed(match error {
                    ureq::Error::Timeout(_) => Failure::Stopped { limit: WITHIN },
                    other => Failure::Unreached(other.to_string()),
                })
            })?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|error| self.failed(Failure::Unreached(error.to_string())))?;
        match status {
            200 => {
                let unreadable = |why: String| self.failed(Failure::Unreadable(why));
                let traded: Traded = serde_json::from_str(&text)
                    .map_err(|error| unreadable(format!("its answer {status}: {error}")))?;
                let ends =
                    OffsetDateTime::parse(&traded.expires_at, &Rfc3339).map_err(|error| {
                        unreadable(format!(
                            "its answer's expires_at `{}` is no moment in RFC 3339: {error}",
                            traded.expires_at
                        ))
                    })?;
                *self.registry.lock().unwrap_or_else(PoisonError::into_inner) =
                    JobRegistry::of(traded.registry.as_ref());
                Ok(SyncToken::new(&traded.token, &traded.store, ends))
            }
            429 | 502 | 503 | 504 => Err(self.failed(Failure::Busy { status, wait: None })),
            _ => match serde_json::from_str::<Refusal>(&text) {
                Ok(Refusal { refused, words }) => Err(self.failed(Failure::Refused {
                    status,
                    refused,
                    words,
                })),
                Err(_) => Err(self.failed(Failure::Unreadable(format!(
                    "it answered {status} with no refusal"
                )))),
            },
        }
    }
}

impl Tokens for JobTokens {
    /// A trade for `store_id`, run on tokio's blocking pool, whatever
    /// `held` is: weir asks only where the token it holds is due. `halt`
    /// ends the ask at once, and a halt set already sends nothing.
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        _held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        Box::pin(async move {
            if halt.halted() {
                return Err(self.failed(Failure::Halted));
            }
            let (tokens, store) = (self.clone(), store_id.to_string());
            let mut traded = pin!(tokio::task::spawn_blocking(move || tokens.trade(&store)));
            let mut halted = pin!(halt.wait());
            std::future::poll_fn(|context| {
                if halted.as_mut().poll(context).is_ready() {
                    return Poll::Ready(Err(self.failed(Failure::Halted)));
                }
                traded.as_mut().poll(context).map(|joined| {
                    joined.unwrap_or_else(|error| {
                        Err(self.failed(Failure::Unreached(format!(
                            "the trade's task ended: {error}"
                        ))))
                    })
                })
            })
            .await
        })
    }
}

/// How long a job's command waits for its store to be read from its
/// source before its first act, and for its object to take each write's
/// events: a token ask, the trade, a connection and a pull on a new
/// runner.
pub const WAIT: Duration = Duration::from_secs(60);

/// How long a job's command waits between two looks at its sync.
pub const LOOK_EVERY: Duration = Duration::from_millis(100);

/// Where a wait on the sync stands at one look: done, still waiting, or
/// ended with the words a command answers unreadable with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wait {
    Done,
    Waiting,
    Ended(String),
}

/// The wait before a job's first act on the store `id`, whose sync's
/// health is `health`, `waited` into a wait of `limit`: done once the
/// store is read from its source, connected with nothing waiting and its
/// copy caught up with its object, as [`read_of`] reads it, and for a
/// store with no backend; ended at once by the cloud's refusal of the
/// sync's token, in its words; and ended past `limit` with the sync's
/// words, as [`read_of`] gives them, weir's words of a copy behind among
/// them.
pub fn reached(health: &SyncHealth, id: &str, waited: Duration, limit: Duration) -> Wait {
    let SyncHealth::Cloud(cloud) = health else {
        return Wait::Done;
    };
    if let Some(refusal) = &cloud.token_refusal {
        return Wait::Ended(refusal.clone());
    }
    match read_of(health, false, id, None) {
        Ok(_) => Wait::Done,
        Err(_) if waited < limit => Wait::Waiting,
        Err(said) => Wait::Ended(past(&said, limit)),
    }
}

/// The wait after a job's write to the store `id`, whose sync's health is
/// `health`, `waited` into a wait of `limit`: done once no event waits to
/// go, and for a store with no backend; ended at once by the cloud's
/// refusal of a push, naming the store, the event and the cloud's reason,
/// or by its refusal of the sync's token, in its words; and ended past
/// `limit` with the sync's words, as [`read_of`] gives them.
pub fn taken(health: &SyncHealth, id: &str, waited: Duration, limit: Duration) -> Wait {
    let SyncHealth::Cloud(cloud) = health else {
        return Wait::Done;
    };
    if let Some(refusal) = &cloud.push_refusal {
        return Wait::Ended(format!(
            "the object of the store {id} refused its push of {}: {}",
            refusal.event, refusal.reason
        ));
    }
    if let Some(refusal) = &cloud.token_refusal {
        return Wait::Ended(refusal.clone());
    }
    if cloud.waiting == 0 {
        return Wait::Done;
    }
    if waited < limit {
        return Wait::Waiting;
    }
    let said = read_of(health, false, id, None).err().unwrap_or_else(|| {
        format!(
            "the store {id} holds {} events that its object has not taken",
            cloud.waiting
        )
    });
    Wait::Ended(past(&said, limit))
}

/// The sync's words `said` of a wait that ran out at `limit`.
fn past(said: &str, limit: Duration) -> String {
    format!(
        "{said}, and timber waited {} seconds for its sync",
        limit.as_secs()
    )
}

#[cfg(test)]
pub(crate) mod stand_ins {
    //! Stand-ins of a job for the library's unit tests: its settings, its
    //! token endpoint and the cloud, each on the loopback.

    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use serde_json::{json, Value};

    use super::*;
    use crate::profiles::loopback::Loopback;
    use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

    /// The job of `settings`, each a name and its value.
    pub(crate) fn job(settings: &[(&str, &str)]) -> Option<JobSync> {
        let settings: BTreeMap<String, String> = settings
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect();
        JobSync::reading(move |name| settings.get(name).cloned())
    }

    /// A stand-in of the job's token endpoint, its n-th ask answered with
    /// the identity token `id-<n>`.
    pub(crate) fn token_endpoint() -> Loopback {
        let asks = Arc::new(AtomicUsize::new(0));
        Loopback::start(move |_| {
            let n = asks.fetch_add(1, Ordering::SeqCst) + 1;
            (
                200,
                json!({ "count": 1, "value": format!("id-{n}") }).to_string(),
            )
        })
    }

    /// A stand-in cloud answering each trade with `status` and `body`.
    pub(crate) fn cloud(status: u16, body: Value) -> Loopback {
        Loopback::start(move |_| (status, body.to_string()))
    }

    /// A stand-in of the token endpoint of the job `job`, its n-th ask
    /// answered with the identity token `<job>-<n>`, so a stand-in cloud
    /// knows each trade by its job.
    pub(crate) fn token_endpoint_of(job: &'static str) -> Loopback {
        let asks = Arc::new(AtomicUsize::new(0));
        Loopback::start(move |_| {
            let n = asks.fetch_add(1, Ordering::SeqCst) + 1;
            (
                200,
                json!({ "count": 1, "value": format!("{job}-{n}") }).to_string(),
            )
        })
    }

    /// The job whose token URL is `endpoint`'s and whose cloud is
    /// `cloud`'s, of the repository `7`.
    pub(crate) fn standing_in(endpoint: &Loopback, cloud: &Loopback) -> JobSync {
        standing_in_at(endpoint, cloud.address())
    }

    /// The job whose token URL is `endpoint`'s and whose cloud is at
    /// `address`, of the repository `7`.
    pub(crate) fn standing_in_at(endpoint: &Loopback, address: &str) -> JobSync {
        let url = format!("{}/token?api-version=2.0", endpoint.address());
        let address = address.to_string();
        JobSync::reading(move |name| match name {
            GITHUB_ACTIONS => Some("true".into()),
            GITHUB_REPOSITORY_ID => Some("7".into()),
            TIMBER_CLOUD => Some(address.clone()),
            TOKEN_URL => Some(url.clone()),
            TOKEN_BEARER => Some("the job's bearer".into()),
            _ => None,
        })
        .expect("GITHUB_ACTIONS is true")
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::stand_ins::{cloud, job, standing_in, token_endpoint};
    use super::*;
    use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

    /// A job's settings: `GITHUB_ACTIONS`, its repository's id `7`, and
    /// the means to ask its identity token, with `more` after them.
    fn in_a_job(more: &[(&'static str, &'static str)]) -> JobSync {
        let mut settings = vec![
            (GITHUB_ACTIONS, "true"),
            (GITHUB_REPOSITORY_ID, "7"),
            (TOKEN_URL, "http://127.0.0.1:9/token?api-version=2.0"),
            (TOKEN_BEARER, "the job's bearer"),
        ];
        settings.extend_from_slice(more);
        job(&settings).expect("GITHUB_ACTIONS is true")
    }

    #[test]
    fn a_process_where_github_actions_is_not_true_is_no_job() {
        assert!(job(&[]).is_none());
        assert!(job(&[(GITHUB_ACTIONS, "false"), (GITHUB_REPOSITORY_ID, "7")]).is_none());
        assert!(job(&[(GITHUB_ACTIONS, "")]).is_none());
        assert!(job(&[(GITHUB_ACTIONS, "true")]).is_some());
    }

    #[test]
    fn a_job_that_sets_no_timber_cloud_syncs_at_timbers_cloud() {
        let job = in_a_job(&[]);
        assert_eq!(job.cloud().unwrap().as_str(), "https://app.timber.dev");
        let empty = in_a_job(&[(TIMBER_CLOUD, "")]);
        assert_eq!(empty.cloud().unwrap().as_str(), "https://app.timber.dev");
        let named = in_a_job(&[(TIMBER_CLOUD, "https://Cloud.Example/console/")]);
        assert_eq!(named.cloud().unwrap().as_str(), "https://cloud.example");
    }

    #[test]
    fn an_address_over_plain_http_is_refused_naming_timber_cloud_and_the_address() {
        let job = in_a_job(&[(TIMBER_CLOUD, "http://cloud.example")]);
        match job.cloud() {
            Err(SeamError::Refused(refusal)) => {
                assert_eq!(refusal.source, cloud_source());
                let said = refusal.said.unwrap_or_default();
                assert!(said.starts_with("TIMBER_CLOUD: "), "{said}");
                assert!(said.contains("`http://cloud.example`"), "{said}");
                assert!(said.contains("plain HTTP"), "{said}");
            }
            other => panic!("plain http answered {other:?}"),
        }
    }

    #[test]
    fn an_http_address_on_the_loopback_is_taken() {
        let job = in_a_job(&[(TIMBER_CLOUD, "http://127.0.0.1:8787")]);
        assert_eq!(job.cloud().unwrap().as_str(), "http://127.0.0.1:8787");
    }

    #[test]
    fn the_jobs_principal_is_its_repositorys_id() {
        assert_eq!(in_a_job(&[]).principal(), Ok("job:gh-repo-7"));
        for id in ["", "7a", "-7", " 7"] {
            let job = in_a_job(&[(GITHUB_REPOSITORY_ID, id)]);
            let words = job.principal().expect_err("the id was taken");
            assert!(words.contains(GITHUB_REPOSITORY_ID), "{words}");
        }
        let unset = job(&[(GITHUB_ACTIONS, "true")]).unwrap();
        let words = unset.principal().expect_err("no id was taken");
        assert!(words.contains("GITHUB_REPOSITORY_ID is not set"), "{words}");
    }

    #[test]
    fn a_job_that_gives_no_token_url_names_it() {
        assert_eq!(in_a_job(&[]).gives_token(), Ok(()));
        let job = job(&[
            (GITHUB_ACTIONS, "true"),
            (GITHUB_REPOSITORY_ID, "7"),
            (TOKEN_BEARER, "the job's bearer"),
        ])
        .unwrap();
        let not = job.gives_token().expect_err("the job gave a token");
        assert_eq!(not, Unasked::NotSet(TOKEN_URL));
        assert!(
            not.to_string().contains("ACTIONS_ID_TOKEN_REQUEST_URL"),
            "{not}"
        );
    }

    #[test]
    fn a_jobs_identity_token_is_asked_for_its_clouds_origin() {
        let endpoint = token_endpoint();
        let url = format!("{}/token?api-version=2.0", endpoint.address());
        let settings = [
            (GITHUB_ACTIONS, "true"),
            (TOKEN_URL, url.as_str()),
            (TOKEN_BEARER, "the job's bearer"),
        ];
        let timbers = job(&settings).unwrap();
        assert_eq!(timbers.identity_token(), Ok("id-1".to_string()));
        let mut staging = settings.to_vec();
        staging.push((TIMBER_CLOUD, "https://timber.example.com"));
        let staging = job(&staging).unwrap();
        assert_eq!(staging.identity_token(), Ok("id-2".to_string()));

        let audiences: Vec<_> = endpoint
            .asked_at("/token")
            .iter()
            .map(|asked| asked.query("audience").map(str::to_string))
            .collect();
        assert_eq!(
            audiences,
            [
                Some("https://app.timber.dev".to_string()),
                Some("https://timber.example.com".to_string())
            ]
        );
        let asked = endpoint.asked_at("/token");
        assert_eq!(
            asked[0].header("authorization"),
            Some("bearer the job's bearer")
        );

        let mut refused = settings.to_vec();
        refused.push((TIMBER_CLOUD, "ftp://timber.example"));
        match job(&refused).unwrap().identity_token() {
            Err(Unasked::Unreadable(words)) => {
                assert!(words.starts_with("TIMBER_CLOUD: "), "{words}");
                assert!(words.contains("ftp://timber.example"), "{words}");
            }
            other => panic!("a cloud of no origin answered {other:?}"),
        }
        assert_eq!(endpoint.asked_at("/token").len(), 2, "a token was asked");
    }

    /// The source's answer to an ask for `store`, on a runtime of its own.
    fn ask(tokens: &JobTokens, store: &str, halt: &Halt) -> Result<SyncToken, CallError> {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(tokens.token(store, None, halt))
    }

    /// The moment a stand-in cloud's token ends.
    const ENDS: &str = "2026-12-14T12:15:00Z";

    fn given() -> Value {
        json!({ "token": "bdj1.the-clouds-token", "store": "timber_d1", "expires_at": ENDS })
    }

    #[test]
    fn a_trade_given_sends_the_jobs_identity_token_for_the_clouds_origin() {
        let (endpoint, cloud) = (token_endpoint(), cloud(200, given()));
        let tokens = standing_in(&endpoint, &cloud).tokens().unwrap();
        let token = ask(&tokens, "timber_d1", &Halt::default()).unwrap();
        assert_eq!(token.token(), "bdj1.the-clouds-token");
        assert_eq!(token.store(), "timber_d1");
        assert_eq!(token.ends(), OffsetDateTime::parse(ENDS, &Rfc3339).unwrap());

        let asked = endpoint.asked_at("/token");
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0].query("audience"), Some(cloud.address()));
        assert_eq!(TRADE, "/ci/v2/sync-token");
        let traded = cloud.asked_at("/ci/v2/sync-token");
        assert_eq!(traded.len(), 1, "{traded:?}");
        assert_eq!(traded[0].method, "POST");
        assert_eq!(traded[0].header("authorization"), Some("Bearer id-1"));
        assert_eq!(traded[0].header("content-type"), Some("application/json"));
        let body: Value = serde_json::from_slice(&traded[0].body).unwrap();
        assert_eq!(body, json!({ "store": "timber_d1" }));
        assert_eq!(cloud.asked().len(), 1, "the cloud was asked more");
    }

    // Requirement: A job's trade names its drive's registry

    /// The job's registry after one trade for each of `answers`, the
    /// stand-in cloud answering each 200 with a token and `registry` as
    /// the answer gives it, none where it is `None`; each trade is given
    /// its token.
    fn registry_after(answers: &[Option<Value>]) -> JobRegistry {
        let bodies: Vec<String> = answers
            .iter()
            .map(|registry| {
                let mut answer = given();
                if let Some(registry) = registry {
                    answer["registry"] = registry.clone();
                }
                answer.to_string()
            })
            .collect();
        let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let cloud = crate::profiles::loopback::Loopback::start(move |_| {
            let n = asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            (200, bodies[n.min(bodies.len() - 1)].clone())
        });
        let endpoint = token_endpoint();
        let job = standing_in(&endpoint, &cloud);
        let tokens = job.tokens().unwrap();
        for _ in answers {
            let token = ask(&tokens, "timber_d1", &Halt::default()).unwrap();
            assert_eq!(token.token(), "bdj1.the-clouds-token");
        }
        assert_eq!(cloud.asked_at(TRADE).len(), answers.len());
        job.registry()
    }

    /// The registry `name` names, with the drive's `path` in it, `hosted`
    /// or not.
    fn signed(name: &str, path: &str, hosted: bool) -> SignedIn {
        SignedIn {
            name: name.into(),
            path: path.into(),
            hosted,
        }
    }

    /// A trade answer's `registry` that names `name`, `path` and `hosted`.
    fn answering(name: &str, path: &str, hosted: bool) -> Value {
        json!({ "name": name, "path": path, "hosted": hosted })
    }

    #[test]
    fn a_trades_registry_is_kept_as_the_jobs_and_names_no_failure() {
        let outside = registry_after(&[Some(answering("ghcr.io/acme-inc", "shop", false))]);
        assert_eq!(
            outside,
            JobRegistry::Named(signed("ghcr.io/acme-inc", "shop", false))
        );
        let JobRegistry::Named(outside) = outside else {
            unreachable!()
        };
        assert_eq!(outside.root(), "ghcr.io/acme-inc/shop");
        assert_eq!(registry_after(&[Some(Value::Null)]), JobRegistry::None);
        assert_eq!(registry_after(&[None]), JobRegistry::Unnamed(None));
        for value in [
            json!("registry.timber.dev/acme/shop"),
            json!({ "name": "ghcr.io/acme-inc", "path": "shop" }),
            json!({ "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false, "region": "eu" }),
            json!({ "name": "ghcr.io/acme-inc", "path": "shop", "hosted": "false" }),
            answering("https://ghcr.io", "shop", false),
        ] {
            assert_eq!(
                registry_after(&[Some(value.clone())]),
                JobRegistry::Unnamed(Some(value.to_string())),
                "{value}"
            );
        }
    }

    #[test]
    fn the_clouds_own_registry_is_kept_hosted() {
        let hosted = registry_after(&[Some(answering("registry.timber.dev/acme", "shop", true))]);
        assert_eq!(
            hosted,
            JobRegistry::Named(signed("registry.timber.dev/acme", "shop", true))
        );
        let JobRegistry::Named(hosted) = hosted else {
            unreachable!()
        };
        assert_eq!(hosted.root(), "registry.timber.dev/acme/shop");
        assert!(hosted.hosted);
    }

    #[test]
    fn a_job_a_test_stands_in_answers_its_registry_and_syncs_with_no_cloud() {
        let named = JobRegistry::Named(signed("localhost:5000/acme", "shop", false));
        let job = JobSync::answered(named.clone(), &[]);
        assert_eq!(job.registry(), named);
        assert!(!job.syncs());
        assert!(in_a_job(&[]).syncs());
        assert_eq!(in_a_job(&[]).registry(), JobRegistry::Unnamed(None));
    }

    #[test]
    fn a_second_trades_registry_replaces_the_firsts() {
        assert_eq!(
            registry_after(&[
                Some(answering("registry.timber.dev/acme", "shop", true)),
                Some(answering("ghcr.io/acme-inc", "store", false)),
            ]),
            JobRegistry::Named(signed("ghcr.io/acme-inc", "store", false))
        );
        assert_eq!(
            registry_after(&[
                Some(answering("registry.timber.dev/acme", "shop", true)),
                None
            ]),
            JobRegistry::Unnamed(None)
        );
    }

    #[test]
    fn each_trade_asks_and_sends_an_identity_token_of_its_own() {
        let (endpoint, cloud) = (token_endpoint(), cloud(200, given()));
        let tokens = standing_in(&endpoint, &cloud).tokens().unwrap();
        ask(&tokens, "timber_d1", &Halt::default()).unwrap();
        ask(&tokens, "timber_d1", &Halt::default()).unwrap();
        assert_eq!(endpoint.asked_at("/token").len(), 2);
        let bearers: Vec<_> = cloud
            .asked_at(TRADE)
            .iter()
            .map(|asked| asked.header("authorization").unwrap().to_string())
            .collect();
        assert_eq!(bearers, ["Bearer id-1", "Bearer id-2"]);
    }

    #[test]
    fn the_clouds_refusal_of_a_trade_names_its_status_its_check_and_its_words() {
        let words = "No drive of yours holds this repository.";
        let (endpoint, cloud) = (
            token_endpoint(),
            cloud(404, json!({ "refused": "store", "words": words })),
        );
        let tokens = standing_in(&endpoint, &cloud).tokens().unwrap();
        let refused = ask(&tokens, "timber_d1", &Halt::default()).expect_err("a token was given");
        assert_eq!(
            refused.failure(),
            Some(&Failure::Refused {
                status: 404,
                refused: "store".into(),
                words: words.into(),
            })
        );
        let said = refused.to_string();
        assert!(said.contains("404") && said.contains("`store`"), "{said}");
        assert!(said.contains(words), "{said}");
    }

    #[test]
    fn a_busy_cloud_is_no_refusal() {
        let (endpoint, cloud) = (
            token_endpoint(),
            cloud(503, json!({ "refused": "busy", "words": "Try later." })),
        );
        let tokens = standing_in(&endpoint, &cloud).tokens().unwrap();
        let busy = ask(&tokens, "timber_d1", &Halt::default()).expect_err("a token was given");
        assert_eq!(
            busy.failure(),
            Some(&Failure::Busy {
                status: 503,
                wait: None
            })
        );
        assert!(busy.to_string().contains("503"), "{busy}");
    }

    #[test]
    fn a_halt_set_already_sends_nothing() {
        let (endpoint, cloud) = (token_endpoint(), cloud(200, given()));
        let tokens = standing_in(&endpoint, &cloud).tokens().unwrap();
        let halt = Halt::default();
        halt.halt();
        let halted = ask(&tokens, "timber_d1", &halt).expect_err("a token was given");
        assert_eq!(halted.failure(), Some(&Failure::Halted));
        assert!(endpoint.asked().is_empty());
        assert!(cloud.asked().is_empty());
    }

    // Requirement: A job's command reaches its store before it acts
    // Requirement: A job's write waits until its object takes it

    /// A store's sync, connected or not, with `waiting` events, its copy
    /// caught up with its object at event 3, and no failure or refusal.
    fn sync(connected: bool, waiting: usize) -> weir_resident::health::CloudSync {
        weir_resident::health::CloudSync {
            waiting,
            ..at(connected, Some(3), 3)
        }
    }

    /// A store's sync, connected or not, with nothing waiting, whose
    /// object's head is `object` as its last pull had it, or none where no
    /// pull has had its answer, and whose copy holds its events up to
    /// `copy`, caught up as weir's heads say.
    fn at(connected: bool, object: Option<i64>, copy: i64) -> weir_resident::health::CloudSync {
        let heads = weir_resident::health::Heads { object, copy };
        weir_resident::health::CloudSync {
            connected,
            waiting: 0,
            caught_up: heads.caught_up(),
            heads,
            last_error: None,
            token_refusal: None,
            push_refusal: None,
            last_answer: None,
            facts_refusal: None,
            head_refusal: None,
            proof: None,
        }
    }

    /// The first look of `healths`, each a look [`LOOK_EVERY`] after the
    /// one before, at which `wait` is not waiting, with that look's place.
    fn walk(
        healths: &[SyncHealth],
        wait: fn(&SyncHealth, &str, Duration, Duration) -> Wait,
    ) -> (usize, Wait) {
        for (look, health) in healths.iter().enumerate() {
            let waited = LOOK_EVERY * u32::try_from(look).unwrap();
            match wait(health, "timber_d1", waited, WAIT) {
                Wait::Waiting => {}
                done => return (look, done),
            }
        }
        (healths.len(), Wait::Waiting)
    }

    #[test]
    fn a_store_not_connected_then_connected_with_nothing_waiting_and_caught_up_is_read_from_its_source(
    ) {
        let healths = [
            SyncHealth::Cloud(sync(false, 0)),
            SyncHealth::Cloud(sync(false, 0)),
            SyncHealth::Cloud(sync(true, 1)),
            SyncHealth::Cloud(sync(true, 0)),
        ];
        assert_eq!(walk(&healths, reached), (3, Wait::Done));
        assert_eq!(walk(&[SyncHealth::NoBackend], reached), (0, Wait::Done));
    }

    #[test]
    fn a_new_runners_copy_connected_with_nothing_waiting_is_waited_for_until_it_has_caught_up() {
        let healths = [
            SyncHealth::Cloud(at(false, None, 0)),
            SyncHealth::Cloud(at(true, None, 0)),
            SyncHealth::Cloud(at(true, Some(3), 0)),
            SyncHealth::Cloud(at(true, Some(3), 2)),
            SyncHealth::Cloud(at(true, Some(3), 3)),
        ];
        assert_eq!(walk(&healths, reached), (4, Wait::Done));
        let empty = SyncHealth::Cloud(at(true, Some(0), 0));
        assert_eq!(walk(&[empty], reached), (0, Wait::Done));
    }

    #[test]
    fn a_copy_that_has_not_caught_up_past_the_wait_ends_it_in_weirs_words() {
        let past = WAIT + LOOK_EVERY;
        let behind = SyncHealth::Cloud(at(true, Some(3), 1));
        assert_eq!(
            reached(&behind, "timber_d1", WAIT - LOOK_EVERY, WAIT),
            Wait::Waiting
        );
        let Wait::Ended(said) = reached(&behind, "timber_d1", past, WAIT) else {
            panic!("the first wait did not end past its limit");
        };
        assert_eq!(
            said,
            "the copy of the store timber_d1 has not caught up with its object: the object's \
             head was event 3 when the sync connected, and the copy holds its events up to \
             event 1, and timber waited 60 seconds for its sync"
        );
        let Wait::Ended(said) = reached(
            &SyncHealth::Cloud(at(true, None, 0)),
            "timber_d1",
            past,
            WAIT,
        ) else {
            panic!("the first wait did not end past its limit");
        };
        assert!(
            said.contains("no pull of the sync has had the object's answer"),
            "{said}"
        );
        assert!(
            !said.contains("absent") && !said.contains("empty"),
            "{said}"
        );
    }

    #[test]
    fn a_token_refusal_ends_the_first_wait_at_once_with_the_clouds_words() {
        let words = "the sync of timber_d1 asks for no token for an hour after the cloud's \
                     refusal: the sync token call with https://app.timber.dev was refused 404, \
                     `store`: No drive of yours holds this repository.";
        let refused = SyncHealth::Cloud(weir_resident::health::CloudSync {
            token_refusal: Some(words.into()),
            ..sync(false, 0)
        });
        let healths = [SyncHealth::Cloud(sync(false, 0)), refused];
        assert_eq!(walk(&healths, reached), (1, Wait::Ended(words.into())));
    }

    #[test]
    fn a_write_is_taken_once_no_event_waits_and_not_before() {
        let healths = [
            SyncHealth::Cloud(sync(false, 1)),
            SyncHealth::Cloud(sync(true, 1)),
            SyncHealth::Cloud(sync(true, 0)),
        ];
        assert_eq!(walk(&healths, taken), (2, Wait::Done));
        assert_eq!(walk(&[SyncHealth::NoBackend], taken), (0, Wait::Done));
    }

    #[test]
    fn a_push_refusal_ends_the_writes_wait_at_once_naming_the_event_and_the_reason() {
        let refused = SyncHealth::Cloud(weir_resident::health::CloudSync {
            push_refusal: Some(weir_resident::health::PushRefusal {
                event: "v1.Promoted".into(),
                reason: "v1.Promoted is not a version the store speaks".into(),
                since: OffsetDateTime::UNIX_EPOCH,
            }),
            ..sync(true, 1)
        });
        let (look, ended) = walk(&[SyncHealth::Cloud(sync(true, 1)), refused], taken);
        assert_eq!(look, 1);
        let Wait::Ended(said) = ended else {
            panic!("the push refusal answered {ended:?}");
        };
        assert!(said.contains("timber_d1"), "{said}");
        assert!(said.contains("v1.Promoted"), "{said}");
        assert!(said.contains("is not a version the store speaks"), "{said}");
    }

    #[test]
    fn a_wait_past_its_limit_ends_with_the_syncs_words() {
        let past = WAIT + LOOK_EVERY;
        let failed = SyncHealth::Cloud(weir_resident::health::CloudSync {
            last_error: Some(weir_resident::health::SyncFailure {
                words: "the socket to http://127.0.0.1:9 did not open".into(),
                at: OffsetDateTime::UNIX_EPOCH,
            }),
            ..sync(false, 0)
        });
        assert_eq!(
            reached(&failed, "timber_d1", WAIT - LOOK_EVERY, WAIT),
            Wait::Waiting
        );
        let Wait::Ended(said) = reached(&failed, "timber_d1", past, WAIT) else {
            panic!("the first wait did not end past its limit");
        };
        assert!(
            said.contains("the socket to http://127.0.0.1:9 did not open"),
            "{said}"
        );
        assert!(said.contains("60 seconds"), "{said}");
        let Wait::Ended(said) = taken(&SyncHealth::Cloud(sync(true, 2)), "timber_d1", past, WAIT)
        else {
            panic!("the write's wait did not end past its limit");
        };
        assert!(
            said.contains("the store timber_d1 holds 2 events that its object has not taken"),
            "{said}"
        );
        assert_eq!(
            taken(
                &SyncHealth::Cloud(sync(true, 2)),
                "timber_d1",
                WAIT - LOOK_EVERY,
                WAIT
            ),
            Wait::Waiting
        );
    }
}
