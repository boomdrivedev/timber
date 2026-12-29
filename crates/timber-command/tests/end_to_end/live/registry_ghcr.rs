//! The registry store, its run against GitHub's registry: the conformance
//! suite's store group and the cache manifest's scenarios under the root
//! the host names in `env.TIMBER_TOOLS_GHCR` of its `devenv.local.nix`,
//! bound for the repository `timber-checks/store`, reached with the
//! host's Docker credential for `ghcr.io`, every name they pass prefixed
//! by the run so no run's names meet an earlier one's, through the live
//! rig the run against ECR shares; then, in the same test, an artifact's
//! name made in a package the push makes, the mounts the registry took
//! reported, and the index read there with no credential, which must
//! never be answered the index. Where the registry store places each
//! package, and a moved repository's history carried, are the profile's
//! unit tests' over the stub registry and the core's. It refuses to run,
//! naming the setting, on a host that names no root of `ghcr.io`, rather
//! than pass without running
//! (every-profile-passes-the-one-conformance-suite,
//! no-gate-check-needs-a-persons-sign-in).

use crate::registry;

use registry::{
    cache_entries, live, run_prefix, signed_results, store_group_against, Prefixed, PUT_AT,
};
use timber_seams::{Digest, Manifest, Store};

/// The setting a host names its root of GitHub's registry by.
const SETTING: &str = "TIMBER_TOOLS_GHCR";

/// GitHub's registry's host.
const GHCR: &str = "ghcr.io";

/// What a read of a manifest accepts: timber's two manifest types.
const MANIFESTS: &str = "application/vnd.oci.image.index.v1+json, \
                         application/vnd.oci.image.manifest.v1+json";

/// The root the host names, `ghcr.io/<owner>/<path>`; a panic naming the
/// setting where it names none, or one of another host.
fn repository() -> String {
    let named = std::env::var(SETTING).unwrap_or_default();
    let named = named.trim();
    let mut parts = named.split('/');
    let ghcr = parts.next() == Some(GHCR);
    let path: Vec<&str> = parts.collect();
    if !ghcr || path.len() < 2 || path.iter().any(|p| p.is_empty()) {
        panic!(
            "the GHCR run names no root of GitHub's registry ({SETTING} is {named:?}): set \
             env.{SETTING} in devenv.local.nix to the root the GHCR check pushes under, \
             {GHCR}/<owner>/<path>, with a credential for {GHCR} in the host's Docker \
             configuration, a token with write:packages as `docker login {GHCR}` keeps it"
        );
    }
    named.to_string()
}

/// The store group, a signed result in a root where none was pushed before,
/// and the cache manifest's scenarios under the root the host names; then what the run records: an artifact's name made at an
/// index, so the push makes the name's repository under the root, with
/// whether GitHub's registry took each cross-repository mount; and a
/// read of the index in that repository with no credential, which is
/// never answered the index, since a repository made public on push
/// would publish a private store's artifacts
/// (the-registry-store-on-githubs-registry-asks-to-pull-and-push). Run
/// with `-- --nocapture` to read both.
#[test]
fn ghcr_keeps_the_stores_contract_and_keeps_a_repository_its_push_makes_private() {
    let repository = repository();
    store_group_against(&repository);
    signed_results(&repository);

    let registry = live(&repository)
        .bound_for("moon", false)
        .with_clock(Box::new(|| PUT_AT));
    let within = registry.bound();
    let prefix = format!("{}-cache-", run_prefix());
    cache_entries(
        &Prefixed {
            registry,
            prefix: prefix.clone(),
        },
        within,
        &prefix,
    );

    let prefix = run_prefix();
    let registry = live(&repository);
    let meta = timber_seams::ArtifactMeta::new(
        timber_seams::Ecosystem::new("file"),
        timber_seams::EcosystemName::new(format!("{prefix}-site")),
        timber_seams::Version::new("1.0.0"),
    )
    .unwrap();
    let layer = registry
        .put_bytes(format!("{prefix} the site").as_bytes())
        .unwrap()
        .digest;
    let artifact = registry
        .put_artifact(&Manifest::Artifact {
            meta: meta.clone(),
            layers: vec![layer],
        })
        .unwrap()
        .digest;
    let index = timber_seams::IndexMeta::new(
        timber_seams::ComponentName::new(timber_seams::REPOSITORY_COMPONENT),
        meta.version().clone(),
        vec![timber_seams::Artifact {
            digest: artifact,
            meta: meta.clone(),
        }],
    )
    .unwrap();
    let index = registry
        .put_artifact(&Manifest::Index(index))
        .unwrap()
        .digest;
    let name = timber_seams::artifact_name(meta.ecosystem(), meta.name(), meta.version());
    registry
        .name(&name, &index, None)
        .expect("the artifact name's repository, which the push makes");
    assert_eq!(registry.resolve(&name).as_ref(), Ok(&index));
    let mounts = registry.mounts();
    let taken = mounts.iter().filter(|(_, taken)| *taken).count();
    println!(
        "ghcr: {taken} of {} cross-repository mounts were taken, into {:?}",
        mounts.len(),
        mounts
            .iter()
            .map(|(r, _)| r)
            .collect::<std::collections::BTreeSet<_>>()
    );

    let (_, path) = repository.split_once('/').unwrap();
    let made = format!(
        "{path}/artifact/{}/{}",
        meta.ecosystem().as_str(),
        meta.name().as_str()
    );
    let (served, said) = anonymous(&made, &index);
    assert!(
        !served,
        "{GHCR}/{made} answered its index to a read with no credential: GitHub's registry made \
         it public on push, which would publish a private store's artifacts: {said}"
    );
    println!("ghcr: a read of {GHCR}/{made} with no credential answered: {said}");
}

/// Whether GitHub's registry answers the manifest `digest` of
/// `repository` to a read with no credential, and its words: the read
/// sent with no `authorization`, a challenge followed to its realm with
/// none, and the manifest asked again with whatever token the realm
/// answers. Any answer but the manifest's is the registry's, printed as
/// it gave it.
fn anonymous(repository: &str, digest: &Digest) -> (bool, String) {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let url = format!("https://{GHCR}/v2/{repository}/manifests/{digest}");
    let read = |authorization: Option<&str>| {
        let mut request = agent.get(&url).header("accept", MANIFESTS);
        if let Some(authorization) = authorization {
            request = request.header("authorization", authorization);
        }
        let mut answered = request
            .call()
            .unwrap_or_else(|e| panic!("{url} could not be read: {e}"));
        let challenge = answered
            .headers()
            .get("www-authenticate")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let body = answered.body_mut().read_to_string().unwrap_or_default();
        (answered.status().as_u16(), challenge, body)
    };

    let (status, challenge, body) = read(None);
    if status == 200 {
        return (true, format!("200 with no token: {body}"));
    }
    let Some(challenge) = challenge.filter(|_| status == 401) else {
        return (false, format!("{status} with no token: {body}"));
    };
    let param = |key: &str| {
        let start = challenge.find(&format!("{key}=\""))? + key.len() + 2;
        let end = challenge[start..].find('"')? + start;
        Some(challenge[start..end].to_string())
    };
    let Some(realm) = param("realm") else {
        return (false, format!("401 challenged with no realm: {challenge}"));
    };
    let mut asked = agent.get(&realm);
    for key in ["service", "scope"] {
        if let Some(value) = param(key) {
            asked = asked.query(key, value);
        }
    }
    let mut token = asked
        .call()
        .unwrap_or_else(|e| panic!("{realm} could not be read: {e}"));
    let token_status = token.status().as_u16();
    let token_body = token.body_mut().read_to_string().unwrap_or_default();
    if token_status != 200 {
        return (
            false,
            format!(
                "401 challenged {challenge}; the realm answered {token_status} with no credential: \
                 {token_body}"
            ),
        );
    }
    let answered: serde_json::Value = serde_json::from_str(&token_body).unwrap_or_default();
    let Some(token) = answered["token"]
        .as_str()
        .or(answered["access_token"].as_str())
        .filter(|t| !t.is_empty())
    else {
        return (
            false,
            format!("401 challenged {challenge}; the realm answered no token: {token_body}"),
        );
    };
    let (status, _, body) = read(Some(&format!("Bearer {token}")));
    (
        status == 200,
        format!(
            "401 challenged {challenge}; the realm answered an anonymous token; the read with it \
             answered {status}: {body}"
        ),
    )
}
