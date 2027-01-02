//! The sign-in of a job or of an attached host to the cloud's own registry,
//! the one it marks hosted for the drive, or the one that timber knows as the
//! cloud's where the account names another now: the client of that
//! registry's host answers each `Bearer` challenge with a token asked at
//! that moment, as the refresh token of the challenge's realm: a job's
//! identity token for the cloud's origin, or the registry statement for it
//! that weir signs with the host's key, which the serving process gives. It
//! reads no Docker configuration for the host, so neither a password a
//! job's step wrote for it nor a person's login is ever sent
//! (docker-credential-timber-signs-in-to-the-clouds-registry,
//! a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//! The token goes only to a realm at the cloud's origin, read as weir
//! reads a cloud's address: a realm anywhere else is refused, naming it
//! and the cloud's origin, before any token is asked. The token is held
//! only inside the `Bearer` the realm answers, in the client's memory,
//! and written nowhere (timber-keeps-no-credential).

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use timber_seams::{SeamError, SeamResult, Source, Why};
use weir_attach::Origin;

use crate::profiles::drive_store::drive::client::{Client, HostStatement};
use crate::profiles::drive_store::drive::job::{JobRegistry, JobSync};
use crate::profiles::drive_store::drive::protocol::statement_for;
use crate::profiles::store::End;

/// Each of timber's clouds, production's and the test copy's, by its origin,
/// and the host its own registry answers at
/// (boomdrive-runs-its-own-registry-on-cloudflare).
const REGISTRIES: [(&str, &str); 2] = [
    ("https://app.timber.dev", "registry.timber.dev"),
    ("https://timber.codecorral.dev", "registry.codecorral.dev"),
];

/// What gives the token of a sign-in to the cloud's own registry.
#[derive(Clone)]
pub enum Asks {
    /// A job, its identity token.
    Job(JobSync),
    /// An attached host, its registry statement, asked of the serving
    /// process by the client of the drive's store.
    Host(Client),
}

impl fmt::Debug for Asks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Asks::Job(job) => f.debug_tuple("Job").field(job).finish(),
            Asks::Host(_) => f.write_str("Host"),
        }
    }
}

/// The cloud's own registry a job or an attached host signs in to as
/// itself: the registry's host, as a registry's root names it, the cloud's
/// origin, and what gives the token.
#[derive(Clone, Debug)]
pub struct Hosted {
    host: String,
    cloud: Origin,
    asks: Asks,
}

impl Hosted {
    /// The registry at `host`, such as `registry.timber.dev`, signed in to
    /// with the token that `asks` gives for `cloud`. Nothing is reached.
    pub fn new(host: &str, cloud: Origin, asks: Asks) -> Hosted {
        Hosted {
            host: host.to_string(),
            cloud,
            asks,
        }
    }

    /// The own registry of `cloud`, whatever registry an account names now,
    /// signed in to with the token that `asks` gives for it; none where the
    /// cloud is none of timber's. Nothing is reached.
    pub fn own(cloud: Origin, asks: Asks) -> Option<Hosted> {
        own_host(&cloud).map(|host| Hosted::new(&host, cloud, asks))
    }

    /// The own registry of `job`'s cloud, signed in to as the job, for a
    /// caller that no trade told the drive's registry; none where the cloud
    /// is none of timber's, and refused naming `TIMBER_CLOUD` where its
    /// address is no origin. Nothing is reached.
    pub fn of_job(job: &JobSync) -> SeamResult<Option<Hosted>> {
        Ok(Hosted::own(job.cloud()?.clone(), Asks::Job(job.clone())))
    }

    /// The hosted registry's host.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// Whether `address`, a host and its port where it names one, is the
    /// hosted registry's, whatever its letters' case: the one reading by
    /// which timber's client and the credential helper sign in there and
    /// nowhere else.
    pub fn is_at(&self, address: &str) -> bool {
        self.host.eq_ignore_ascii_case(address)
    }

    /// The cloud's origin, the one realm's origin the token goes to.
    pub fn cloud(&self) -> &Origin {
        &self.cloud
    }

    /// The job's identity token, or a new registry statement of the host's,
    /// for the cloud's origin, asked now and over by `end`; unreadable
    /// naming the token and that origin, in the job's or the serving
    /// process's words, where it cannot be had, and with nothing asked once
    /// `end` is over.
    pub(super) fn token(&self, end: End, source: &Source) -> SeamResult<String> {
        let cloud = self.cloud.as_str();
        let unread = |said: String| {
            let what = match &self.asks {
                Asks::Job(_) => format!("the job's identity token for {cloud}"),
                Asks::Host(_) => statement_for(cloud),
            };
            SeamError::unreadable(source, what, Some(said))
        };
        let left = end.left().map_err(|over| unread(over.to_string()))?;
        match &self.asks {
            Asks::Job(job) => match left {
                Some(left) => job.identity_token_within(left),
                None => job.identity_token(),
            }
            .map_err(|unasked| unread(unasked.to_string())),
            Asks::Host(client) => client
                .registry_statement(cloud, left)
                .map(HostStatement::into_text)
                .map_err(|not| unread(not.to_string())),
        }
    }

    /// That `realm`, a challenge's, is at the cloud's origin; refused
    /// naming the realm as `named`, as every answer names an address
    /// (no-tool-repeats-a-secret-or-a-private-name), and the cloud's origin
    /// otherwise, a realm that is no origin weir takes among them, so no
    /// token is asked for it.
    pub(super) fn admits(&self, realm: &str, named: &str, source: &Source) -> SeamResult<()> {
        match Origin::of_address(realm) {
            Ok(origin) if origin == self.cloud => Ok(()),
            _ => {
                let token = match &self.asks {
                    Asks::Job(_) => "the job's identity token",
                    Asks::Host(_) => "the host's registry statement",
                };
                Err(SeamError::refused(
                    source,
                    Why::Said,
                    Some(format!(
                        "the registry {} asks for its token at {named}, which is not at the \
                         cloud's origin {}, and {token} goes only to the cloud's token service",
                        self.host,
                        self.cloud.as_str()
                    )),
                ))
            }
        }
    }
}

/// The host that the own registry of `cloud` answers at, where the cloud is
/// one of timber's.
fn own_host(cloud: &Origin) -> Option<String> {
    #[cfg(test)]
    if let Some(host) = stand_ins::own_host(cloud) {
        return Some(host);
    }
    REGISTRIES
        .iter()
        .find(|(origin, _)| *origin == cloud.as_str())
        .map(|(_, host)| host.to_string())
}

/// Whether `realm`, a challenge's, is at the origin of one of timber's
/// clouds.
fn at_timbers_cloud(realm: &str) -> bool {
    Origin::of_address(realm).is_ok_and(|realm| {
        REGISTRIES
            .iter()
            .any(|(origin, _)| *origin == realm.as_str())
    })
}

/// The sign-in of a reader on an attached host, which binds no registry of
/// the cloud's: the drive it reads for, the cloud's origin or the words that
/// refuse `TIMBER_CLOUD`, and the client that asks the serving process which
/// registry the cloud names for the drive. That is asked one time for all
/// its clones, and only once a registry names a realm at the cloud's origin,
/// so a registry that needs no such sign-in is read with the cloud away.
#[derive(Clone)]
pub struct Attached {
    drive: String,
    cloud: Result<Origin, String>,
    client: Client,
    named: Arc<Mutex<Option<SeamResult<JobRegistry>>>>,
}

impl fmt::Debug for Attached {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attached")
            .field("drive", &self.drive)
            .field("cloud", &self.cloud)
            .finish_non_exhaustive()
    }
}

impl Attached {
    /// The sign-in for `drive`, whose store `client` asks for, at `cloud`.
    /// Nothing is reached.
    pub fn new(drive: &str, cloud: Result<Origin, String>, client: Client) -> Attached {
        Attached {
            drive: drive.to_string(),
            cloud,
            client,
            named: Arc::default(),
        }
    }

    /// The host's sign-in at the registry `host`, whose challenge names
    /// `realm`: none where the realm is not at the cloud's origin, the cloud
    /// not asked, or where `host` is neither the one the cloud marks hosted
    /// for the drive nor the cloud's own registry's, which keeps what was
    /// published there before the account named another
    /// (a-published-version-stays-where-it-was-published). Unreadable saying
    /// so where the cloud cannot be asked by `end`, which an ask with no end
    /// alone keeps for the next.
    pub(super) fn at(
        &self,
        host: &str,
        realm: &str,
        end: End,
        source: &Source,
    ) -> SeamResult<Option<Hosted>> {
        let Ok(cloud) = &self.cloud else {
            return Ok(None);
        };
        if Origin::of_address(realm).ok().as_ref() != Some(cloud) {
            return Ok(None);
        }
        let unread = |said: String| {
            let said = format!(
                "the registry asks for a sign-in at {}, and the cloud could not be asked whether \
                 it is the registry of the drive {}, where this computer signs in as itself, so \
                 no sign-in was sent: {said}",
                cloud.as_str(),
                self.drive
            );
            SeamError::unreadable(source, format!("the sign-in to {host}"), Some(said))
        };
        let left = end.left().map_err(|over| unread(over.to_string()))?;
        let mut named = self.named.lock().unwrap_or_else(PoisonError::into_inner);
        let answered = match &*named {
            Some(answered) => answered.clone(),
            None => {
                let answered = self.client.attached_registry(left);
                if answered.is_ok() || left.is_none() {
                    *named = Some(answered.clone());
                }
                answered
            }
        };
        let asks = Asks::Host(self.client.clone());
        let hosted = match answered.map_err(|not| unread(not.to_string()))? {
            JobRegistry::Named(registry) if registry.hosted => {
                Some(Hosted::new(registry.host(), cloud.clone(), asks))
            }
            _ => Hosted::own(cloud.clone(), asks),
        };
        Ok(hosted.filter(|hosted| hosted.is_at(host)))
    }
}

/// What a refusal says before the registry's words where the registry at
/// `host` asks for a sign-in, with `realm` where its challenge names one,
/// and no login is held for it: the login that would be used, or, where the
/// realm is a cloud's, whose sign-in it takes. `attached` is the reader's
/// sign-in on an attached host.
pub(super) fn none_given(host: &str, realm: Option<&str>, attached: Option<&Attached>) -> String {
    let login = format!(
        "the Docker configuration holds no login for it, which `docker login {host}` gives"
    );
    let cloud = attached.map(|attached| &attached.cloud);
    let why = match (realm, cloud) {
        (Some(_), Some(Err(words))) => {
            format!("{login}, and this computer signs in as itself to no cloud, since {words}")
        }
        (Some(realm), Some(Ok(cloud)))
            if Origin::of_address(realm).ok().as_ref() == Some(cloud) =>
        {
            "this computer signs in as itself only at the cloud's own registry, which is not this \
             one, and the Docker configuration holds no login for it"
                .into()
        }
        (Some(realm), _) if at_timbers_cloud(realm) => {
            "it takes the sign-in of a computer that is attached to the drive's account, or of a \
             job of the drive, and this command runs as neither"
                .into()
        }
        _ => login,
    };
    format!("the registry {host} asks for a sign-in, and none was given: {why}")
}

#[cfg(test)]
pub(crate) mod stand_ins {
    //! Stand-ins of the cloud's own registry's sign-in for the library's
    //! unit tests: a realm served in the test's process, a Docker
    //! configuration holding a password for a stub's host, and a job's
    //! sign-in at a stub's host whose cloud is a served realm.

    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    use base64::Engine as _;
    use weir_attach::Origin;

    use super::{Asks, Hosted};
    use crate::profiles::drive_store::drive::job::stand_ins::standing_in_at;
    use crate::profiles::loopback::Loopback;
    use crate::profiles::store::registry::stub::Stub;
    use crate::profiles::store::SignIn;

    /// One request a realm was asked: its method, its path with query,
    /// its `authorization`, and its body as text.
    #[derive(Clone, Debug)]
    pub(crate) struct Realmed {
        pub method: String,
        pub path: String,
        pub authorization: Option<String>,
        pub body: String,
    }

    impl Realmed {
        /// The form's or the query's value of `key`, decoded.
        pub(crate) fn field(&self, key: &str) -> Option<String> {
            let query = self.path.split_once('?').map(|(_, q)| q).unwrap_or("");
            [self.body.as_str(), query]
                .into_iter()
                .flat_map(|text| text.split('&'))
                .filter_map(|pair| pair.split_once('='))
                .find(|(k, _)| *k == key)
                .map(|(_, v)| {
                    url::form_urlencoded::parse(format!("v={v}").as_bytes())
                        .next()
                        .map(|(_, v)| v.into_owned())
                        .unwrap_or_default()
                })
        }
    }

    /// Every request a realm was asked, in order.
    pub(crate) type Realm = Arc<Mutex<Vec<Realmed>>>;

    thread_local! {
        /// The stand-in of timber's cloud in this thread's test: its origin,
        /// and the host of its own registry.
        static OWN: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    }

    /// The cloud served at the port `cloud` taken on this thread as one of
    /// timber's, whose own registry is `stub`.
    pub(crate) fn owns(cloud: u16, stub: &Stub) {
        let origin = format!("http://127.0.0.1:{cloud}");
        OWN.set(Some((origin, format!("127.0.0.1:{}", stub.port))));
    }

    /// The host of the own registry of `cloud`, where [`owns`] gave it one.
    pub(super) fn own_host(cloud: &Origin) -> Option<String> {
        OWN.with_borrow(|own| {
            own.as_ref()
                .filter(|(origin, _)| origin == cloud.as_str())
                .map(|(_, host)| host.clone())
        })
    }

    /// A realm served in the test's process, answering each ask with a
    /// token that is the scope it was asked for; its port and every
    /// request it was asked.
    pub(crate) fn realm() -> (u16, Realm) {
        realm_giving(|ask| Ok(ask.field("scope").unwrap_or_default()))
    }

    /// [`realm`] answering each ask with the token that `gives` makes of it,
    /// or 403 in its words.
    pub(crate) fn realm_giving(
        gives: impl Fn(&Realmed) -> Result<String, String> + Send + Sync + 'static,
    ) -> (u16, Realm) {
        let asked: Realm = Arc::default();
        let kept = asked.clone();
        let port = crate::profiles::store::registry::served::serve(move |request| {
            let realmed = Realmed {
                method: request.method().to_string(),
                path: request.path().to_string(),
                authorization: request
                    .headers()
                    .into_iter()
                    .find(|(n, _)| n == "authorization")
                    .map(|(_, v)| v),
                body: String::from_utf8_lossy(&request.body).into_owned(),
            };
            let given = gives(&realmed);
            kept.lock().unwrap().push(realmed);
            let (status, body) = match given {
                Ok(token) => ("200 OK", serde_json::json!({ "token": token })),
                Err(words) => ("403 Forbidden", serde_json::json!({ "words": words })),
            };
            let body = body.to_string();
            Some(
                format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\n\
                     content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .into_bytes(),
            )
        });
        (port, asked)
    }

    /// The Docker `auth` of `someone:password`.
    pub(crate) fn basic() -> String {
        base64::engine::general_purpose::STANDARD.encode("someone:password")
    }

    /// A Docker configuration holding `someone:password` for each of
    /// `stubs`' hosts.
    pub(crate) fn passwords(stubs: &[&Stub]) -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().unwrap();
        let auths: serde_json::Map<String, serde_json::Value> = stubs
            .iter()
            .map(|stub| {
                (
                    format!("127.0.0.1:{}", stub.port),
                    serde_json::json!({ "auth": basic() }),
                )
            })
            .collect();
        std::fs::write(
            dir.path().join("config.json"),
            serde_json::json!({ "auths": auths }).to_string(),
        )
        .unwrap();
        dir
    }

    /// A job whose cloud is at the realm served at `cloud`, its token
    /// endpoint `endpoint`'s, signed in as itself at `stub`'s host.
    pub(crate) fn signed_in(endpoint: &Loopback, cloud: u16, stub: &Stub) -> SignIn {
        let address = format!("http://127.0.0.1:{cloud}");
        SignIn::hosted(Hosted::new(
            &format!("127.0.0.1:{}", stub.port),
            Origin::of_address(&address).unwrap(),
            Asks::Job(standing_in_at(endpoint, &address)),
        ))
    }

    /// The audience of each identity token `endpoint` was asked for.
    pub(crate) fn audiences(endpoint: &Loopback) -> Vec<String> {
        endpoint
            .asked_at("/token")
            .iter()
            .map(|asked| asked.query("audience").unwrap_or_default().to_string())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use tempfile::TempDir;
    use timber_seams::Seam;
    use ureq::http::Method;

    use super::super::client::{Address, Client as RegistryClient};
    use super::super::{served, under_docker_config};
    use super::*;
    use crate::profiles::drive_store::drive::client::Starter;
    use crate::profiles::drive_store::drive::job::stand_ins::{standing_in_at, token_endpoint};
    use crate::profiles::drive_store::drive::protocol::{Answer, PROTOCOL};
    use crate::profiles::drive_store::drive::stand_in::{hello, ok, Does, StandIn};

    const CLOUD: &str = "https://cloud.example";

    #[test]
    fn a_read_whose_end_is_over_asks_no_identity_token() {
        let endpoint = token_endpoint();
        let hosted = Hosted::new(
            "registry.example",
            Origin::of_address(CLOUD).unwrap(),
            Asks::Job(standing_in_at(&endpoint, CLOUD)),
        );
        let source = Source::new(Seam::Store, "test");
        let Err(SeamError::Unreadable(not)) = hosted.token(End::after(Duration::ZERO), &source)
        else {
            panic!("a token was answered once the end was over")
        };
        assert_eq!(not.what, format!("the job's identity token for {CLOUD}"));
        assert!(not.said.unwrap().contains("its time was over"));
        assert!(stand_ins::audiences(&endpoint).is_empty());

        let within = End::after(Duration::from_secs(60));
        assert_eq!(hosted.token(within, &source), Ok("id-1".into()));
        assert_eq!(stand_ins::audiences(&endpoint), [CLOUD]);
    }

    // Requirement: A host signs in to the hosted registry with its statement
    // Requirement: The host's statement goes only to the cloud's realm

    /// The repository of a host's push in these tests.
    const CACHE: &str = "acme/shop/acme/site/cache/moon";

    /// A registry served in the test's process that answers its n-th
    /// request, from 1, 401 with a challenge of `realm` where `challenges`
    /// says so, and 201 otherwise; its host and each `authorization` it was
    /// sent.
    fn registry(
        realm: &str,
        challenges: impl Fn(usize) -> bool + Send + Sync + 'static,
    ) -> (String, Arc<Mutex<Vec<Option<String>>>>) {
        let sent: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
        let kept = Arc::clone(&sent);
        let challenge = format!("www-authenticate: Bearer realm=\"{realm}\"\r\n");
        let port = served::serve(move |request| {
            let authorization = request
                .headers()
                .into_iter()
                .find(|(name, _)| name == "authorization");
            let mut sent = kept.lock().unwrap();
            sent.push(authorization.map(|(_, value)| value));
            let (status, header) = match challenges(sent.len()) {
                true => ("401 Unauthorized", challenge.as_str()),
                false => ("201 Created", ""),
            };
            let head = format!("HTTP/1.1 {status}\r\n{header}content-length: 0\r\n");
            Some(format!("{head}connection: close\r\n\r\n").into_bytes())
        });
        (format!("127.0.0.1:{port}"), sent)
    }

    /// A serving process in `state` that does `does` with each line, and
    /// the client of the registry at `host`, signed in as the host at the
    /// cloud `cloud` through it.
    fn attached(
        state: &Path,
        host: &str,
        cloud: &str,
        does: impl Fn(&str) -> Does + Send + Sync + 'static,
    ) -> (StandIn, RegistryClient) {
        let process = StandIn::start(state, hello(PROTOCOL, "0.51.0", true), None, does);
        let repository = timber_seams::RepositoryName {
            owner: "acme".into(),
            name: "site".into(),
        };
        let drive = weir_resident::store::DriveId::new("d1").unwrap();
        let start: Starter = Arc::new(|| panic!("a sign-in started a serving process"));
        let store = Client::new(state, &drive, &repository, &[], None, None, start);
        let cloud = Origin::of_address(cloud).unwrap();
        let mut client = RegistryClient::new(host, &Source::new(Seam::Store, "test"));
        client.signing_in(Some(Hosted::new(host, cloud, Asks::Host(store))));
        (process, client)
    }

    /// An entry written to [`CACHE`] through `client`.
    fn put(client: &RegistryClient, host: &str) -> SeamResult<u16> {
        let url = Address::under(&format!("http://{host}"), &format!("/v2/{CACHE}/x"));
        client
            .send(CACHE, Method::PUT, &url, &[], Some(b"an entry"))
            .map(|answered| answered.status.as_u16())
    }

    // Requirement: A sign-in that is missing is said

    #[test]
    fn a_realm_that_refuses_an_ask_with_no_login_is_told_as_a_missing_sign_in() {
        let realm = served::serve(|_| {
            let head = "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n";
            Some(format!("{head}connection: close\r\n\r\n").into_bytes())
        });
        let (host, _) = registry(&format!("http://127.0.0.1:{realm}/token"), |_| true);
        let client = RegistryClient::new(&host, &Source::new(Seam::Store, "test"));
        let none = TempDir::new().unwrap();
        let Err(SeamError::Refused(refused)) =
            under_docker_config(none.path(), || put(&client, &host))
        else {
            panic!("a realm that answers 404 gave a token")
        };
        assert_eq!(
            refused.said.unwrap(),
            format!("{}: 404 Not Found", none_given(&host, None, None))
        );
    }

    #[test]
    fn a_realm_that_needs_no_login_is_told_as_no_missing_sign_in() {
        let (realm, _) = stand_ins::realm();
        let (host, _) = registry(&format!("http://127.0.0.1:{realm}/token"), |n| n == 1);
        let client = RegistryClient::new(&host, &Source::new(Seam::Store, "test"));
        let none = TempDir::new().unwrap();
        let written = under_docker_config(none.path(), || put(&client, &host));
        assert_eq!(written, Ok(201));
    }

    #[test]
    fn a_missing_sign_in_at_timbers_cloud_names_the_computer_that_has_one() {
        let at = |realm| none_given("registry.timber.dev", Some(realm), None);
        let itself = "a computer that is attached to the drive's account";
        assert!(at("https://app.timber.dev/registry/token").contains(itself));
        assert!(!at("https://auth.example/token").contains(itself));
    }

    #[test]
    fn a_host_signs_in_with_a_new_statement_at_each_challenge() {
        let (port, realmed) = stand_ins::realm();
        let cloud = format!("http://127.0.0.1:{port}");
        // The second entry's request, the third, is answered as one whose
        // token is over.
        let (host, sent) = registry(&format!("{cloud}/registry/token"), |n| n == 1 || n == 3);
        let state = TempDir::new().unwrap();
        let given = AtomicUsize::new(0);
        let (process, client) = attached(state.path(), &host, &cloud, move |_| {
            let n = given.fetch_add(1, Ordering::SeqCst) + 1;
            ok(format!("statement-{n}").into())
        });
        let login = TempDir::new().unwrap();
        let auths = serde_json::json!({ "auths": { &host: { "auth": stand_ins::basic() } } });
        std::fs::write(login.path().join("config.json"), auths.to_string()).unwrap();
        under_docker_config(login.path(), || {
            assert_eq!(put(&client, &host), Ok(201));
            assert_eq!(put(&client, &host), Ok(201));
        });

        let realmed = realmed.lock().unwrap().clone();
        assert_eq!(realmed.len(), 2, "{realmed:#?}");
        for (n, ask) in realmed.iter().enumerate() {
            assert_eq!((ask.method.as_str(), &ask.authorization), ("POST", &None));
            assert_eq!(ask.path, "/registry/token");
            assert_eq!(ask.field("grant_type").as_deref(), Some("refresh_token"));
            let statement = format!("statement-{}", n + 1);
            assert_eq!(ask.field("refresh_token"), Some(statement));
            let scope = format!("repository:{CACHE}:pull,push");
            assert_eq!(ask.field("scope"), Some(scope));
        }
        let sent = sent.lock().unwrap();
        assert!(sent[0].is_none());
        assert!(sent[1..]
            .iter()
            .all(|sent| sent.as_deref().unwrap().starts_with("Bearer ")));
        let heard = process.heard();
        assert_eq!(heard.len(), 2, "{heard:?}");
        assert!(heard.iter().all(|line| line.contains(&cloud)), "{heard:?}");
    }

    #[test]
    fn a_hosts_statement_is_not_asked_for_a_realm_elsewhere() {
        let (host, sent) = registry("https://tokens.example/token", |_| true);
        let state = TempDir::new().unwrap();
        let (process, client) = attached(state.path(), &host, CLOUD, |line| {
            panic!("the serving process was asked {line}")
        });
        let Err(SeamError::Refused(not)) = put(&client, &host) else {
            panic!("a realm elsewhere was asked")
        };
        let said = not.said.unwrap();
        for named in [
            "https://tokens.example/token",
            CLOUD,
            "the host's registry statement",
        ] {
            assert!(said.contains(named), "{said}");
        }
        assert!(process.heard().is_empty());
        assert_eq!(sent.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_hosted_realm_is_at_the_clouds_scheme_host_and_port_alone() {
        let endpoint = token_endpoint();
        let cloud = Origin::of_address("https://app.timber.dev").unwrap();
        let asks = Asks::Job(standing_in_at(&endpoint, CLOUD));
        let hosted = Hosted::new("registry.timber.dev", cloud, asks);
        let source = Source::new(Seam::Store, "test");
        let admits = |realm: &str| hosted.admits(realm, realm, &source).is_ok();
        for realm in [
            "https://app.timber.dev/registry/token",
            "https://app.timber.dev:443/registry/token",
        ] {
            assert!(admits(realm), "{realm}");
        }
        for realm in [
            "http://app.timber.dev/registry/token",
            "https://app.timber.dev:8443/registry/token",
            "https://app.timber.dev.tokens.example/registry/token",
            "https://app.timber.dev@tokens.example/registry/token",
            "https://timber.dev/registry/token",
            "/registry/token",
        ] {
            assert!(!admits(realm), "{realm}");
        }
    }

    #[test]
    fn a_host_with_no_key_is_unreadable_and_sends_nothing() {
        const WORDS: &str = "the host's key cannot be read: the keychain is locked";
        let (port, realmed) = stand_ins::realm();
        let cloud = format!("http://127.0.0.1:{port}");
        let (host, sent) = registry(&format!("{cloud}/registry/token"), |_| true);
        let state = TempDir::new().unwrap();
        let (_process, client) = attached(state.path(), &host, &cloud, |_| {
            let source = Source::new(Seam::DriveStore, "serve");
            let answer = Err(SeamError::unreadable(&source, "it", Some(WORDS.into())));
            Does::Says(serde_json::to_string(&Answer { answer }).unwrap())
        });
        // A read of a Docker configuration fails this test by itself, since
        // it names none.
        let Err(SeamError::Unreadable(not)) = put(&client, &host) else {
            panic!("a host with no key pushed")
        };
        assert_eq!(not.what, statement_for(&cloud));
        assert!(not.said.unwrap().contains(WORDS));
        assert!(realmed.lock().unwrap().is_empty());
        assert_eq!(sent.lock().unwrap().len(), 1);
    }

    #[test]
    fn no_answer_repeats_a_hosts_statement() {
        const STATEMENT: &str = "host.a+key.1796000000.a/signature";
        for status in ["401 Unauthorized", "200 OK"] {
            let port = served::serve(move |request| {
                let form = String::from_utf8_lossy(&request.body).into_owned();
                let body = format!("{STATEMENT} was refused: {form}");
                let head = format!("HTTP/1.1 {status}\r\ncontent-length: {}", body.len());
                Some(format!("{head}\r\nconnection: close\r\n\r\n{body}").into_bytes())
            });
            let cloud = format!("http://127.0.0.1:{port}");
            let (host, _) = registry(&format!("{cloud}/registry/token"), |_| true);
            let state = TempDir::new().unwrap();
            let (_process, client) =
                attached(state.path(), &host, &cloud, |_| ok(STATEMENT.into()));
            let not = put(&client, &host).expect_err("a realm with no token let a push in");
            let told = not.to_string();
            assert!(told.contains(&status[..3]), "{told}");
            assert!(told.contains(&format!("{cloud}/registry/token")), "{told}");
            for told in [told, format!("{not:?}")] {
                assert!(
                    !told.contains("a+key") && !told.contains("a%2Bkey"),
                    "{told}"
                );
                assert!(!told.contains("signature"), "{told}");
            }
        }
    }
}
