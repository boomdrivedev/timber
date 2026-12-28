//! npm's fetch of one version from an npm upstream, the public registry
//! or a mirror of it, in npm's registry protocol
//! (timber-reads-public-packages-through-a-pull-through-cache): the
//! name's packument, a scope's `/` escaped `%2f` as npm escapes it; the
//! version's `dist.tarball` and the sha512 of its `dist.integrity`; and
//! the tarball at that address, as the upstream serves it. The bytes are
//! the core's to check against the checksum.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::Value;
use timber_seams::{
    ArtifactMeta, Checksum, Ecosystem, Fetched, Pinned, SeamError, SeamResult, Upstream,
};

use super::{NpmProjection, ECOSYSTEM};
use crate::profiles::projection::upstream::get;

/// `pin` fetched from `upstream`: a packument answered `404` or `410`, or
/// naming no such version, absent naming the name, the version and the
/// upstream, and no tarball read; a version whose integrity holds no
/// sha512 unreadable naming them; every other status, a body that does not
/// parse and a connection that fails unreadable with the status and the
/// words.
pub(super) fn fetch(upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
    let source = NpmProjection::source();
    let asked = format!("{}@{} at the upstream {upstream}", pin.name, pin.version);
    let url = packument(upstream, pin);
    let got = get(&source, &url, "application/json")?;
    match got.status {
        200..=299 => {}
        404 | 410 => return Err(SeamError::absent(&source, asked)),
        _ => return Err(got.unreadable(&source, &url)),
    }
    let packument: Value = serde_json::from_slice(&got.body)
        .map_err(|e| SeamError::unreadable(&source, &url, Some(e.to_string())))?;
    let Some(dist) = packument
        .get("versions")
        .and_then(|versions| versions.get(pin.version.as_str()))
        .and_then(|version| version.get("dist"))
    else {
        return Err(SeamError::absent(&source, asked));
    };
    let Some(address) = dist.get("tarball").and_then(Value::as_str) else {
        return Err(SeamError::unreadable(
            &source,
            &url,
            Some(format!("{asked} names no dist.tarball")),
        ));
    };
    let checksum = sha512(dist).ok_or_else(|| {
        SeamError::unreadable(
            &source,
            asked.clone(),
            Some(format!(
                "the packument gives no sha512 integrity for {} {}, and a sha1 alone is no \
                 check worth keeping",
                pin.name, pin.version
            )),
        )
    })?;
    let tarball = get(&source, address, "application/octet-stream")?;
    if !(200..=299).contains(&tarball.status) {
        return Err(tarball.unreadable(&source, address));
    }
    let meta = ArtifactMeta::new(
        Ecosystem::new(ECOSYSTEM),
        pin.name.clone(),
        pin.version.clone(),
    )
    .map_err(|bad| SeamError::unreadable(&source, asked, Some(bad.to_string())))?;
    Ok(Fetched {
        bytes: tarball.body,
        address: address.to_string(),
        checksum,
        meta,
    })
}

/// The address of `pin`'s packument at `upstream`: the name after the
/// upstream's own path, a scope's `/` escaped `%2f`.
fn packument(upstream: &Upstream, pin: &Pinned) -> String {
    format!(
        "{}/{}",
        upstream.as_str().trim_end_matches('/'),
        pin.name.as_str().replace('/', "%2f")
    )
}

/// The sha512 of `dist.integrity`, an SRI string of one or more hashes,
/// taken from its base64 into lowercase hex; none where it holds none.
fn sha512(dist: &Value) -> Option<Checksum> {
    let integrity = dist.get("integrity")?.as_str()?;
    let encoded = integrity
        .split_whitespace()
        .find_map(|hash| hash.strip_prefix("sha512-"))?;
    let decoded = STANDARD.decode(encoded).ok()?;
    Some(Checksum::Sha512(
        decoded.iter().map(|b| format!("{b:02x}")).collect(),
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use serde_json::json;
    use sha2::{Digest as _, Sha512};
    use timber_seams::{EcosystemName, Version};

    use super::*;
    use crate::profiles::loopback::Loopback;

    /// The bytes the upstream serves as `@types/node` 20.1.0's tarball.
    const TARBALL: &str = "the tarball of @types/node 20.1.0";

    /// Where the upstream serves the tarball, below its address.
    const TGZ: &str = "/@types/node/-/node-20.1.0.tgz";

    fn types_node() -> Pinned {
        Pinned {
            name: EcosystemName::new("@types/node"),
            version: Version::new("20.1.0"),
        }
    }

    /// The SRI integrity of `bytes`, as npm writes one.
    fn integrity(bytes: &[u8]) -> String {
        format!("sha512-{}", STANDARD.encode(Sha512::digest(bytes)))
    }

    /// An upstream on the loopback whose packument of `@types/node`, at
    /// `@types%2fnode`, lists 20.1.0 with `dist` and its tarball at
    /// [`TGZ`] under the upstream's own address; the tarball answered with
    /// `tarball`'s status and words, and every other path `404`.
    fn upstream(dist: Value, tarball: (u16, &'static str)) -> (Loopback, Upstream) {
        let at: Arc<OnceLock<String>> = Arc::default();
        let address = Arc::clone(&at);
        let served = Loopback::start(move |asked| match asked.path.as_str() {
            "/@types%2fnode" => {
                let mut dist = dist.clone();
                dist["tarball"] = json!(format!("{}{TGZ}", address.get().unwrap()));
                let packument = json!({
                    "name": "@types/node",
                    "versions": { "20.1.0": { "dist": dist } },
                });
                (200, packument.to_string())
            }
            TGZ => (tarball.0, tarball.1.to_string()),
            _ => (404, "{\"error\":\"Not found\"}".into()),
        });
        at.set(served.address().to_string()).unwrap();
        let upstream = Upstream::new(served.address());
        (served, upstream)
    }

    #[test]
    fn a_scoped_package_is_fetched_with_its_integrity() {
        let (served, upstream) = upstream(
            json!({ "integrity": integrity(TARBALL.as_bytes()), "shasum": "0000" }),
            (200, TARBALL),
        );
        let fetched = fetch(&upstream, &types_node()).unwrap();
        assert_eq!(fetched.bytes, TARBALL.as_bytes());
        assert_eq!(fetched.address, format!("{}{TGZ}", served.address()));
        assert_eq!(
            fetched.checksum,
            Checksum::Sha512(
                Sha512::digest(TARBALL.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect()
            )
        );
        assert_eq!(
            (
                fetched.meta.ecosystem().as_str(),
                fetched.meta.name().as_str(),
                fetched.meta.version().as_str()
            ),
            ("npm", "@types/node", "20.1.0")
        );
        let asked: Vec<String> = served.asked().into_iter().map(|a| a.path).collect();
        assert_eq!(asked, ["/@types%2fnode", TGZ]);
    }

    #[test]
    fn a_packument_the_upstream_does_not_hold_is_absent() {
        let (served, upstream) = upstream(json!({}), (200, TARBALL));
        for pin in [
            Pinned {
                name: EcosystemName::new("left-pad"),
                version: Version::new("1.3.0"),
            },
            Pinned {
                version: Version::new("9.9.9"),
                ..types_node()
            },
        ] {
            match fetch(&upstream, &pin) {
                Err(SeamError::Absent(a)) => {
                    for part in [pin.name.as_str(), pin.version.as_str(), served.address()] {
                        assert!(a.what.contains(part), "{a:?} names no {part}");
                    }
                }
                other => panic!("{pin:?} answered {other:?}, not absent"),
            }
        }
        assert!(
            served.asked().iter().all(|a| a.path != TGZ),
            "a tarball was read for a version the upstream lacks"
        );
    }

    #[test]
    fn a_tarball_the_upstream_does_not_serve_is_unreadable() {
        let (served, upstream) = upstream(
            json!({ "integrity": integrity(TARBALL.as_bytes()) }),
            (500, "upstream down"),
        );
        match fetch(&upstream, &types_node()) {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.what, format!("{}{TGZ}", served.address()));
                let said = u.said.unwrap();
                assert!(said.contains("500"), "{said}");
                assert!(said.contains("upstream down"), "{said}");
            }
            other => panic!("a tarball answered 500 answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn a_version_with_no_sha512_integrity_is_unreadable() {
        let (served, upstream) = upstream(json!({ "shasum": "0123abcd" }), (200, TARBALL));
        match fetch(&upstream, &types_node()) {
            Err(SeamError::Unreadable(u)) => {
                for part in ["@types/node", "20.1.0", served.address()] {
                    assert!(u.what.contains(part), "{u:?} names no {part}");
                }
                assert!(u.said.unwrap().contains("no sha512 integrity"));
            }
            other => panic!("a sha1 alone answered {other:?}, not unreadable"),
        }
        assert!(
            served.asked().iter().all(|a| a.path != TGZ),
            "a tarball was read with no sha512 to check it by"
        );
    }
}
