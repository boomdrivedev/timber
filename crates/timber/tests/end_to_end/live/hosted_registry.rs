//! A job's publish to the cloud's own registry, which staging's sign-in
//! marks hosted, run on GitHub on a real push, in the repository the host
//! names in `env.TIMBER_TOOLS_HOSTED_REPOSITORY` of its
//! `devenv.local.nix`, `<owner>/<name>`, a repository registered with a
//! staging drive whose account keeps the cloud's own registry.
//! `env.TIMBER_TOOLS_HOSTED_REGISTRY` names the drive's registry as the
//! sign-in names it, `<name>/<path>`, such as
//! `registry.codecorral.dev/acme/shop`, and `env.TIMBER_TOOLS_HOSTED_TOKEN`
//! the file of a token, which a person makes, that may push to the
//! repository, write its workflows and run its actions. The `gh` is the
//! one the tree pins, `TIMBER_TOOLS_GH_CLI`, never the `gh` on a person's
//! path, and git reads the token alone, none of the host's credentials.
//!
//! It takes the sign-in check's run, [`super::github::Proof`]: it reads
//! the repository's variable `TIMBER_DRIVE`, clones the repository,
//! refuses one whose default branch holds timber's policy file or
//! workflow, commits a policy that declares nothing, a file of the run's
//! own and the workflow `timber init actions` writes, with the job's
//! `TIMBER_CLOUD`, staging's address, and the step's `registry`,
//! `<the registry's host>/<the first part of its root>/timber-input`,
//! under the hosted host. timber's action logs in to that input, so it
//! writes a password for the hosted host into the job's Docker
//! configuration, and the publish passes only where timber sends none
//! there and signs in with the job's identity token for the cloud's
//! origin. It pushes, and waits for the push's run to complete.
//!
//! It passes only where the run concludes success and the publish's
//! answer that timber's action prints in the run's log names the store
//! `registry <name>/<path>` and a version's index. A publish to any other
//! store, or a run that fails, fails naming both, with the push's run
//! printed. It reads no index from the host: a host has no sign-in that
//! the hosted registry takes, and an unsigned read needs a repository
//! marked public. The publish's answer is the proof, as the registry
//! profile reads each tag back after it puts it, under the job's token.
//!
//! Whatever the run answered, it pushes a commit that removes the three
//! files, saying where it could not. The published version stays where it
//! was published (a-published-version-stays-where-it-was-published), and
//! the test prints its version, its tag and its registry.
//!
//! Its token is a file a person makes, so it runs by hand under
//! `check-sign-in-hosted-registry` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming
//! each setting the host does not name, before anything reaches GitHub,
//! rather than pass without running.

use std::path::PathBuf;

use super::github::{settings, Check, Proof, Setting, Settings};

/// The settings a host names the check's repository, registry and token
/// by.
const REPOSITORY: &str = "TIMBER_TOOLS_HOSTED_REPOSITORY";
const REGISTRY: &str = "TIMBER_TOOLS_HOSTED_REGISTRY";
const TOKEN: &str = "TIMBER_TOOLS_HOSTED_TOKEN";

/// The check: its word, what it proves and its three settings.
static CHECK: Check = Check {
    word: "hosted registry",
    proves: "a job's publish to the cloud's own registry",
    repository: Setting {
        name: REPOSITORY,
        holds: "`<owner>/<name>`, a repository registered with a staging drive whose account \
                keeps the cloud's own registry",
    },
    registry: Setting {
        name: REGISTRY,
        holds: "`<name>/<path>`, the drive's registry as staging's sign-in names it, such as \
                `registry.codecorral.dev/acme/shop`",
    },
    token: Setting {
        name: TOKEN,
        holds: "the file of a token that may push to the repository, write its workflows and \
                run its actions",
    },
};

#[test]
fn a_jobs_publish_goes_to_the_hosted_registry_as_the_job() {
    let mut proof = Proof::new(&CHECK);
    let head = proof.push();
    let answered = proof.answered(&head);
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
    assert!(
        words.contains("the cloud's own registry"),
        "the refusal names what the check proves: {words}"
    );

    let named = [
        (REPOSITORY, "acme/proof"),
        (REGISTRY, "registry.codecorral.dev/acme/shop"),
        (TOKEN, "/tmp/token"),
    ];
    assert_eq!(
        of(&named),
        Ok(Settings {
            repository: "acme/proof".into(),
            registry: "registry.codecorral.dev/acme/shop".into(),
            token: PathBuf::from("/tmp/token"),
        })
    );
}
