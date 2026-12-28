//! Whether anyone can read the publishing repository, asked of its remote
//! as any clone asks it: for the list of its refs, over the web, with no
//! credential, so no forge's own interface is needed. A private
//! repository's mark is kept out of a public version by it
//! (each-version-carries-the-path-of-what-caused-it).

use std::io::Read as _;
use std::time::Duration;

use timber_core::{History, Visibility};
use timber_seams::{Branch, SeamError, SeamResult, Source};
use url::Url;

/// How long the remote has to answer.
const WITHIN: Duration = Duration::from_secs(10);

/// How much of the answer tells a list of refs, or says why there is none.
const ENOUGH: u64 = 512;

/// Whether anyone can read the repository of `history`, by the remote of
/// `branch`. A remote that gives its refs is public. One that asks for a
/// sign-in, holds no such repository or answers with anything but refs is
/// private, and so is a repository with no remote or one at a path, which
/// is asked nothing. Any other answer is unreadable with its words.
pub fn read(history: &History, branch: &Branch) -> SeamResult<Visibility> {
    let Some(remote) = history.remote(branch)? else {
        return Ok(Visibility::Private);
    };
    match history.remote_url(&remote)? {
        Some(address) => of(&remote, &address),
        None => Ok(Visibility::Private),
    }
}

/// Whether anyone can read the repository of the remote `remote` at
/// `address`, as git's configuration writes it.
fn of(remote: &str, address: &str) -> SeamResult<Visibility> {
    let source = Source::history(remote);
    let unknown = |said: String| {
        let what = "whether anyone can read its repository";
        Err(SeamError::unreadable(&source, what, Some(said)))
    };
    let web = match web(address) {
        At::Path => return Ok(Visibility::Private),
        At::Web(web) => web,
        At::Neither => return unknown("its address names no page of the web to ask".into()),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(WITHIN))
        .http_status_as_error(false)
        .build()
        .into();
    let asked = format!("{web}/info/refs?service=git-upload-pack");
    let mut response = match agent.get(&asked).call() {
        Ok(response) => response,
        Err(not) => return unknown(format!("{web}: {not}")),
    };
    let status = response.status().as_u16();
    let mut start = Vec::new();
    let body = response.body_mut().as_reader();
    if let Err(not) = body.take(ENOUGH).read_to_end(&mut start) {
        return unknown(format!("{web}: {not}"));
    }
    match status {
        200 if lists_refs(&start) => Ok(Visibility::Public),
        200 | 401 | 404 => Ok(Visibility::Private),
        _ => {
            let words = String::from_utf8_lossy(&start);
            unknown(
                format!("{web} answered {status}: {}", words.trim())
                    .trim_end()
                    .into(),
            )
        }
    }
}

/// Whether an answer that starts with `start` is git's list of refs: the
/// service's own first line, or, of a server that only serves files, a
/// line of an id and a ref.
fn lists_refs(start: &[u8]) -> bool {
    if start.starts_with(b"001e# service=git-upload-pack\n") {
        return true;
    }
    let id = start.iter().take_while(|b| b.is_ascii_hexdigit()).count();
    matches!(id, 40 | 64) && start[id..].starts_with(b"\trefs/")
}

/// Where a remote's address says its repository is.
#[derive(Debug, PartialEq, Eq)]
enum At {
    /// On this computer's own disks.
    Path,
    /// At an address of the web, with no user, query or end `/`.
    Web(String),
    /// Behind a helper of git's own, which names no address.
    Neither,
}

/// Where `address` says a repository is. An SSH address is at the same
/// host and path over HTTPS, on HTTPS's own port, and an address of the
/// web is at itself.
fn web(address: &str) -> At {
    if address.contains("::") && !address.contains("://[") {
        return At::Neither;
    }
    let Some((scheme, rest)) = address.split_once("://") else {
        // `[user@]host:path`, where nothing before the colon is a folder.
        return match address.split_once(':') {
            Some((host, path)) if !host.is_empty() && !host.contains('/') => {
                let host = host.rsplit('@').next().unwrap_or(host);
                parsed(&format!("https://{host}/{}", path.trim_start_matches('/')))
            }
            _ => At::Path,
        };
    };
    match scheme.to_ascii_lowercase().as_str() {
        "file" => At::Path,
        "http" | "https" => parsed(address),
        "ssh" | "git" | "git+ssh" | "ssh+git" => match parsed(&format!("https://{rest}")) {
            At::Web(web) => match Url::parse(&web) {
                Ok(mut url) => {
                    let _ = url.set_port(None);
                    At::Web(url.as_str().trim_end_matches('/').to_string())
                }
                Err(_) => At::Neither,
            },
            at => at,
        },
        _ => At::Neither,
    }
}

/// `address` with no user, token, query or end `/`.
fn parsed(address: &str) -> At {
    let Ok(mut url) = Url::parse(address) else {
        return At::Neither;
    };
    if url.set_username("").is_err() || url.set_password(None).is_err() {
        return At::Neither;
    }
    url.set_query(None);
    url.set_fragment(None);
    At::Web(url.as_str().trim_end_matches('/').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::loopback::Loopback;

    /// The first lines of git's own answer.
    const REFS: &str = "001e# service=git-upload-pack\n0000015b4f2a9c1 HEAD\0multi_ack\n";

    /// What a remote whose server answers `status` and `body` is.
    fn answered(status: u16, body: &str) -> SeamResult<Visibility> {
        let body = body.to_string();
        let served = Loopback::start(move |_| (status, body.clone()));
        of("origin", &format!("{}/acme/site.git", served.address()))
    }

    #[test]
    fn a_remote_that_gives_its_refs_is_public() {
        let served = Loopback::start(|_| (200, REFS.to_string()));
        let address = format!("{}/acme/site.git/", served.address());
        assert_eq!(of("origin", &address), Ok(Visibility::Public));
        let asked = served.asked();
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0].method, "GET");
        assert_eq!(asked[0].path, "/acme/site.git/info/refs");
        assert_eq!(asked[0].query("service"), Some("git-upload-pack"));

        let listed = format!("{}\trefs/heads/main\n", "4f".repeat(20));
        assert_eq!(answered(200, &listed), Ok(Visibility::Public));
    }

    #[test]
    fn a_remote_that_asks_for_a_sign_in_is_private() {
        for status in [401, 404] {
            assert_eq!(answered(status, "Not here."), Ok(Visibility::Private));
        }
    }

    #[test]
    fn an_answer_that_is_no_list_of_refs_is_private() {
        for body in ["<!doctype html><title>Sign in</title>", "", "4f2a9c1"] {
            assert_eq!(answered(200, body), Ok(Visibility::Private), "{body}");
        }
    }

    #[test]
    fn any_other_answer_is_unknown_with_its_words() {
        let said = |answer: SeamResult<Visibility>| match answer {
            Err(SeamError::Unreadable(u)) => u.said.unwrap(),
            other => panic!("the remote is {other:?}"),
        };
        let busy = said(answered(503, "back soon\n"));
        assert!(busy.ends_with("answered 503: back soon"), "{busy}");
        // A port that no one listens on any more.
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let closed = format!("http://{}", port.local_addr().unwrap());
        drop(port);
        assert!(said(of("origin", &format!("{closed}/a/b"))).starts_with(&closed));
        assert!(!said(of("origin", "codecommit::eu-west-1://site")).is_empty());
    }

    #[test]
    fn an_ssh_address_is_asked_at_its_https_one() {
        for address in [
            "git@forge.example:acme/site.git",
            "forge.example:/acme/site.git",
            "ssh://git@forge.example/acme/site.git",
            "ssh://git@forge.example:2222/acme/site.git/",
        ] {
            let web = web(address);
            let expected = At::Web("https://forge.example/acme/site.git".into());
            assert_eq!(web, expected, "{address}");
        }
        let kept = "https://forge.example:8443/acme/site";
        assert_eq!(web(kept), At::Web(kept.into()));
    }

    #[test]
    fn no_user_or_token_of_the_address_is_sent() {
        let served = Loopback::start(|_| (503, "busy".to_string()));
        let at = served.address().trim_start_matches("http://").to_string();
        let answer = of("origin", &format!("http://ann:s3cret@{at}/acme/site.git"));
        let asked = served.asked();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].header("authorization"), None);
        assert_eq!(asked[0].path, "/acme/site.git/info/refs");
        for held in [format!("{asked:?}"), format!("{answer:?}")] {
            assert!(!held.contains("ann") && !held.contains("s3cret"), "{held}");
        }
    }

    #[test]
    fn a_path_is_private_and_asked_nothing() {
        for address in [
            "/srv/git/site.git",
            "../site",
            "./a:b",
            "file:///srv/git/site",
        ] {
            assert_eq!(web(address), At::Path, "{address}");
            assert_eq!(of("origin", address), Ok(Visibility::Private));
        }
    }
}
