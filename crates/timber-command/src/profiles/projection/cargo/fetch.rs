//! Cargo's fetch of one version from a sparse upstream, crates.io's
//! index or a mirror of it, in Cargo's sparse registry protocol
//! (timber-reads-public-packages-through-a-pull-through-cache): the
//! index's `config.json` for its `dl` template; the name's index file at
//! Cargo's sparse path, lowercased; the line of the version, for its
//! `cksum`; and the crate at the address the `dl` template makes, as the
//! upstream serves it. The bytes are the core's to check against the
//! checksum.

use serde::Deserialize;
use timber_seams::{
    ArtifactMeta, Checksum, Ecosystem, Fetched, Pinned, SeamError, SeamResult, Upstream,
};

use super::{CargoProjection, ECOSYSTEM};
use crate::profiles::projection::upstream::get;

/// The few fields of a sparse index's `config.json` a fetch reads.
#[derive(Deserialize)]
struct Config {
    dl: String,
}

/// The few fields of an index file's line a fetch reads.
#[derive(Deserialize)]
struct Line {
    vers: String,
    cksum: String,
}

/// `pin` fetched from `upstream`: an index file answered `404` or `410`,
/// or holding no line of the version, absent naming the name, the version
/// and the upstream, and no crate read; every other status, a body that
/// does not parse and a connection that fails unreadable with the status
/// and the words.
pub(super) fn fetch(upstream: &Upstream, pin: &Pinned) -> SeamResult<Fetched> {
    let source = CargoProjection::source();
    let asked = format!("{}@{} at the upstream {upstream}", pin.name, pin.version);
    let Some(index) = upstream.as_str().strip_prefix("sparse+") else {
        return Err(SeamError::unreadable(
            &source,
            asked,
            Some(format!(
                "{upstream} is no sparse+ address of a sparse index"
            )),
        ));
    };
    let index = format!("{}/", index.trim_end_matches('/'));
    let config_url = format!("{index}config.json");
    let got = get(&source, &config_url, "application/json")?;
    if !(200..=299).contains(&got.status) {
        return Err(got.unreadable(&source, &config_url));
    }
    let config: Config = serde_json::from_slice(&got.body)
        .map_err(|e| SeamError::unreadable(&source, &config_url, Some(e.to_string())))?;
    let file_url = format!("{index}{}", sparse_path(pin.name.as_str()));
    let got = get(&source, &file_url, "text/plain")?;
    match got.status {
        200..=299 => {}
        404 | 410 => return Err(SeamError::absent(&source, asked)),
        _ => return Err(got.unreadable(&source, &file_url)),
    }
    let text = String::from_utf8(got.body)
        .map_err(|e| SeamError::unreadable(&source, &file_url, Some(e.to_string())))?;
    let mut found = None;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let line: Line = serde_json::from_str(line)
            .map_err(|e| SeamError::unreadable(&source, &file_url, Some(e.to_string())))?;
        if line.vers == pin.version.as_str() {
            found = Some(line);
        }
    }
    let Some(line) = found else {
        return Err(SeamError::absent(&source, asked));
    };
    let address = download(
        &config.dl,
        pin.name.as_str(),
        pin.version.as_str(),
        &line.cksum,
    );
    let got = get(&source, &address, "application/octet-stream")?;
    if !(200..=299).contains(&got.status) {
        return Err(got.unreadable(&source, &address));
    }
    let meta = ArtifactMeta::new(
        Ecosystem::new(ECOSYSTEM),
        pin.name.clone(),
        pin.version.clone(),
    )
    .map_err(|bad| SeamError::unreadable(&source, asked, Some(bad.to_string())))?;
    Ok(Fetched {
        bytes: got.body,
        address,
        checksum: Checksum::Sha256(line.cksum.to_ascii_lowercase()),
        meta,
    })
}

/// Where Cargo looks for `name`'s index file under a sparse index: by
/// its length and its first letters, lowercased (Cargo's registry index
/// reference).
fn sparse_path(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    format!("{}/{name}", prefix(&name))
}

/// The directories of `name`'s index file, as Cargo's `{prefix}` marker
/// spells them: `1`, `2`, `3/<c>`, or `<ab>/<cd>`, in `name`'s own case.
fn prefix(name: &str) -> String {
    match name.len() {
        1 => "1".into(),
        2 => "2".into(),
        3 => format!("3/{}", &name[..1]),
        _ => format!("{}/{}", &name[..2], &name[2..4]),
    }
}

/// The address `dl` makes for `name` at `version` whose checksum is
/// `cksum`: each of its markers, `{crate}`, `{version}`, `{prefix}`,
/// `{lowerprefix}` and `{sha256-checksum}`, replaced; or, where it holds
/// none, `/{crate}/{version}/download` appended.
fn download(dl: &str, name: &str, version: &str, cksum: &str) -> String {
    const MARKERS: [&str; 5] = [
        "{crate}",
        "{version}",
        "{prefix}",
        "{lowerprefix}",
        "{sha256-checksum}",
    ];
    if !MARKERS.iter().any(|m| dl.contains(m)) {
        return format!("{}/{name}/{version}/download", dl.trim_end_matches('/'));
    }
    dl.replace("{crate}", name)
        .replace("{version}", version)
        .replace("{lowerprefix}", &prefix(&name.to_ascii_lowercase()))
        .replace("{prefix}", &prefix(name))
        .replace("{sha256-checksum}", cksum)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use serde_json::json;
    use timber_seams::{Digest, EcosystemName, Version};

    use super::*;
    use crate::profiles::loopback::Loopback;

    /// The bytes the upstream serves as `serde` 1.0.200's crate.
    const CRATE: &str = "the crate of serde 1.0.200";

    fn serde(version: &str) -> Pinned {
        Pinned {
            name: EcosystemName::new("serde"),
            version: Version::new(version),
        }
    }

    fn cksum() -> String {
        Digest::of(CRATE.as_bytes()).hex().to_string()
    }

    /// A sparse index on the loopback whose `config.json` names `dl`,
    /// `{origin}` in it the index's own address, whose index file
    /// `se/rd/serde` holds `lines`, each a version and its checksum, and
    /// which serves [`CRATE`] at `crate_path`; every other path `404`.
    fn upstream(
        dl: &'static str,
        lines: &'static [&'static str],
        crate_path: &'static str,
    ) -> (Loopback, Upstream) {
        let at: Arc<OnceLock<String>> = Arc::default();
        let origin = Arc::clone(&at);
        let served = Loopback::start(move |asked| {
            let origin = origin.get().unwrap();
            match asked.path.as_str() {
                "/index/config.json" => (
                    200,
                    json!({ "dl": dl.replace("{origin}", origin) }).to_string(),
                ),
                "/index/se/rd/serde" => (
                    200,
                    lines
                        .iter()
                        .map(|v| {
                            json!({ "name": "serde", "vers": v, "deps": [], "cksum": cksum(),
                                    "features": {}, "yanked": false })
                            .to_string()
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
                path if path == crate_path => (200, CRATE.into()),
                _ => (404, "not found".into()),
            }
        });
        at.set(served.address().to_string()).unwrap();
        let upstream = Upstream::new(format!("sparse+{}/index/", served.address()));
        (served, upstream)
    }

    #[test]
    fn a_crate_is_fetched_at_the_address_dl_makes() {
        let (served, upstream) = upstream(
            "{origin}/files/{lowerprefix}/{crate}/{crate}-{version}.crate",
            &["1.0.199", "1.0.200"],
            "/files/se/rd/serde/serde-1.0.200.crate",
        );
        let fetched = fetch(&upstream, &serde("1.0.200")).unwrap();
        assert_eq!(fetched.bytes, CRATE.as_bytes());
        assert_eq!(
            fetched.address,
            format!("{}/files/se/rd/serde/serde-1.0.200.crate", served.address())
        );
        assert_eq!(fetched.checksum, Checksum::Sha256(cksum()));
        assert!(fetched.checksum.matches(CRATE.as_bytes()));
        assert_eq!(
            (
                fetched.meta.ecosystem().as_str(),
                fetched.meta.name().as_str(),
                fetched.meta.version().as_str()
            ),
            ("cargo", "serde", "1.0.200")
        );
    }

    #[test]
    fn a_dl_with_no_marker_takes_the_download_path() {
        let (served, upstream) = upstream(
            "{origin}/api/v1/crates",
            &["1.0.200"],
            "/api/v1/crates/serde/1.0.200/download",
        );
        let fetched = fetch(&upstream, &serde("1.0.200")).unwrap();
        assert_eq!(
            fetched.address,
            format!("{}/api/v1/crates/serde/1.0.200/download", served.address())
        );
        assert_eq!(fetched.bytes, CRATE.as_bytes());
    }

    #[test]
    fn a_name_the_upstream_does_not_index_is_absent() {
        let (served, upstream) = upstream("{origin}/api/v1/crates", &["1.0.200"], "/none");
        let pin = Pinned {
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
        };
        match fetch(&upstream, &pin) {
            Err(SeamError::Absent(a)) => {
                for part in ["left-pad", "1.3.0", served.address()] {
                    assert!(a.what.contains(part), "{a:?} names no {part}");
                }
            }
            other => panic!("a name no index file holds answered {other:?}, not absent"),
        }
        let asked: Vec<String> = served.asked().into_iter().map(|a| a.path).collect();
        assert_eq!(asked, ["/index/config.json", "/index/le/ft/left-pad"]);
    }

    #[test]
    fn an_index_file_naming_no_such_version_is_absent() {
        let (served, upstream) = upstream(
            "{origin}/api/v1/crates",
            &["1.0.199"],
            "/api/v1/crates/serde/1.0.200/download",
        );
        match fetch(&upstream, &serde("1.0.200")) {
            Err(SeamError::Absent(a)) => {
                for part in ["serde", "1.0.200", served.address()] {
                    assert!(a.what.contains(part), "{a:?} names no {part}");
                }
            }
            other => panic!("a version no line holds answered {other:?}, not absent"),
        }
        assert!(
            served
                .asked()
                .iter()
                .all(|a| !a.path.ends_with("/download")),
            "a crate was read for a version the index file does not hold"
        );
    }
}
