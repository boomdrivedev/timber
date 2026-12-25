//! A job's publish to the registry that staging's sign-in names, run on
//! GitHub on a real push, in the repository the host names in
//! `env.TIMBER_TOOLS_SIGN_IN_REPOSITORY` of its `devenv.local.nix`,
//! `<owner>/<name>`, a repository registered with a staging drive that no
//! channel depends on. `env.TIMBER_TOOLS_SIGN_IN_REGISTRY` names the
//! drive's registry as the sign-in names it, `<name>/<path>`, and
//! `env.TIMBER_TOOLS_SIGN_IN_TOKEN` the file of a token, which a person
//! makes, that may push to the repository, write its workflows, run its
//! actions and read its packages in that registry. The `gh` is the one
//! the tree pins, `TIMBER_TOOLS_GH_CLI`, never the `gh` on a person's
//! path, and git reads the token alone, none of the host's credentials.
//!
//! The test reads the repository's variable `TIMBER_DRIVE`, clones the
//! repository, and refuses one whose default branch holds timber's policy
//! file or workflow. On the default branch it commits a policy file that
//! declares nothing, so the one component is the repository, a file of
//! the run's own under `proof/` with a fix's subject, so the publish
//! derives a new version, and the workflow that the built binary's
//! `timber init actions --branch <default branch>` writes. It adds two
//! lines to the workflow by hand: the job's `TIMBER_CLOUD`, staging's
//! address, and the step's `registry`, which timber's action requires and
//! logs in to, a root under the registry's host that the account does not
//! name. It pushes, and waits for the push's run to complete.
//!
//! It passes only where the run concludes success, the publish's answer
//! that timber's action prints in the run's log names the store
//! `registry <name>/<path>` and a version's index, and the registry serves
//! that index in `<name>/<path>/<owner>/<name>`, read through timber's
//! registry profile with the token as the host's Docker credential. A
//! publish to the action's input, or to any registry but the sign-in's,
//! fails naming both
//! (timber-binds-the-registry-of-the-checkouts-drive,
//! a-change-of-registry-takes-effect-at-the-next-publish).
//!
//! Whatever the run answered, it pushes a commit that removes the three
//! files, saying where it could not. The published version stays where it
//! was published (a-published-version-stays-where-it-was-published), and
//! the test prints its version, its tag and its registry.
//!
//! Its token is a file a person makes, so it runs by hand under
//! `check-sign-in-registry` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! each setting the host does not name, before anything reaches GitHub,
//! rather than pass without running.

use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::json;
use timber_command::profiles::store::registry::Registry;
use timber_seams::{Held, Manifest, RepositoryName, Store, REPOSITORY_COMPONENT};

use super::github::{
    input, publish_answer, repositorys, settings, signed_in, Check, Proof, Setting, Settings,
};

/// The settings a host names the check's repository, registry and token
/// by.
const REPOSITORY: &str = "TIMBER_TOOLS_SIGN_IN_REPOSITORY";
const REGISTRY: &str = "TIMBER_TOOLS_SIGN_IN_REGISTRY";
const TOKEN: &str = "TIMBER_TOOLS_SIGN_IN_TOKEN";

/// The check: its word, what it proves and its three settings.
static CHECK: Check = Check {
    word: "sign-in",
    proves: "a job's publish to its sign-in's registry",
    repository: Setting {
        name: REPOSITORY,
        holds: "`<owner>/<name>`, a repository registered with a staging drive that no channel \
                depends on",
    },
    registry: Setting {
        name: REGISTRY,
        holds: "`<name>/<path>`, the drive's registry as staging's sign-in names it, such as \
                `ghcr.io/acme-inc/shop`",
    },
    token: Setting {
        name: TOKEN,
        holds: "the file of a token that may push to the repository, write its workflows, run \
                its actions and read its packages in that registry",
    },
};

/// The Docker configuration in `dir` that gives `token` for `host`, which
/// timber's registry profile reads through `DOCKER_CONFIG`.
fn docker_config(dir: &Path, host: &str, token: &str) -> PathBuf {
    let config = dir.join("docker");
    fs::create_dir_all(&config).unwrap();
    let auth = STANDARD.encode(format!("x-access-token:{token}"));
    let file = json!({ "auths": { host: { "auth": auth } } });
    fs::write(config.join("config.json"), file.to_string()).unwrap();
    config
}

#[test]
fn a_jobs_publish_goes_to_the_registry_its_sign_in_names() {
    let mut proof = Proof::new(&CHECK);
    let head = proof.push();
    let answered = proof.answered(&head);
    let (repository, registry) = (&proof.settings.repository, &proof.settings.registry);

    let (owner, name) = repository.split_once('/').unwrap();
    let host = registry.split('/').next().unwrap();
    let token = fs::read_to_string(&proof.settings.token).unwrap();
    let config = docker_config(proof.github.dir.path(), host, token.trim_end());
    std::env::set_var("DOCKER_CONFIG", &config);
    let served = Registry::new(registry)
        .expect("a registry's host and root")
        .for_repository(Ok(RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }));
    let held = served.read(&answered.digest);
    let index = answered.published["index"].as_str().unwrap_or_default();
    assert!(
        matches!(held, Ok(Held::Manifest(Manifest::Index(_)))),
        "{registry}/{owner}/{name} answered {index} with {held:?}, where the publish put an \
         index"
    );
    proof.print(&answered);
}

#[test]
fn each_missing_setting_is_named() {
    let of = |pairs: &[(&str, &str)]| {
        let map: std::collections::BTreeMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        settings(&CHECK, move |name| map.get(name).cloned())
    };
    let words = of(&[]).expect_err("no setting was named");
    for setting in [REPOSITORY, REGISTRY, TOKEN] {
        assert!(words.contains(setting), "{words}");
    }

    let words = of(&[(REPOSITORY, "acme/proof"), (TOKEN, " ")]).expect_err("two were named");
    assert!(!words.contains(REPOSITORY), "{words}");
    assert!(words.contains(REGISTRY) && words.contains(TOKEN), "{words}");

    let named = [
        (REPOSITORY, "acme/proof"),
        (REGISTRY, "ghcr.io/acme-inc/shop"),
        (TOKEN, "/tmp/token"),
    ];
    for (setting, value) in [
        (REPOSITORY, "acme"),
        (REPOSITORY, "acme/proof/more"),
        (REGISTRY, "ghcr.io"),
        (REGISTRY, "https://ghcr.io/acme-inc/shop"),
    ] {
        let mut one_wrong: Vec<(&str, &str)> = named
            .iter()
            .copied()
            .filter(|(n, _)| *n != setting)
            .collect();
        one_wrong.push((setting, value));
        let words = of(&one_wrong).expect_err(value);
        assert!(words.contains(setting), "{value}: {words}");
        for other in [REPOSITORY, REGISTRY, TOKEN]
            .iter()
            .filter(|o| **o != setting)
        {
            assert!(!words.contains(other), "{value}: {words}");
        }
    }

    assert_eq!(
        of(&named),
        Ok(Settings {
            repository: "acme/proof".into(),
            registry: "ghcr.io/acme-inc/shop".into(),
            token: PathBuf::from("/tmp/token"),
        })
    );
}

#[test]
fn the_publishs_answer_is_read_from_the_actions_log() {
    let step = "timber\tRun boomdrivedev/timber-action@v1";
    let answer = json!({
        "answer": "ok",
        "value": { "components": [{
            "component": REPOSITORY_COMPONENT,
            "answer": "ok",
            "value": {
                "published": "version",
                "store": { "seam": "store", "profile": "registry ghcr.io/acme-inc/shop" },
            },
        }]},
    });
    let mut log = vec![format!(
        "{step}\t2026-12-19T10:00:00.0000000Z timber publish abc --branch main --json"
    )];
    for line in serde_json::to_string_pretty(&answer).unwrap().lines() {
        log.push(format!("{step}\t2026-12-19T10:00:01.0000000Z {line}"));
    }
    log.push(format!(
        "{step}\t2026-12-19T10:00:02.0000000Z timber follow 0.1.1"
    ));
    let read = publish_answer(&log.join("\n")).expect("an answer");
    assert_eq!(read, answer);
    assert_eq!(
        repositorys(&read).unwrap()["value"]["store"]["profile"],
        "registry ghcr.io/acme-inc/shop"
    );
    assert_eq!(publish_answer(&log[1..].join("\n")), None);
}

#[test]
fn the_written_workflow_takes_the_sign_ins_two_lines() {
    let written = "jobs:\n  timber:\n    runs-on: x\n    steps:\n      - uses: a@v1\n        \
                   with:\n          drive: d\n";
    let signed = signed_in(written, &input("ghcr.io/acme-inc/shop")).unwrap();
    assert_eq!(
        signed,
        "jobs:\n  timber:\n    runs-on: x\n    env:\n      TIMBER_CLOUD: \
         https://timber.codecorral.dev\n    steps:\n      - uses: a@v1\n        with:\n          \
         registry: ghcr.io/acme-inc/timber-input\n          drive: d\n"
    );
    assert!(signed_in("jobs: {}\n", "r").is_err());
}
