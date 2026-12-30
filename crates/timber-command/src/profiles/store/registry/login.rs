//! Where a registry's login goes. The registry's own host alone is sent it,
//! over `https`, and a realm that this host's own 401 names, over `https`
//! too, at whatever host it is, as Docker's registry and GitLab's name one.
//! Another address that the registry names is asked with no login. One over
//! `http`, or one of this computer's own, is asked nothing, and so is one
//! that an answer of another host names. A registry that
//! itself stands on this computer's loopback address is spoken to over
//! `http`, and names an `http` address there and nowhere else.

use ureq::http::Uri;
use url::Host;

/// A registry's own host, which its login is for.
pub(super) struct Home {
    origin: String,
    /// Whether it stands on this computer's loopback address.
    loopback: bool,
}

impl Home {
    /// The registry at `host`, with its port.
    pub(super) fn new(host: &str) -> Home {
        let loopback = super::loopback(host);
        let scheme = if loopback { "http" } else { "https" };
        Home {
            origin: format!("{scheme}://{host}"),
            loopback,
        }
    }

    /// The registry's scheme, host and port, as an address begins with them.
    pub(super) fn origin(&self) -> &str {
        &self.origin
    }

    /// Whether `address` is at the registry's own scheme, host and port.
    pub(super) fn holds(&self, address: &Uri) -> bool {
        let own = self.origin.parse().ok();
        own.is_some_and(|own| at(&own).is_some_and(|own| at(address) == Some(own)))
    }

    /// Why the registry may not name `address`, one that is not its own, and
    /// what address it may; none where it may.
    pub(super) fn bars(&self, address: &Uri) -> Option<&'static str> {
        let https = scheme(address).as_deref() == Some("https");
        let here = address.host().is_some_and(on_this_computer);
        match self.loopback {
            true if https || (here && scheme(address).as_deref() == Some("http")) => None,
            true => Some(
                "which is not https and not on this computer; set the registry to name an https \
                 address, or one on this computer's loopback",
            ),
            false if !https => Some(
                "which is not https; set the registry, or the proxy in front of it, to name its \
                 public https address",
            ),
            false if here => Some(
                "which is this computer's own address and not the registry's; set the registry, \
                 or the proxy in front of it, to name its public https address",
            ),
            false => None,
        }
    }
}

/// The scheme, the host and the port of `address`, as two addresses of one
/// place give them alike.
fn at(address: &Uri) -> Option<(String, String, u16)> {
    let scheme = scheme(address)?;
    let port = address.port_u16().or(match scheme.as_str() {
        "http" => Some(80),
        "https" => Some(443),
        _ => None,
    })?;
    Some((scheme, address.host()?.to_ascii_lowercase(), port))
}

fn scheme(address: &Uri) -> Option<String> {
    address.scheme_str().map(str::to_ascii_lowercase)
}

/// Whether `host` is an address or a name by which this computer reaches
/// itself, in each form that a resolver reads an address in.
fn on_this_computer(host: &str) -> bool {
    match Host::parse(host) {
        Ok(Host::Domain(name)) => {
            let name = name.trim_end_matches('.');
            name == "localhost" || name.ends_with(".localhost")
        }
        Ok(Host::Ipv4(ip)) => ip.is_loopback() || ip.is_unspecified(),
        Ok(Host::Ipv6(ip)) => {
            let v4 = ip.to_ipv4_mapped();
            ip.is_loopback()
                || ip.is_unspecified()
                || v4.is_some_and(|ip| ip.is_loopback() || ip.is_unspecified())
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use timber_seams::{
        Digest, Ecosystem, EcosystemName, RepositoryName, SeamError, SeamResult, Store as _,
    };

    use super::super::client::tests::under_docker_config;
    use super::super::served::{self, Request};
    use super::super::Registry;
    use super::Home;

    /// A registry on another computer, and one on this computer's loopback.
    const FAR: &str = "https://reg.example";
    const NEAR: &str = "http://127.0.0.1";
    const IN: &str = "acme/store/acme/site";

    /// Each request that a host was asked: its method and path, its
    /// `Authorization`, and its body.
    type Asked = Arc<Mutex<Vec<(String, Option<String>, Vec<u8>)>>>;

    /// A host served at `origin`, answering what `answer` makes of a request;
    /// its address, with its port, and what it was asked.
    fn host(
        origin: &'static str,
        answer: impl Fn(&Request) -> String + Send + Sync + 'static,
    ) -> (String, Asked) {
        let asked = Asked::default();
        let kept = asked.clone();
        let port = served::serve_at(origin, move |request| {
            kept.lock().unwrap().push((
                format!("{} {}", request.method(), request.path()),
                authorization(request),
                request.body.clone(),
            ));
            Some(answer(request).into_bytes())
        });
        (format!("{origin}:{port}"), asked)
    }

    fn authorization(request: &Request) -> Option<String> {
        let headers = request.headers();
        let given = headers
            .into_iter()
            .find(|(name, _)| name == "authorization");
        given.map(|(_, value)| value)
    }

    /// An answer of `status` with the header lines `headers`.
    fn reply(status: &str, headers: &str, body: &str) -> String {
        format!(
            "HTTP/1.1 {status}\r\n{headers}content-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    /// What `f` answers of the store at `origin`, for which the host holds a
    /// login.
    fn at<T>(origin: &str, f: impl FnOnce(&Registry) -> T) -> T {
        bound(origin, |store| f(&store))
    }

    /// What `f` answers of the store at `origin`, as [`at`], made its own.
    fn bound<T>(origin: &str, f: impl FnOnce(Registry) -> T) -> T {
        let (_, host) = origin.split_once("://").unwrap();
        let dir = tempfile::TempDir::new().unwrap();
        // `someone:held`, as `docker login` writes it.
        let config = format!(r#"{{"auths":{{"{host}":{{"auth":"c29tZW9uZTpoZWxk"}}}}}}"#);
        std::fs::write(dir.path().join("config.json"), config).unwrap();
        let store = Registry::new(&format!("{host}/acme/store"))
            .unwrap()
            .for_repository(Ok(RepositoryName {
                owner: "acme".into(),
                name: "site".into(),
            }));
        under_docker_config(dir.path(), || f(store))
    }

    /// What an upload answers through the registry at `origin`, which opens
    /// it at the address `given`; `OWN` in it is the registry's own.
    fn uploaded(origin: &'static str, given: &str) -> (SeamResult<()>, String, Asked) {
        let given = given.to_string();
        let (registry, asked) = host(origin, move |request| {
            let own = request.headers();
            let own = &own.iter().find(|(name, _)| name == "host").unwrap().1;
            match (authorization(request), request.method()) {
                (None, _) => reply(
                    "401 Unauthorized",
                    "www-authenticate: Basic realm=\"r\"\r\n",
                    "",
                ),
                (_, "POST") => {
                    let given = given.replace("OWN", own);
                    reply("202 Accepted", &format!("location: {given}\r\n"), "")
                }
                _ => reply("201 Created", "", ""),
            }
        });
        let put = at(&registry, |store| {
            store.upload(IN, &Digest::of(b"site"), b"site")
        });
        (put, registry, asked)
    }

    /// What a read answers through the registry at `origin`, whose 401 names
    /// the realm `realm`.
    fn read(origin: &'static str, realm: &str) -> (SeamResult<Option<Digest>>, String) {
        let challenge = bearer(realm);
        let (registry, _) = host(origin, move |request| match authorization(request) {
            Some(_) => reply("200 OK", "", "{}"),
            None => reply("401 Unauthorized", &challenge, ""),
        });
        (at(&registry, |store| store.tag_at(IN, "v1")), registry)
    }

    fn bearer(realm: &str) -> String {
        format!("www-authenticate: Bearer realm=\"{realm}\",service=\"s\"\r\n")
    }

    /// A realm that answers a token, at `origin`.
    fn realm(origin: &'static str) -> (String, Asked) {
        host(origin, |_| reply("200 OK", "", r#"{"token":"held-token"}"#))
    }

    /// The words of `not`, a refusal that names the registry at `registry`
    /// and the address `named`, and no query.
    fn refusal<T: std::fmt::Debug>(not: SeamResult<T>, registry: &str, named: &str) -> String {
        let not = not.unwrap_err();
        assert!(matches!(not, SeamError::Refused(_)), "{named}: {not:?}");
        let words = not.to_string();
        let (_, host) = registry.split_once("://").unwrap();
        for told in [&format!("the registry {host} "), named, "https"] {
            assert!(words.contains(told), "{named}: {words}");
        }
        assert!(!words.contains("signed-key"), "{words}");
        words
    }

    /// Addresses that a registry on another computer names in vain. None
    /// carries a port, so each is at its scheme's own, where no test serves a
    /// host.
    const NOT_FROM_FAR: [&str; 11] = [
        "http://other.example",
        "http://reg.example",
        "http://127.0.0.1",
        "https://127.0.0.1",
        "https://127.8.0.1",
        "https://127.1",
        "https://localhost",
        "https://a.LOCALHOST",
        "https://[::1]",
        "https://[::ffff:127.0.0.1]",
        "https://0.0.0.0",
    ];

    /// Addresses that a registry on this computer's loopback names in vain.
    const NOT_FROM_NEAR: [&str; 2] = ["http://other.example", "http://localhost.example"];

    #[test]
    fn an_address_is_the_registrys_own_by_its_scheme_host_and_port() {
        for (host, address, own) in [
            ("reg.example", "https://reg.example/x", true),
            ("reg.example", "HTTPS://REG.example:443?x", true),
            ("reg.example:443", "https://reg.example/x", true),
            ("reg.example:5000", "https://reg.example:5000/x", true),
            ("reg.example:5000", "https://reg.example/x", false),
            ("reg.example", "http://reg.example/x", false),
            ("reg.example", "http://reg.example:443/x", false),
            ("reg.example", "https://reg.example@other.example/x", false),
            ("reg.example", "https://reg.example.other.example/x", false),
            ("reg.example", "/x", false),
            ("127.0.0.1:5000", "http://127.0.0.1:5000/x", true),
            ("127.0.0.1:5000", "http://127.0.0.1:5001/x", false),
            ("[::1]:5000", "http://[::1]:5000/x", true),
        ] {
            let holds = Home::new(host).holds(&address.parse().unwrap());
            assert_eq!(holds, own, "{host}, {address}");
        }
    }

    #[test]
    fn an_upload_address_at_another_host_gets_the_bytes_and_no_login() {
        for (registry, other) in [
            (FAR, "https://bytes.example"),
            (NEAR, "https://bytes.example"),
            (NEAR, "http://127.0.0.1"),
        ] {
            let (bytes, asked) = host(other, |_| reply("201 Created", "", ""));
            let (put, _, own) = uploaded(registry, &format!("{bytes}/up?key=signed-key"));
            assert_eq!(put, Ok(()), "{registry}, {other}");
            let digest = super::super::encoded(Digest::of(b"site").as_str());
            assert_eq!(
                *asked.lock().unwrap(),
                [(
                    format!("PUT /up?key=signed-key&digest={digest}"),
                    None,
                    b"site".to_vec()
                )],
                "{registry}, {other}"
            );
            assert!(own
                .lock()
                .unwrap()
                .iter()
                .any(|(_, login, _)| login.is_some()));
        }
    }

    #[test]
    fn an_upload_address_at_another_host_that_asks_for_a_login_gets_none() {
        for challenge in [
            "www-authenticate: Basic realm=\"r\"\r\n".to_string(),
            bearer("https://other.example/token"),
        ] {
            let (bytes, asked) = host("https://bytes.example", move |_| {
                reply("401 Unauthorized", &challenge, "")
            });
            let (put, ..) = uploaded(FAR, &format!("{bytes}/up"));
            let words = put.unwrap_err().to_string();
            assert!(words.contains("401 Unauthorized"), "{words}");
            let asked = asked.lock().unwrap();
            assert_eq!(asked.len(), 1);
            assert_eq!(asked[0].1, None);
        }
    }

    #[test]
    fn an_upload_address_at_the_registrys_own_host_gets_the_login() {
        for (registry, given) in [
            (FAR, "/up"),
            (FAR, "https://OWN/up"),
            (NEAR, "/up"),
            (NEAR, "http://OWN/up"),
        ] {
            let (put, _, asked) = uploaded(registry, given);
            assert_eq!(put, Ok(()), "{registry}, {given}");
            let asked = asked.lock().unwrap();
            let (put, login, _) = asked.last().unwrap();
            assert!(put.starts_with("PUT /up?"), "{put}");
            assert!(login.is_some(), "{registry}, {given}");
        }
    }

    #[test]
    fn an_upload_address_that_is_not_https_or_is_this_computers_is_refused() {
        for (registry, given) in [(FAR, &NOT_FROM_FAR[..]), (NEAR, &NOT_FROM_NEAR)] {
            for given in given {
                let (put, origin, asked) =
                    uploaded(registry, &format!("{given}/up?key=signed-key"));
                refusal(put, &origin, &format!("{given}/up"));
                let asked = asked.lock().unwrap();
                assert!(asked.iter().all(|(line, ..)| !line.starts_with("PUT")));
            }
        }
        let (bytes, asked) = host("http://bytes.example", |_| reply("201 Created", "", ""));
        let (put, origin, _) = uploaded(FAR, &format!("{bytes}/up"));
        refusal(put, &origin, &format!("{bytes}/up"));
        assert!(asked.lock().unwrap().is_empty(), "it was sent the bytes");
    }

    /// Docker's registry and GitLab's name a realm at another host.
    #[test]
    fn a_realm_at_another_https_host_gets_the_login() {
        for (registry, other) in [
            (FAR, "https://auth.example"),
            (NEAR, "https://auth.example"),
            (NEAR, "http://127.0.0.1"),
        ] {
            let (auth, asked) = realm(other);
            let (read, _) = read(registry, &format!("{auth}/token"));
            assert_eq!(read, Ok(Some(Digest::of(b"{}"))), "{registry}, {other}");
            let asked = asked.lock().unwrap();
            let logins: Vec<_> = asked.iter().map(|(_, login, _)| login.as_deref()).collect();
            assert_eq!(logins, [Some("Basic c29tZW9uZTpoZWxk")]);
        }
    }

    #[test]
    fn a_realm_that_is_not_https_or_is_this_computers_is_refused() {
        for (registry, given) in [(FAR, &NOT_FROM_FAR[..]), (NEAR, &NOT_FROM_NEAR)] {
            for given in given {
                let (read, origin) = read(registry, &format!("{given}/token?key=signed-key"));
                refusal(read, &origin, &format!("{given}/token"));
            }
        }
        let (auth, asked) = realm("http://auth.example");
        let (read, origin) = read(FAR, &format!("{auth}/token"));
        refusal(read, &origin, &format!("{auth}/token"));
        assert!(asked.lock().unwrap().is_empty(), "it was sent the login");
    }

    /// A request that the registry sends on to another host is answered by
    /// that host, whose 401 names no realm, nor does one that comes back
    /// through it.
    #[test]
    fn a_realm_that_a_401_names_after_a_redirect_to_another_host_is_refused() {
        for back in [false, true] {
            let (auth, asked) = realm("https://auth.example");
            let named = bearer(&format!("{auth}/token?key=signed-key"));
            let home = Arc::new(Mutex::new(String::new()));
            let (to, challenge) = (home.clone(), named.clone());
            let (other, _) = host("https://bytes.example", move |_| match back {
                true => {
                    let to = to.lock().unwrap();
                    reply(
                        "307 Temporary Redirect",
                        &format!("location: {to}/back\r\n"),
                        "",
                    )
                }
                false => reply("401 Unauthorized", &challenge, ""),
            });
            let on = format!("location: {other}/held?key=signed-key\r\n");
            let (registry, _) = host(FAR, move |request| match request.path() {
                "/back" => reply("401 Unauthorized", &named, ""),
                _ => reply("307 Temporary Redirect", &on, ""),
            });
            home.lock().unwrap().push_str(&registry);
            let read = at(&registry, |store| store.tag_at(IN, "v1"));
            let words = refusal(read, &registry, &format!("{auth}/token"));
            assert!(words.contains(&format!("{other}/held")), "{words}");
            assert!(asked.lock().unwrap().is_empty(), "it was sent the login");
        }
    }

    #[test]
    fn a_realm_that_a_401_names_after_a_redirect_on_the_registrys_host_gets_the_login() {
        let (auth, asked) = realm("https://auth.example");
        let named = bearer(&format!("{auth}/token"));
        let (registry, _) = host(FAR, move |request| {
            match (request.path(), authorization(request)) {
                ("/on", _) => reply("401 Unauthorized", &named, ""),
                (_, None) => reply("307 Temporary Redirect", "location: /on\r\n", ""),
                _ => reply("200 OK", "", "{}"),
            }
        });
        let read = at(&registry, |store| store.tag_at(IN, "v1"));
        assert_eq!(read, Ok(Some(Digest::of(b"{}"))));
        assert_eq!(asked.lock().unwrap().len(), 1);
    }

    /// The tags that `store` lists of the npm name `site`, as versions.
    fn listed(store: &Registry) -> SeamResult<Vec<String>> {
        let versions = store.versions(&Ecosystem::new("npm"), &EcosystemName::new("site"))?;
        Ok(versions.iter().map(ToString::to_string).collect())
    }

    /// A page of a listing that holds the tag `tag`, and names the next page
    /// `next` where it is given.
    fn page(tag: &str, next: Option<&str>) -> String {
        let link = next.map(|next| format!("link: <{next}>; rel=\"next\"\r\n"));
        let tags = format!(r#"{{"tags":["{tag}"]}}"#);
        reply("200 OK", &link.unwrap_or_default(), &tags)
    }

    /// What `ask` answers of a registry that sends the start of an upload, and
    /// a listing, on to another host, whose answer names `given` as the next
    /// address. Beside it, the registry, the address it sent the request on
    /// to, and what the registry was asked.
    fn sent_on(
        given: &str,
        ask: impl FnOnce(&Registry) -> SeamResult<()>,
    ) -> (SeamResult<()>, String, String, Asked) {
        let given = given.to_string();
        let (other, _) = host("https://bytes.example", move |request| {
            match request.path().starts_with("/list?") {
                true => page("1.0.0", Some(&given)),
                false => reply("202 Accepted", &format!("location: {given}\r\n"), ""),
            }
        });
        let on = other.clone();
        let (registry, asked) = host(FAR, move |request| {
            let to = |path| format!("location: {on}{path}?key=signed-key\r\n");
            match (authorization(request), request.method()) {
                (None, _) => reply(
                    "401 Unauthorized",
                    "www-authenticate: Basic realm=\"r\"\r\n",
                    "",
                ),
                (_, "HEAD") => reply("404 Not Found", "", ""),
                (_, "POST") => reply("303 See Other", &to("/open"), ""),
                (_, "GET") if request.path().ends_with("/tags/list") => {
                    reply("307 Temporary Redirect", &to("/list"), "")
                }
                (_, "GET") if request.path().starts_with("/next?") => page("2.0.0", None),
                (_, "GET") => reply("200 OK", "", "site"),
                _ => reply("201 Created", "", ""),
            }
        });
        (at(&registry, ask), registry, other, asked)
    }

    /// That `ask` is refused, and asks nothing of the address that another
    /// host's answer, at the path `from`, names: one at a third host, or a
    /// path.
    fn refused_after_a_redirect(from: &str, ask: fn(&Registry) -> SeamResult<()>) {
        let (third, asked) = host("https://third.example", |request| match request.method() {
            "GET" => page("2.0.0", None),
            _ => reply("201 Created", "", ""),
        });
        let given = format!("{third}/next?key=signed-key");
        let (not, registry, other, _) = sent_on(&given, ask);
        let words = refusal(not, &registry, &format!("{other}{from}"));
        assert!(words.contains(&format!("{third}/next")), "{words}");
        assert!(asked.lock().unwrap().is_empty(), "it was asked");

        let (not, registry, other, asked) = sent_on("/next?key=signed-key", ask);
        refusal(not, &registry, &format!("{other}{from}"));
        let asked = asked.lock().unwrap();
        assert!(
            asked.iter().all(|(line, ..)| !line.contains(" /next")),
            "{asked:?}"
        );
    }

    #[test]
    fn an_upload_address_named_after_a_redirect_to_another_host_is_refused() {
        refused_after_a_redirect("/open", |store| {
            store.upload(IN, &Digest::of(b"site"), b"site")
        });
    }

    /// The registry opens the upload itself, and sends the first part to
    /// another host, whose answer gives the address of the second one. The
    /// largest part is 1 MiB, the least that a file is sent in parts by.
    #[test]
    fn a_parts_next_address_that_another_host_names_is_refused() {
        const PART: usize = 1024 * 1024;
        let file = [vec![b'a'; PART], vec![b'b']].concat();
        for given in ["https://third.example/next?key=signed-key", "/next"] {
            let (bytes, parts) = host("https://bytes.example", move |_| {
                reply("202 Accepted", &format!("location: {given}\r\n"), "")
            });
            let to =
                format!("location: {bytes}/up?key=signed-key\r\noci-chunk-max-length: {PART}\r\n");
            let (registry, asked) = host(FAR, move |_| reply("202 Accepted", &to, ""));
            let put = bound(&registry, |store| {
                store.upload(IN, &Digest::of(&file), &file)
            });
            refusal(put, &registry, &format!("{bytes}/up"));
            let parts = parts.lock().unwrap();
            let sent: Vec<_> = parts.iter().map(|(_, login, b)| (login, b.len())).collect();
            assert_eq!(sent, [(&None, PART)], "{given}");
            let first = parts[0].2 == file[..PART];
            assert!(first, "{given}: the part is not the file's first 1 MiB");
            assert_eq!(asked.lock().unwrap().len(), 1, "{given}");
        }
    }

    #[test]
    fn a_declined_mounts_address_named_after_a_redirect_to_another_host_is_refused() {
        refused_after_a_redirect("/open", |store| {
            store.mount(IN, &Digest::of(b"site"), "acme/store/acme/web")
        });
    }

    #[test]
    fn a_next_page_named_after_a_redirect_to_another_host_is_refused() {
        refused_after_a_redirect("/list", |store| listed(store).map(drop));
    }

    #[test]
    fn a_next_page_at_another_https_host_is_read_with_no_login() {
        let (pages, asked) = host("https://pages.example", |_| page("2.0.0", None));
        let next = format!("{pages}/next?last=1.0.0");
        let (registry, _) = host(FAR, move |request| match authorization(request) {
            Some(_) => page("1.0.0", Some(&next)),
            None => reply(
                "401 Unauthorized",
                "www-authenticate: Basic realm=\"r\"\r\n",
                "",
            ),
        });
        let read = at(&registry, listed);
        assert_eq!(read, Ok(vec!["1.0.0".to_string(), "2.0.0".to_string()]));
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].1, None);
    }

    /// A page at another host is an answer of that host, with no redirect too.
    #[test]
    fn a_next_page_that_a_page_at_another_host_names_is_refused() {
        let (third, asked) = host("https://third.example", |_| page("3.0.0", None));
        let next = format!("{third}/next?key=signed-key");
        let (pages, _) = host("https://pages.example", move |_| page("2.0.0", Some(&next)));
        let next = format!("{pages}/next?key=signed-key");
        let (registry, _) = host(FAR, move |_| page("1.0.0", Some(&next)));
        let words = refusal(at(&registry, listed), &registry, &format!("{pages}/next"));
        assert!(words.contains(&format!("{third}/next")), "{words}");
        assert!(asked.lock().unwrap().is_empty(), "it was asked");
    }
}
