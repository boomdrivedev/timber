//! The store seam over an OCI registry, against a zot and a reference
//! distribution each started for the test: the conformance suite's store
//! group over each, and what only a real registry proves beside it, a
//! signature another tool pushed left as it was, in the referrers API or
//! the referrers tag, an attestation's referrers tag another writer
//! put over merged again until it lists the attestation, a version and a
//! cache entry pushed by hand under each set of timber's names, a registry
//! reached through a Docker credential helper, which no file is written
//! with, and a blob over 64 MiB put in parts and read back whole. The
//! profile's own cases, its
//! repositories, tags, cache manifests, a race read back, a mount and a
//! moved root, are its unit tests' over the stub registry. Needs the
//! registries the devenv shell pins, so it is in the tools layer.

use crate::registry;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::rc::Rc;
use std::time::Duration;

use registry::{Kind, Proxy, RegistryRig, Server, PASSWORD, USER};
use serde_json::{json, Value};
use tempfile::TempDir;
use timber_command::profiles::store::registry::Registry;
use timber_command::profiles::store::End;
use timber_conformance::run;
use timber_conformance::seams::store::{self, BYTES};
use timber_seams::{
    utc_seconds, ArtifactMeta, BuildId, Claim, ClaimKind, Digest, Ecosystem, EcosystemName,
    Envelope, Held, Manifest, Name, Pushed, Revision, SeamError, SeamResult, Signature, SignerId,
    Store, Version, IN_TOTO,
};

const IMAGE_MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
const IMAGE_INDEX: &str = "application/vnd.oci.image.index.v1+json";
const ENVELOPE: &str = "application/vnd.agentplot.timber.envelope.v1+json";
const EMPTY: &str = "application/vnd.oci.empty.v1+json";
const COSIGN: &str = "application/vnd.dev.cosign.artifact.sig.v1+json";

/// An artifact of `name` at `version` over `bytes`, its bytes put first.
fn artifact(store: &dyn Store, name: &str, version: &str, bytes: &[u8]) -> Manifest {
    Manifest::Artifact {
        meta: ArtifactMeta::new(
            Ecosystem::new("npm"),
            EcosystemName::new(name),
            Version::new(version),
        )
        .unwrap(),
        layers: vec![store.put_bytes(bytes).unwrap().digest],
    }
}

/// An artifact put, by its digest.
fn put(store: &dyn Store, version: &str) -> Digest {
    store
        .put_artifact(&artifact(store, "site", version, version.as_bytes()))
        .unwrap()
        .digest
}

/// An attestation about `subject`, as a signer would make it.
fn attestation(subject: &Digest, says: &str) -> Envelope {
    let claim = Claim {
        subject: subject.clone(),
        kind: ClaimKind::Verdict,
        revision: Revision::new("4f2a9c1"),
        build: None,
        body: json!({ "says": says }),
    };
    Envelope::signed(
        IN_TOTO,
        claim.payload(),
        Signature {
            signer: SignerId::new("a tester"),
            keyid: String::new(),
            sig: vec![7, 7],
            material: None,
        },
    )
}

fn refused<T: std::fmt::Debug>(answer: SeamResult<T>) -> timber_seams::Refusal {
    match answer {
        Err(SeamError::Refused(r)) => r,
        other => panic!("answered {other:?}, not refused"),
    }
}

/// Where the API of the repository's own of a store bound for
/// `acme/site` is, under its root, as a URL ending in `/`.
fn own(store: &Registry) -> String {
    format!("{}acme/site/", store.base())
}

/// What a registry answers a plain `GET` of `url` accepting `accept`.
fn get(url: &str, accept: &str) -> (u16, Vec<u8>) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut answered = agent.get(url).header("accept", accept).call().unwrap();
    let body = answered.body_mut().read_to_vec().unwrap();
    (answered.status().as_u16(), body)
}

/// What a registry answers a plain `PUT` of `bytes` to `url`.
fn put_raw(url: &str, content_type: &str, bytes: &[u8]) -> u16 {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    agent
        .put(url)
        .header("content-type", content_type)
        .send(bytes)
        .unwrap()
        .status()
        .as_u16()
}

fn group(kind: Kind) {
    let server = Rc::new(Server::start(kind));
    let report = run(store::GROUP, &store::scenarios(), &|| {
        Box::new(RegistryRig::new(&server))
    });
    report.assert();
    assert!(
        report.profile.starts_with("OCI registry 127.0.0.1:"),
        "the report names {}",
        report.profile
    );
    assert_eq!(report.ran, store::scenarios().len());
    let not: Vec<&str> = report.not_applicable.iter().map(|n| n.scenario).collect();
    assert_eq!(not, ["a name moved from where it is not"], "{report}");
}

#[test]
fn zot_keeps_the_stores_contract() {
    group(Kind::Zot);
}

#[test]
fn the_reference_distribution_keeps_the_stores_contract() {
    group(Kind::Distribution);
}

/// On each registry, a blob of 64 MiB and one byte goes through its
/// upload in two parts, each a `PATCH` the registry takes, and a closing
/// `PUT`, and a read by its digest answers the same bytes
/// (timber-sends-a-file-over-64-mib-to-a-registry-in-parts).
#[test]
fn a_file_over_64_mib_is_put_in_parts_to_each_registry() {
    let blob: Vec<u8> = (0..64 * 1024 * 1024 + 1).map(|i| (i % 251) as u8).collect();
    let digest = Digest::of(&blob);
    for kind in [Kind::Zot, Kind::Distribution] {
        let server = Server::start(kind);
        let proxy = Proxy::before(&server);
        let repository = server.repository();
        let put = proxy
            .store(&repository)
            .put_bytes(&blob)
            .unwrap_or_else(|e| panic!("{} did not take the blob: {e}", kind.name()));
        assert_eq!(put.digest, digest, "{}", kind.name());
        assert!(!put.held_already, "{}", kind.name());
        let upload: Vec<(String, u16)> = proxy
            .passed()
            .into_iter()
            .filter(|p| p.path.contains("/blobs/uploads/"))
            .map(|p| (p.method, p.status))
            .collect();
        assert_eq!(
            upload,
            [
                ("POST".to_string(), 202),
                ("PATCH".to_string(), 202),
                ("PATCH".to_string(), 202),
                ("PUT".to_string(), 201),
            ],
            "{}",
            kind.name()
        );
        match registry::site(&repository).read(&digest) {
            Ok(Held::Bytes(read)) => assert!(
                read == blob,
                "{} answered {} other bytes for {digest}",
                kind.name(),
                read.len()
            ),
            other => panic!(
                "{} answered {:?} for {digest}",
                kind.name(),
                other.map(|_| "a manifest")
            ),
        }
    }
}

/// A signature another tool pushes as a referrer of `subject`, listed
/// in the subject's referrers tag where the registry answers no
/// referrers API, as that tool would list it; its digest.
fn their_referrer(store: &Registry, subject: &Digest, kind: Kind) -> Digest {
    let (_, held) = get(
        &format!("{}manifests/{subject}", own(store)),
        IMAGE_MANIFEST,
    );
    let layer = store.put_bytes(b"their signature").unwrap().digest;
    let empty = store.put_bytes(b"{}").unwrap().digest;
    let manifest = serde_json::to_vec(&json!({
        "schemaVersion": 2,
        "mediaType": IMAGE_MANIFEST,
        "artifactType": COSIGN,
        "config": {"mediaType": EMPTY, "digest": empty, "size": 2},
        "layers": [{"mediaType": "application/octet-stream", "digest": layer, "size": 15}],
        "subject": {"mediaType": IMAGE_MANIFEST, "digest": subject, "size": held.len()},
    }))
    .unwrap();
    let digest = Digest::of(&manifest);
    let url = format!("{}manifests/{digest}", own(store));
    assert_eq!(put_raw(&url, IMAGE_MANIFEST, &manifest), 201);
    if kind == Kind::Distribution {
        let tag = format!("{}manifests/sha256-{}", own(store), subject.hex());
        let (status, bytes) = get(&tag, IMAGE_INDEX);
        let mut index: Value = if status == 200 {
            serde_json::from_slice(&bytes).unwrap()
        } else {
            json!({"schemaVersion": 2, "mediaType": IMAGE_INDEX, "manifests": []})
        };
        index["manifests"].as_array_mut().unwrap().push(json!({
            "mediaType": IMAGE_MANIFEST,
            "digest": digest,
            "size": manifest.len(),
            "artifactType": COSIGN,
        }));
        assert_eq!(
            put_raw(&tag, IMAGE_INDEX, &serde_json::to_vec(&index).unwrap()),
            201
        );
    }
    digest
}

/// The index a subject's referrers are listed in, in the repository's
/// own: the referrers API's on zot, and the referrers tag on the
/// distribution, which answers no referrers API.
fn referrers(store: &Registry, subject: &Digest, kind: Kind) -> Value {
    let url = match kind {
        Kind::Zot => format!("{}referrers/{subject}", own(store)),
        Kind::Distribution => format!("{}manifests/sha256-{}", own(store), subject.hex()),
    };
    let (status, bytes) = get(&url, IMAGE_INDEX);
    assert_eq!(status, 200, "{url}: {}", String::from_utf8_lossy(&bytes));
    serde_json::from_slice(&bytes).unwrap()
}

/// On each registry, a signature another tool pushed between two of
/// timber's attestations is listed beside them as that tool listed it,
/// and left; timber answers its own two alone, in the form other tools
/// read: each listed as timber's envelope, and, in the distribution's
/// referrers tag, with its predicate's type.
#[test]
fn another_tools_referrer_is_not_answered_and_is_left() {
    for kind in [Kind::Zot, Kind::Distribution] {
        let server = Server::start(kind);
        let store = server.store();
        let subject = put(&store, "1.0.0");
        let ours = attestation(&subject, "it passed");
        store.attach(&subject, &ours).unwrap();
        let theirs = their_referrer(&store, &subject, kind);
        let again = attestation(&subject, "it passed again");
        store.attach(&subject, &again).unwrap();
        let claims = store.claims_of(&subject).unwrap();
        assert_eq!(claims.len(), 2, "{}: {claims:?}", kind.name());
        assert!(claims.contains(&ours) && claims.contains(&again));

        let index = referrers(&store, &subject, kind);
        assert_eq!(index["mediaType"], IMAGE_INDEX, "{index}");
        let entries = index["manifests"].as_array().unwrap();
        assert_eq!(entries.len(), 3, "{index}");
        assert!(entries
            .iter()
            .any(|e| e["digest"] == theirs.as_str() && e["artifactType"] == COSIGN));
        let timbers: Vec<&Value> = entries
            .iter()
            .filter(|e| e["artifactType"] == ENVELOPE)
            .collect();
        assert_eq!(timbers.len(), 2, "{index}");
        if kind == Kind::Distribution {
            for entry in timbers {
                assert_eq!(
                    entry["annotations"]["in-toto.io/predicate-type"],
                    ClaimKind::Verdict.predicate_type(),
                    "{entry}"
                );
            }
        }
        let (status, _) = get(
            &format!("{}manifests/{theirs}", own(&store)),
            IMAGE_MANIFEST,
        );
        assert_eq!(status, 200, "{}: their referrer was removed", kind.name());
        if kind == Kind::Zot {
            let (status, _) = get(
                &format!("{}manifests/sha256-{}", own(&store), subject.hex()),
                IMAGE_INDEX,
            );
            assert_eq!(
                status, 404,
                "zot answered a subject, yet a referrers tag was pushed"
            );
        }
    }
}

/// An attestation whose referrers tag another writer puts over between
/// the put and its read back, with a list that lacks it, is merged again
/// from a fresh read and put once more, so the tag lists it and
/// claims-of answers it
/// (a-referrer-joins-its-subjects-referrers-tag-by-a-merge). The
/// reference distribution answers no referrers API, so the tag is the
/// one place a referrer is listed.
#[test]
fn a_referrers_tag_put_over_before_the_read_back_is_merged_again() {
    let server = Server::start(Kind::Distribution);
    let proxy = Proxy::before(&server);
    let repository = server.repository();
    let mut store = proxy.store(&repository);
    let subject = put(&store, "1.0.0");
    let direct = own(&registry::site(&repository));
    let first = std::cell::Cell::new(true);
    store.between_put_and_read_back(move |tag| {
        if tag.starts_with("sha256-") && first.replace(false) {
            let empty = json!({"schemaVersion": 2, "mediaType": IMAGE_INDEX, "manifests": []});
            let url = format!("{direct}manifests/{tag}");
            assert_eq!(
                put_raw(&url, IMAGE_INDEX, &serde_json::to_vec(&empty).unwrap()),
                201
            );
        }
    });
    let envelope = attestation(&subject, "it passed");
    proxy.passed();
    let tag = format!("sha256-{}", subject.hex());
    let attached = store.attach(&subject, &envelope).unwrap();
    assert!(!attached.held_already);
    let pushes: Vec<_> = proxy
        .passed()
        .into_iter()
        .filter(|p| p.method == "PUT" && p.path.ends_with(&format!("manifests/{tag}")))
        .collect();
    assert_eq!(pushes.len(), 2, "{pushes:?}");
    assert_eq!(store.claims_of(&subject).unwrap(), vec![envelope]);
}

/// Every file under `dir`, by its path there, with its bytes.
fn files(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(at) = dirs.pop() {
        for entry in fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                found.push((path.strip_prefix(dir).unwrap().to_path_buf(), bytes));
            }
        }
    }
    found.sort();
    found
}

/// A registry that asks for a credential: with none, a put is refused in
/// the registry's words; through a Docker credential helper the host's
/// configuration names, asked once and challenged once, every operation
/// answers, and neither the configuration nor anything beside it holds
/// the secret (timber-keeps-no-credential). A helper that fails, one that
/// answers nothing and one that holds no credential are told the same
/// whether or not the read has an end, with none of what a failed one printed.
fn behind_a_credential_helper(kind: Kind) {
    let server = Server::asking(kind);
    let proxy = Proxy::before(&server);
    let repository = server.repository();
    let path = std::env::var_os("PATH").unwrap_or_default();

    let none = TempDir::new().unwrap();
    fs::write(none.path().join("config.json"), "{}").unwrap();
    std::env::set_var("DOCKER_CONFIG", none.path());
    let store = proxy.store(&repository);
    let r = refused(store.put_bytes(BYTES));
    assert_eq!(&r.source, store.source());
    let words = r.said.unwrap();
    assert!(
        words.to_lowercase().contains("unauthorized"),
        "the registry's words were not carried: {words}"
    );

    let helpers = TempDir::new().unwrap();
    let asked = helpers.path().join("asked");
    let helper = helpers.path().join("docker-credential-timber-tools");
    fs::write(
        &helper,
        format!(
            "#!/bin/sh\nread -r server\necho \"$1 $server\" >> {}\n\
             printf '{{\"Username\":\"{USER}\",\"Secret\":\"{PASSWORD}\"}}'\n",
            asked.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o755)).unwrap();
    let config = TempDir::new().unwrap();
    let written = format!(
        r#"{{"credHelpers":{{"127.0.0.1:{}":"timber-tools"}}}}"#,
        proxy.port
    );
    fs::write(config.path().join("config.json"), &written).unwrap();
    let mut paths = vec![helpers.path().to_path_buf()];
    paths.extend(std::env::split_paths(&path));
    std::env::set_var("PATH", std::env::join_paths(paths).unwrap());

    for (name, does, said) in [
        (
            "fails",
            "echo out-of-it; echo err-of-it >&2; exit 1",
            "docker-credential-timber-fails did not exit with 0",
        ),
        ("empty", "exit 0", "response malformed"),
        (
            "none",
            "echo credentials not found in native keychain; exit 1",
            "unauthorized",
        ),
    ] {
        let helper = helpers
            .path()
            .join(format!("docker-credential-timber-{name}"));
        fs::write(&helper, format!("#!/bin/sh\nread -r server\n{does}\n")).unwrap();
        fs::set_permissions(&helper, fs::Permissions::from_mode(0o755)).unwrap();
        let config = TempDir::new().unwrap();
        let every = format!(r#"{{"credsStore":"timber-{name}"}}"#);
        fs::write(config.path().join("config.json"), every).unwrap();
        std::env::set_var("DOCKER_CONFIG", config.path());
        let endless = proxy.store(&repository);
        let within = proxy
            .store(&repository)
            .ending(End::after(Duration::from_secs(60)));
        let not = endless.put_bytes(BYTES).unwrap_err();
        assert_eq!(within.put_bytes(BYTES).unwrap_err(), not, "{name}");
        let words = not.to_string();
        assert!(words.to_lowercase().contains(said), "{name}: {words}");
        assert!(!words.contains("-of-it"), "{name}: {words}");
    }

    std::env::set_var("DOCKER_CONFIG", config.path());
    let store = proxy.store(&repository);
    proxy.passed();
    let answers = (
        store.put_artifact(&artifact(&store, "site", "1.0.0", BYTES)),
        store.resolve(&Name::new("never-made")),
    );
    std::env::set_var("PATH", &path);
    std::env::remove_var("DOCKER_CONFIG");

    let digest = answers
        .0
        .expect("an artifact put behind a credential")
        .digest;
    assert!(
        matches!(answers.1, Err(SeamError::Absent(_))),
        "{:?}",
        answers.1
    );
    assert_eq!(
        store.read(&digest).map(|h| matches!(h, Held::Manifest(_))),
        Ok(true)
    );
    let challenged = proxy
        .passed()
        .into_iter()
        .filter(|p| p.status == 401)
        .count();
    assert_eq!(challenged, 1, "the registry challenged more than once");
    let asked = fs::read_to_string(&asked).unwrap();
    assert_eq!(asked.lines().count(), 1, "{asked}");
    assert_eq!(asked.trim(), format!("get 127.0.0.1:{}", proxy.port));
    assert_eq!(
        files(config.path()),
        [("config.json".into(), written.into_bytes())]
    );
    for (_, bytes) in files(config.path()).iter().chain(&files(none.path())) {
        assert!(!String::from_utf8_lossy(bytes).contains(PASSWORD));
    }
}

#[test]
fn each_registry_is_reached_behind_a_credential_helper_and_nothing_is_written() {
    for kind in [Kind::Zot, Kind::Distribution] {
        behind_a_credential_helper(kind);
    }
}

/// timber's names as a registry holds them, each written out here, so the
/// profile's own table is not what these tests compare it with.
struct Spelled {
    index: &'static str,
    artifact: &'static str,
    meta: &'static str,
    envelope: &'static str,
    cache: &'static str,
    component: &'static str,
    ecosystem: &'static str,
    name: &'static str,
    store_name: &'static str,
}

/// `bytes` pushed by HTTP as a blob of the repository whose API is at
/// `api`; its descriptor as `media_type`.
fn push_blob(server: &Server, api: &str, media_type: &str, bytes: &[u8]) -> Value {
    let digest = Digest::of(bytes);
    let started = ureq::post(&format!("{api}blobs/uploads/"))
        .send_empty()
        .unwrap();
    let location = started.headers()["location"].to_str().unwrap();
    let mut to = match location.starts_with('/') {
        true => format!("http://{}{location}", server.host()),
        false => location.to_string(),
    };
    to.push(if to.contains('?') { '&' } else { '?' });
    to.push_str(&format!("digest={digest}"));
    assert_eq!(put_raw(&to, "application/octet-stream", bytes), 201);
    json!({"mediaType": media_type, "digest": digest, "size": bytes.len()})
}

/// `manifest` pushed by HTTP to the repository whose API is at `api`, by
/// `tag`, or by its digest where none is given; its digest and its size.
fn push_manifest(api: &str, tag: Option<&str>, manifest: &Value) -> (Digest, usize) {
    let bytes = serde_json::to_vec(manifest).unwrap();
    let digest = Digest::of(&bytes);
    let at = tag.unwrap_or(digest.as_str());
    let media_type = manifest["mediaType"].as_str().unwrap();
    let status = put_raw(&format!("{api}manifests/{at}"), media_type, &bytes);
    assert_eq!(status, 201, "{manifest}");
    (digest, bytes.len())
}

/// `site` 1.3.0 pushed by HTTP under `names` to the repository whose API is
/// at `api`: an artifact over the bytes `site`, and the version's index,
/// tagged `tag`; the digest of each, and the index's size.
fn push_version(server: &Server, api: &str, names: &Spelled, tag: &str) -> (Digest, Digest, usize) {
    let meta = br#"{"ecosystem":"npm","name":"site","version":"1.3.0"}"#;
    let (artifact, size) = push_manifest(
        api,
        None,
        &json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_MANIFEST,
            "artifactType": names.artifact,
            "config": push_blob(server, api, names.meta, meta),
            "layers": [push_blob(server, api, "application/octet-stream", b"site")],
        }),
    );
    let (index, index_size) = push_manifest(
        api,
        Some(tag),
        &json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_INDEX,
            "artifactType": names.index,
            "manifests": [{
                "mediaType": IMAGE_MANIFEST,
                "digest": artifact,
                "size": size,
                "artifactType": names.artifact,
                "annotations": {
                    names.ecosystem: "npm",
                    names.name: "site",
                    "org.opencontainers.image.version": "1.3.0",
                },
            }],
            "annotations": {
                names.component: "repository",
                "org.opencontainers.image.version": "1.3.0",
            },
        }),
    );
    (artifact, index, index_size)
}

/// `envelope` pushed by HTTP under `names` as a referrer of `subject`, an
/// index `size` bytes long, and listed in the subject's referrers tag where
/// the registry answers no referrers API.
fn push_referrer(
    server: &Server,
    api: &str,
    names: &Spelled,
    (subject, size): (&Digest, usize),
    envelope: &Envelope,
    kind: Kind,
) {
    let layer = serde_json::to_vec(envelope).unwrap();
    let (referrer, referrer_size) = push_manifest(
        api,
        None,
        &json!({
            "schemaVersion": 2,
            "mediaType": IMAGE_MANIFEST,
            "artifactType": names.envelope,
            "config": push_blob(server, api, EMPTY, b"{}"),
            "layers": [push_blob(server, api, names.envelope, &layer)],
            "subject": {"mediaType": IMAGE_INDEX, "digest": subject, "size": size},
        }),
    );
    if kind == Kind::Distribution {
        push_manifest(
            api,
            Some(&format!("sha256-{}", subject.hex())),
            &json!({
                "schemaVersion": 2,
                "mediaType": IMAGE_INDEX,
                "manifests": [{
                    "mediaType": IMAGE_MANIFEST,
                    "digest": referrer,
                    "size": referrer_size,
                    "artifactType": names.envelope,
                }],
            }),
        );
    }
}

/// On each registry, a version, a claim on it and a cache entry pushed by
/// HTTP under `names` are resolved, read and listed through the store.
fn reads_what_was_pushed_under(names: &Spelled) {
    const MOMENT: &str = "2026-07-01T00:00:00Z";
    for kind in [Kind::Zot, Kind::Distribution] {
        let server = Server::start(kind);
        let store = server.store().bound_for("moon", false);
        let api = own(&store);
        let (artifact, index, size) = push_version(&server, &api, names, "v1.3.0");
        let envelope = attestation(&index, "it passed");
        push_referrer(&server, &api, names, (&index, size), &envelope, kind);
        let listed = format!("{}artifact/npm/site/", store.base());
        assert_eq!(push_version(&server, &listed, names, "1.3.0").1, index);
        let cache = format!("{api}cache/moon/");
        let layer = push_blob(&server, &cache, "application/octet-stream", b"built");
        push_manifest(
            &cache,
            Some("b7e1"),
            &json!({
                "schemaVersion": 2,
                "mediaType": IMAGE_MANIFEST,
                "artifactType": names.cache,
                "config": push_blob(&server, &cache, EMPTY, b"{}"),
                "layers": [layer],
                "annotations": {
                    names.store_name: "cache/b7e1",
                    "org.opencontainers.image.created": MOMENT,
                },
            }),
        );

        let at = kind.name();
        assert_eq!(
            store.resolve(&Name::new("v1.3.0")),
            Ok(index.clone()),
            "{at}"
        );
        let Held::Manifest(Manifest::Index(read)) = store.read(&index).unwrap() else {
            panic!("{at}: the index was read as another thing")
        };
        assert_eq!(read.component().as_str(), "repository", "{at}");
        assert_eq!(read.version().as_str(), "1.3.0", "{at}");
        let [named] = read.artifacts() else {
            panic!("{at}: the index names {:?}", read.artifacts())
        };
        assert_eq!(named.digest, artifact, "{at}");
        let site = ArtifactMeta::new(
            Ecosystem::new("npm"),
            EcosystemName::new("site"),
            Version::new("1.3.0"),
        )
        .unwrap();
        assert_eq!(named.meta, site, "{at}");
        assert_eq!(
            store.read(&artifact),
            Ok(Held::Manifest(Manifest::Artifact {
                meta: site,
                layers: vec![Digest::of(b"site")],
            })),
            "{at}"
        );
        assert_eq!(store.claims_of(&index), Ok(vec![envelope]), "{at}");
        assert_eq!(
            store.versions(&Ecosystem::new("npm"), &EcosystemName::new("site")),
            Ok(vec![Version::new("1.3.0")]),
            "{at}"
        );

        let built = Digest::of(b"built");
        assert_eq!(
            store.resolve(&Name::new("cache/b7e1")),
            Ok(built.clone()),
            "{at}"
        );
        let entry = Pushed {
            digest: built,
            at: utc_seconds(MOMENT),
        };
        assert_eq!(
            store.cache_entries(),
            Ok(vec![(BuildId::new("b7e1"), Ok(entry))]),
            "{at}"
        );
    }
}

#[test]
fn named_before_reads_from_a_real_registry() {
    reads_what_was_pushed_under(&Spelled {
        index: "application/vnd.agentplot.timber.index",
        artifact: "application/vnd.agentplot.timber.artifact.npm",
        meta: "application/vnd.agentplot.timber.meta.v1+json",
        envelope: "application/vnd.agentplot.timber.envelope.v1+json",
        cache: "application/vnd.agentplot.timber.cache.v1",
        component: "io.github.agentplot.timber.component",
        ecosystem: "io.github.agentplot.timber.ecosystem",
        name: "io.github.agentplot.timber.name",
        store_name: "io.github.agentplot.timber.store-name",
    });
}

#[test]
fn named_timber_reads_from_a_real_registry() {
    reads_what_was_pushed_under(&Spelled {
        index: "application/vnd.timber.index.v1",
        artifact: "application/vnd.timber.artifact.npm.v1",
        meta: "application/vnd.timber.meta.v1+json",
        envelope: "application/vnd.timber.envelope.v1+json",
        cache: "application/vnd.timber.cache.v1",
        component: "dev.timber.component",
        ecosystem: "dev.timber.ecosystem",
        name: "dev.timber.name",
        store_name: "dev.timber.store-name",
    });
}
