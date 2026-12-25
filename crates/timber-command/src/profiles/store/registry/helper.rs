//! `docker-credential-timber`'s answers, by the verbs of Docker's
//! credential helper protocol
//! (docker-credential-timber-signs-in-to-the-clouds-registry). In a GitHub
//! Actions job, `get` answers the job's identity token for the cloud's
//! origin, asked at that moment, as an identity token for the server's
//! address it reads; outside a job, and in a job that gives no means to
//! ask a token, it answers that it holds no credential, in the words
//! Docker's own helpers name none with, so a reader of Docker's
//! configuration goes on without one. It stores, erases and lists
//! nothing, and writes the token nowhere (timber-keeps-no-credential).
//! Every answer is made here, and [`main`] prints it for the program, which
//! holds nothing but the name of its build
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::io::Read as _;

use serde::Serialize;

use crate::profiles::drive_store::drive::job::JobSync;
use crate::version::{self, Build, Named};

/// The helper's name, which Docker's `credHelpers` names `timber`.
pub const NAME: &str = "docker-credential-timber";

/// What a helper of Docker's prints where it holds no credential for the
/// server, which Docker and `docker_credential` read as none.
pub const NOT_FOUND: &str = "credentials not found in native keychain";

/// The verbs the helper takes.
const VERBS: &str = "get, store, erase, list and version";

/// What a run of the helper answers: its exit code, its standard output
/// and its standard error, each without a closing newline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Ran {
    /// `out` answered, exit 0.
    fn answered(out: impl Into<String>) -> Ran {
        Ran {
            code: 0,
            out: out.into(),
            err: String::new(),
        }
    }

    /// No answer, `err` saying why, exit 1.
    fn failed(err: String) -> Ran {
        Ran {
            code: 1,
            out: String::new(),
            err: format!("{NAME}: {err}"),
        }
    }

    /// No credential held, as Docker's helpers answer it, `why` on the
    /// standard error, exit 1.
    fn not_found(why: String) -> Ran {
        Ran {
            code: 1,
            out: NOT_FOUND.to_string(),
            err: format!("{NAME}: {why}"),
        }
    }
}

/// A credential as `get` answers it, in Docker's field names and order.
#[derive(Serialize)]
struct Credential<'a> {
    #[serde(rename = "ServerURL")]
    server_url: &'a str,
    #[serde(rename = "Username")]
    username: &'a str,
    #[serde(rename = "Secret")]
    secret: &'a str,
}

/// The name Docker's protocol gives a credential that is an identity
/// token.
const IDENTITY_TOKEN: &str = "<token>";

/// Whether `verb` reads its standard input: `get`, a server's address,
/// and `store` and `erase`, a credential and an address.
pub fn reads_input(verb: &str) -> bool {
    matches!(verb, "get" | "store" | "erase")
}

/// The program: this process's first argument the verb, its standard input
/// read for a verb that takes one, and [`run`]'s answer printed, as `build`
/// in `job`.
pub fn main(build: Build, job: Option<JobSync>) -> ! {
    let named = version::name(build);
    let verb = std::env::args().nth(1).unwrap_or_default();
    let mut input = String::new();
    if reads_input(&verb) {
        if let Err(error) = std::io::stdin().read_to_string(&mut input) {
            eprintln!("{NAME}: its standard input could not be read: {error}");
            std::process::exit(1);
        }
    }
    let ran = run(&verb, &input, job, &named);
    if !ran.out.is_empty() {
        println!("{}", ran.out);
    }
    if !ran.err.is_empty() {
        eprintln!("{}", ran.err);
    }
    std::process::exit(ran.code);
}

/// The answer to `verb` of the helper that `named` names, given `input` on
/// its standard input, in `job`, none outside a GitHub Actions job:
///
/// - `get`: in a job that gives its token, the address `input` names as
///   `ServerURL`, `<token>` as `Username`, and the job's identity token
///   for the cloud's origin as `Secret`, exit 0; outside a job, or in one
///   that gives no token URL or bearer, [`NOT_FOUND`], why on the
///   standard error, exit 1; where the cloud's address is no origin, or
///   the token cannot be had, words naming `TIMBER_CLOUD` or the token
///   endpoint's answer, and no credential, exit 1.
/// - `store` and `erase`: nothing written, saying the helper keeps no
///   credential, exit 1.
/// - `list`: `{}`, exit 0.
/// - `version` and `--version`: the helper's name and the words that
///   `timber --version` prints after its own, exit 0.
/// - any other: the verbs it takes, exit 1.
pub fn run(verb: &str, input: &str, job: Option<JobSync>, named: &Named) -> Ran {
    match verb {
        "get" => get(input, job),
        "store" | "erase" => Ran::failed(format!(
            "it keeps no credential: it answers a job's identity token at each get, and {verb} \
             writes nothing"
        )),
        "list" => Ran::answered("{}"),
        "version" | "--version" => Ran::answered(format!("{NAME} {}", named.line())),
        other => Ran::failed(format!("it takes the verbs {VERBS}, and not {other:?}")),
    }
}

/// `get`'s answer for the server's address `input`.
fn get(input: &str, job: Option<JobSync>) -> Ran {
    let Some(job) = job else {
        return Ran::not_found(
            "it answers only in a GitHub Actions job, where GITHUB_ACTIONS is true".into(),
        );
    };
    if let Err(unasked) = job.gives_token() {
        return Ran::not_found(unasked.to_string());
    }
    let token = match job.identity_token() {
        Ok(token) => token,
        Err(unasked) => {
            let asked = match job.cloud() {
                Ok(cloud) => format!(" for {}", cloud.as_str()),
                Err(_) => String::new(),
            };
            return Ran::failed(format!("the job's identity token{asked}: {unasked}"));
        }
    };
    let credential = Credential {
        server_url: input.trim(),
        username: IDENTITY_TOKEN,
        secret: &token,
    };
    Ran::answered(serde_json::to_string(&credential).expect("a credential is JSON"))
}

#[cfg(test)]
mod tests {
    use super::{run as run_as, *};
    use crate::profiles::drive_store::drive::job::stand_ins::{job, token_endpoint};
    use crate::profiles::drive_store::drive::job::{GITHUB_ACTIONS, TIMBER_CLOUD};
    use crate::profiles::loopback::Loopback;
    use crate::profiles::signer::workflow::{TOKEN_BEARER, TOKEN_URL};

    /// The helper's answer, of a build that no installer placed.
    fn run(verb: &str, input: &str, job: Option<JobSync>) -> Ran {
        run_as(verb, input, job, &named(None))
    }

    fn named(version: Option<&str>) -> Named {
        Named {
            version: version.map(str::to_string),
            tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".into(),
            built_by: "rustc 1.99.1 for aarch64-apple-darwin".into(),
        }
    }

    /// The job whose token URL is `endpoint`'s, with `more` settings.
    fn in_a_job(endpoint: &Loopback, more: &[(&str, &str)]) -> Option<JobSync> {
        let url = format!("{}/token?api-version=2.0", endpoint.address());
        let mut settings = vec![
            (GITHUB_ACTIONS, "true"),
            (TOKEN_URL, url.as_str()),
            (TOKEN_BEARER, "the job's bearer"),
        ];
        settings.extend_from_slice(more);
        job(&settings)
    }

    /// The audience of each token `endpoint` was asked for.
    fn audiences(endpoint: &Loopback) -> Vec<String> {
        endpoint
            .asked_at("/token")
            .iter()
            .map(|asked| asked.query("audience").unwrap_or_default().to_string())
            .collect()
    }

    // Requirement: In a job, the helper answers the job's identity token

    #[test]
    fn a_jobs_get_answers_its_identity_token_for_timbers_cloud() {
        let endpoint = token_endpoint();
        let ran = run("get", "registry.timber.dev\n", in_a_job(&endpoint, &[]));
        assert_eq!(
            ran,
            Ran {
                code: 0,
                out: r#"{"ServerURL":"registry.timber.dev","Username":"<token>","Secret":"id-1"}"#
                    .into(),
                err: String::new(),
            }
        );
        assert_eq!(audiences(&endpoint), ["https://app.timber.dev"]);
    }

    #[test]
    fn a_job_of_the_test_copy_asks_for_its_clouds_origin() {
        let endpoint = token_endpoint();
        let job = in_a_job(
            &endpoint,
            &[(TIMBER_CLOUD, "https://timber.codecorral.dev")],
        );
        let ran = run("get", "registry.codecorral.dev", job);
        assert_eq!(ran.code, 0, "{ran:?}");
        assert_eq!(
            ran.out,
            r#"{"ServerURL":"registry.codecorral.dev","Username":"<token>","Secret":"id-1"}"#
        );
        assert_eq!(audiences(&endpoint), ["https://timber.codecorral.dev"]);
    }

    // Requirement: The helper answers no credential where a job gives none

    #[test]
    fn a_hosts_get_answers_no_credential_and_asks_no_token() {
        let endpoint = token_endpoint();
        let url = format!("{}/token?api-version=2.0", endpoint.address());
        let host = job(&[(TOKEN_URL, url.as_str()), (TOKEN_BEARER, "a bearer")]);
        assert!(host.is_none(), "a host was read as a job");
        let ran = run("get", "registry.timber.dev", host);
        assert_eq!(ran.code, 1, "{ran:?}");
        assert_eq!(ran.out, NOT_FOUND);
        assert!(ran.err.contains("only in a GitHub Actions job"), "{ran:?}");
        assert!(endpoint.asked().is_empty(), "a token was asked");
    }

    #[test]
    fn a_job_with_no_id_token_permission_answers_no_credential() {
        let ran = run(
            "get",
            "registry.timber.dev",
            job(&[(GITHUB_ACTIONS, "true"), (TOKEN_BEARER, "a bearer")]),
        );
        assert_eq!(ran.code, 1, "{ran:?}");
        assert_eq!(ran.out, NOT_FOUND);
        assert!(ran.err.contains("ACTIONS_ID_TOKEN_REQUEST_URL"), "{ran:?}");
    }

    // Requirement: A job's token that cannot be had fails the helper

    #[test]
    fn a_token_url_that_answers_500_fails_the_helper_with_its_words() {
        let endpoint = Loopback::start(|_| (500, r#"{"message":"the endpoint broke"}"#.into()));
        let ran = run("get", "registry.timber.dev", in_a_job(&endpoint, &[]));
        assert_eq!(ran.code, 1, "{ran:?}");
        assert!(ran.err.contains("500"), "{ran:?}");
        assert!(ran.err.contains("the endpoint broke"), "{ran:?}");
        assert!(!ran.out.contains("Secret"), "{ran:?}");
        assert_eq!(ran.out, "");
    }

    #[test]
    fn a_cloud_of_no_origin_fails_the_helper_and_asks_no_token() {
        let endpoint = token_endpoint();
        let job = in_a_job(&endpoint, &[(TIMBER_CLOUD, "ftp://timber.example")]);
        let ran = run("get", "registry.timber.dev", job);
        assert_eq!(ran.code, 1, "{ran:?}");
        assert!(ran.err.contains("TIMBER_CLOUD"), "{ran:?}");
        assert!(ran.err.contains("ftp://timber.example"), "{ran:?}");
        assert_eq!(ran.out, "");
        assert!(endpoint.asked().is_empty(), "a token was asked");
    }

    // Requirement: The helper stores, erases and lists nothing

    #[test]
    fn a_login_that_would_store_is_refused_and_nothing_is_kept() {
        let endpoint = token_endpoint();
        let credential = r#"{"ServerURL":"registry.timber.dev","Username":"u","Secret":"s"}"#;
        for verb in ["store", "erase"] {
            assert!(reads_input(verb));
            let ran = run(verb, credential, in_a_job(&endpoint, &[]));
            assert_eq!(ran.code, 1, "{verb}: {ran:?}");
            assert_eq!(ran.out, "");
            assert!(ran.err.contains("keeps no credential"), "{verb}: {ran:?}");
        }
        assert_eq!(run("list", "", None), Ran::answered("{}"));
        assert!(!reads_input("list"));
        assert!(endpoint.asked().is_empty(), "a token was asked");
    }

    #[test]
    fn the_helper_names_its_tree_and_its_build_as_timber_does() {
        for verb in ["version", "--version"] {
            assert_eq!(
                run(verb, "", None),
                Ran::answered(
                    "docker-credential-timber tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, \
                     built by rustc 1.99.1 for aarch64-apple-darwin"
                )
            );
            assert_eq!(
                run_as(verb, "", None, &named(Some("0.31.0"))),
                Ran::answered(
                    "docker-credential-timber 0.31.0, \
                     tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, \
                     built by rustc 1.99.1 for aarch64-apple-darwin"
                )
            );
        }
    }

    #[test]
    fn another_verb_is_refused_naming_the_verbs() {
        let ran = run("delete", "", None);
        assert_eq!(ran.code, 1, "{ran:?}");
        assert!(ran.err.contains(VERBS), "{ran:?}");
        assert!(ran.err.contains("\"delete\""), "{ran:?}");
    }
}
