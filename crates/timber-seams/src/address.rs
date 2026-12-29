//! A repository's address, and the one reader of a git remote that makes it
//! (each-claim-that-timber-signs-names-its-repository-and-its-component).

use std::fmt;
use std::hash::{Hash, Hasher};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use url::Url;

use crate::{Branch, RepositoryName};

/// Where a git remote says its repository is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Remote {
    /// On a computer's own disks.
    Path,
    /// At an address of the web, with no user, password, query or end `/`.
    Web(String),
    /// Behind a helper of git's own, or at text that is no address.
    Neither,
}

impl Remote {
    /// Where `remote`, as git's configuration writes it, says a repository
    /// is. An SSH address is at the same host and path over HTTPS, on
    /// HTTPS's own port, its host as it is written: which host that is by a
    /// computer's SSH settings is asked before this. An address of the web is
    /// at itself.
    pub fn read(remote: &str) -> Remote {
        // A helper's remote is `<helper>::<address>`.
        if remote.split_once("::").is_some_and(|(helper, _)| {
            helper
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'+' | b'.'))
        }) {
            return Remote::Neither;
        }
        let Some((scheme, rest)) = remote.split_once("://") else {
            // `[user@]host:path`, where nothing before the colon is a folder.
            return match remote.split_once(':') {
                Some((host, path)) if !host.is_empty() && !host.contains('/') => {
                    let host = host.rsplit('@').next().unwrap_or(host);
                    parsed(
                        &format!("https://{host}/{}", path.trim_start_matches('/')),
                        true,
                    )
                }
                _ => Remote::Path,
            };
        };
        match scheme.to_ascii_lowercase().as_str() {
            "file" => Remote::Path,
            "http" | "https" => parsed(remote, false),
            "ssh" | "git" | "git+ssh" | "ssh+git" => parsed(&format!("https://{rest}"), true),
            _ => Remote::Neither,
        }
    }
}

/// `address` with no user, password, query or end `/`, and with no port
/// where it has `no_port`.
fn parsed(address: &str, no_port: bool) -> Remote {
    let Ok(mut url) = Url::parse(address) else {
        return Remote::Neither;
    };
    if url.set_username("").is_err() || url.set_password(None).is_err() {
        return Remote::Neither;
    }
    if no_port && url.set_port(None).is_err() {
        return Remote::Neither;
    }
    url.set_query(None);
    url.set_fragment(None);
    Remote::Web(url.as_str().trim_end_matches('/').to_string())
}

/// A repository's address: `https://<host>/<path>`, the host in lowercase,
/// with no user, password, query, end `/` or end `.git`. Two addresses are
/// one where they are the same without the case of the letters A to Z.
#[derive(Clone, Debug)]
pub struct Address(String);

impl Address {
    /// The address of the git remote `remote`, as git's configuration
    /// writes it; none for one at a path of the computer's own, one of a
    /// helper of git's, and one that names no repository of a host.
    pub fn of_remote(remote: &str) -> Option<Address> {
        let Remote::Web(web) = Remote::read(remote) else {
            return None;
        };
        let (_, rest) = web.split_once("://")?;
        let (host, path) = rest.split_once('/')?;
        let path = path.trim_end_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        let path = path.trim_matches('/');
        if host.is_empty() || path.is_empty() {
            return None;
        }
        // An `@` would read as the branch's in a source's `uri`.
        Some(Address(format!(
            "https://{host}/{}",
            path.replace('@', "%40")
        )))
    }

    /// The address that `text` writes, as a signed claim names one; none for
    /// text in any other form.
    pub fn parse(text: &str) -> Option<Address> {
        Address::of_remote(text).filter(|address| address.0 == text)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether its last two parts are `repository`'s owner and name,
    /// without case.
    pub fn ends_in(&self, repository: &RepositoryName) -> bool {
        RepositoryName::from_remote(&self.0)
            .is_some_and(|named| named.lowercased() == repository.lowercased())
    }

    /// The `uri` of a source at this address, on `branch` where one is given:
    /// `git+<address>@refs/heads/<branch>`.
    pub fn source(&self, branch: Option<&Branch>) -> String {
        match branch {
            Some(branch) => format!("git+{}@refs/heads/{branch}", self.0),
            None => format!("git+{}", self.0),
        }
    }

    /// The address that `uri`, a source's, names, whatever stands beside it.
    pub fn of_source(uri: &str) -> Option<Address> {
        let named = uri.strip_prefix("git+")?;
        Address::parse(named.split_once('@').map_or(named, |(address, _)| address))
    }
}

impl PartialEq for Address {
    fn eq(&self, other: &Address) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Address {}

impl Hash for Address {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.to_ascii_lowercase().hash(state);
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Address {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Address, D::Error> {
        let text = String::deserialize(deserializer)?;
        Address::parse(&text)
            .ok_or_else(|| serde::de::Error::custom("this is no address of a repository"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(remote: &str) -> Option<String> {
        Address::of_remote(remote).map(|address| address.to_string())
    }

    #[test]
    fn names_address_is_one_for_each_way_to_write_a_remote() {
        for remote in [
            "https://github.com/acme/shop",
            "https://GitHub.com/acme/shop.git/",
            "git@github.com:acme/shop.git",
            "git@github.com:/acme/shop.git",
            "github.com:acme/shop",
            "ssh://git@github.com:22/acme/shop.git",
            "ssh://git@github.com:2222/acme/shop",
            "git+ssh://git@github.com/acme/shop.git",
            "git://github.com/acme/shop.git",
            "http://github.com/acme/shop.git",
            "https://github.com:443/acme/shop",
            "https://github.com/acme/shop.git?depth=1#readme",
        ] {
            assert_eq!(
                written(remote).as_deref(),
                Some("https://github.com/acme/shop"),
                "{remote}"
            );
        }
        assert_eq!(
            written("https://forge.example:8443/group/sub/shop.git").as_deref(),
            Some("https://forge.example:8443/group/sub/shop")
        );
    }

    #[test]
    fn names_address_is_none_for_a_path_a_helper_and_no_repository() {
        for remote in [
            "",
            "/srv/git/shop.git",
            "../shop",
            "./a:b",
            "file:///Users/ann/shop",
            "ext::ssh -i key host %S /acme/shop",
            "codecommit::eu-west-1://shop",
            "https://github.com",
            "https://github.com/",
            "s3://bucket/shop",
        ] {
            assert_eq!(written(remote), None, "{remote}");
        }
    }

    #[test]
    fn names_address_holds_no_user_password_or_query() {
        for remote in [
            "https://ci:s3cret@github.com/acme/shop.git",
            "https://ci:s3::cret@github.com/acme/shop.git",
            "https://s3cret@github.com/acme/shop.git",
            "https://github.com/acme/shop.git?token=s3cret",
            "ssh://ci:s3cret@github.com/acme/shop.git",
        ] {
            let address = Address::of_remote(remote).expect(remote);
            assert_eq!(address.as_str(), "https://github.com/acme/shop");
            for held in [
                format!("{address:?}"),
                format!("{:?}", Remote::read(remote)),
            ] {
                assert!(!held.contains("s3cret") && !held.contains("ci:"), "{held}");
            }
        }
    }

    #[test]
    fn names_address_is_equal_without_case_and_not_on_another_host() {
        let of = |remote: &str| Address::of_remote(remote).unwrap();
        let shop = of("https://github.com/acme/shop");
        assert_eq!(shop, of("https://github.com/Acme/Shop"));
        assert_ne!(shop, of("https://gitlab.com/acme/shop"));
        assert_ne!(shop, of("https://github.com/acme/site"));

        let named = |owner: &str, name: &str| RepositoryName {
            owner: owner.into(),
            name: name.into(),
        };
        assert!(of("https://github.com/Acme/Shop").ends_in(&named("acme", "shop")));
        assert!(of("https://forge.example/group/acme/shop").ends_in(&named("acme", "SHOP")));
        assert!(!shop.ends_in(&named("acme", "site")));
        assert!(!shop.ends_in(&named("other", "shop")));
    }

    #[test]
    fn names_address_reads_back_only_in_the_form_it_is_written_in() {
        let shop = Address::parse("https://github.com/acme/shop").unwrap();
        crate::round_trip(shop.clone());
        for text in [
            "github.com/acme/shop",
            "https://github.com/acme/shop.git",
            "https://github.com/acme/shop/",
            "https://GitHub.com/acme/shop",
            "http://github.com/acme/shop",
            "https://ci@github.com/acme/shop",
            "/srv/shop",
        ] {
            assert_eq!(Address::parse(text), None, "{text}");
        }

        // The Kelvin sign is `k` in lowercase, and no letter from A to Z.
        let of = |remote: &str| Address::of_remote(remote).unwrap();
        assert_eq!(
            of("https://github.com/acme/KIT"),
            of("https://github.com/acme/kit")
        );
        let kelvin = of("https://github.com/acme/\u{212a}it");
        assert_ne!(kelvin, of("https://github.com/acme/kit"));

        let main = Branch::new("main");
        let uri = shop.source(Some(&main));
        assert_eq!(uri, "git+https://github.com/acme/shop@refs/heads/main");
        assert_eq!(Address::of_source(&uri), Some(shop.clone()));
        assert_eq!(Address::of_source(&shop.source(None)), Some(shop.clone()));
        let odd = Branch::new("a@refs/heads/b");
        assert_eq!(
            Address::of_source(&shop.source(Some(&odd))),
            Some(shop.clone())
        );
        assert_eq!(Address::of_source(shop.as_str()), None);

        let at = Address::of_remote("https://forge.example/acme/a@b").unwrap();
        assert_eq!(at.as_str(), "https://forge.example/acme/a%40b");
        assert_eq!(Address::of_source(&at.source(Some(&main))), Some(at));
    }
}
