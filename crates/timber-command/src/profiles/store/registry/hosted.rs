//! A job's sign-in to the cloud's own registry: where a job's trade answer
//! marks its drive's registry hosted, the client of that registry's host
//! answers each `Bearer` challenge with the job's identity token for the
//! cloud's origin, asked at that moment, as the refresh token of the
//! challenge's realm, and reads no Docker configuration for the host, so a
//! password a job's step wrote for it is never sent
//! (docker-credential-timber-signs-in-to-the-clouds-registry,
//! a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token).
//! The token goes only to a realm at the cloud's origin, read as weir
//! reads a cloud's address: a realm anywhere else is refused, naming it
//! and the cloud's origin, before any token is asked. The token is held
//! only inside the `Bearer` the realm answers, in the client's memory,
//! and written nowhere (timber-keeps-no-credential).

use timber_seams::{SeamError, SeamResult, Source, Why};
use weir_attach::Origin;

use crate::profiles::drive_store::drive::job::JobSync;
use crate::profiles::store::End;

/// The cloud's own registry a job signs in to as itself: the registry's
/// host, as a registry's root names it, the cloud's origin, and the job
/// whose identity token it asks.
#[derive(Clone, Debug)]
pub struct Hosted {
    host: String,
    cloud: Origin,
    job: JobSync,
}

impl Hosted {
    /// The registry at `host`, such as `registry.timber.dev`, signed in to
    /// as `job` with its identity token for `cloud`. Nothing is reached.
    pub fn new(host: &str, cloud: Origin, job: JobSync) -> Hosted {
        Hosted {
            host: host.to_string(),
            cloud,
            job,
        }
    }

    /// The hosted registry's host.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The cloud's origin, the one realm's origin the token goes to.
    pub fn cloud(&self) -> &Origin {
        &self.cloud
    }

    /// The job's identity token for the cloud's origin, asked now and over
    /// by `end`; unreadable naming the job's token for that origin, in the
    /// job's words, where it cannot be had, and with nothing asked once
    /// `end` is over.
    pub(super) fn token(&self, end: End, source: &Source) -> SeamResult<String> {
        let unread = |said: String| {
            let what = format!("the job's identity token for {}", self.cloud.as_str());
            SeamError::unreadable(source, what, Some(said))
        };
        match end.left().map_err(|over| unread(over.to_string()))? {
            Some(left) => self.job.identity_token_within(left),
            None => self.job.identity_token(),
        }
        .map_err(|unasked| unread(unasked.to_string()))
    }

    /// That `realm`, a challenge's, is at the cloud's origin; refused
    /// naming the realm as `named`, as every answer names an address
    /// (no-tool-repeats-a-secret-or-a-private-name), and the cloud's origin
    /// otherwise, a realm that is no origin weir takes among them, so no
    /// token is asked for it.
    pub(super) fn admits(&self, realm: &str, named: &str, source: &Source) -> SeamResult<()> {
        match Origin::of_address(realm) {
            Ok(origin) if origin == self.cloud => Ok(()),
            _ => Err(SeamError::refused(
                source,
                Why::Said,
                Some(format!(
                    "the registry {} asks for its token at {named}, which is not at the cloud's \
                     origin {}, and the job's identity token goes only to the cloud's token \
                     service",
                    self.host,
                    self.cloud.as_str()
                )),
            )),
        }
    }
}

#[cfg(test)]
pub(crate) mod stand_ins {
    //! Stand-ins of the cloud's own registry's sign-in for the library's
    //! unit tests: a realm served in the test's process, a Docker
    //! configuration holding a password for a stub's host, and a job's
    //! sign-in at a stub's host whose cloud is a served realm.

    use std::sync::{Arc, Mutex};

    use base64::Engine as _;
    use weir_attach::Origin;

    use super::Hosted;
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

    /// A realm served in the test's process, answering each ask with a
    /// token that is the scope it was asked for; its port and every
    /// request it was asked.
    pub(crate) fn realm() -> (u16, Realm) {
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
            let token = realmed.field("scope").unwrap_or_default();
            kept.lock().unwrap().push(realmed);
            let body = serde_json::json!({ "token": token }).to_string();
            Some(
                format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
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
            standing_in_at(endpoint, &address),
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
    use std::time::Duration;

    use timber_seams::Seam;

    use super::*;
    use crate::profiles::drive_store::drive::job::stand_ins::{standing_in_at, token_endpoint};

    const CLOUD: &str = "https://cloud.example";

    #[test]
    fn a_read_whose_end_is_over_asks_no_identity_token() {
        let endpoint = token_endpoint();
        let hosted = Hosted::new(
            "registry.example",
            Origin::of_address(CLOUD).unwrap(),
            standing_in_at(&endpoint, CLOUD),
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
}
