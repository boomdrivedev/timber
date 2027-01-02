//! The binding's reader of an installation's credentials, bound for apply
//! alone: it finds each sign-in of the installation's place ([`SignIns`])
//! and runs timber's own binary as the reader ([`super::reader`]), handing
//! it the place's address and the names on its standard input, and each
//! sign-in in a variable of timber's own name
//! (timber-gets-each-credential-through-secretspec).
//!
//! That run sees no variable that would choose another store, profile or
//! scope of SecretSpec's, and no sign-in but the ones found for it. Every
//! other variable is as the host or the job has it, since a provider may
//! open its place by one, and timber knows no provider
//! (a-repository-names-once-where-its-deploys-keys-are). Whatever stops
//! the read is unreadable, naming the credential, the installation and
//! where timber looked
//! (an-apply-that-cannot-read-its-credential-changes-nothing).
//!
//! A GitHub release's credential in a job is the job's own token, which it
//! reads from the job's variable and not through SecretSpec
//! (a-github-release-target-runs-gh-with-a-token-read-at-use).
//!
//! In a job it has each key masked before it hands one on
//! ([`super::mask`]), so no program has a key that the log would show, and it
//! reads none where nobody can mask it. The job's own token it leaves, since
//! GitHub masks that itself. Wherever it runs, no answer repeats what it read,
//! the sign-ins among it ([`keep_out_of_words`]).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use timber_seams::{
    is_too_short_to_hide, keep_out_of_words, CredentialName, Credentials, Given, Installation,
    Place, Seam, SeamError, SeamResult, Secret, Source,
};
use zeroize::Zeroizing;

use super::mask::Masks;
use super::reader::{Answer, Request, WORD};
use super::sign_in::{blank, SignIns};
use crate::profiles::run::Tool;
use crate::profiles::target::adapter::table::Named;

/// The profile name its answers carry.
pub const PROFILE: &str = "secretspec";

/// What the reader's run never sees of timber's own variables: SecretSpec's
/// four that choose what is read, and each sign-in timber did not set for
/// it.
const DROPPED: [&str; 5] = [
    "SECRETSPEC_PROVIDER",
    "SECRETSPEC_PROFILE",
    "SECRETSPEC_SCOPE",
    "SECRETSPEC_REASON",
    "TIMBER_SIGN_IN_*",
];

/// The reader of credentials over SecretSpec.
pub struct SecretSpec {
    tool: Tool,
    sign_ins: SignIns,
    /// Who masks a job's keys.
    masks: Masks,
    /// Each key that [`SecretSpec::keeps_out`] told of, by its name.
    short: RefCell<BTreeSet<String>>,
    /// Where it says so: timber's own stderr.
    says: fn(&str),
}

/// What timber says once of a key that it can't hide.
const SHORT: &str = "This key is shorter than four characters. Timber can't keep it out of its \
                     words.";

/// Unreadable naming the credential `name` of `installation`, for `said`.
fn unread(installation: &Installation, name: &str, said: String) -> SeamError {
    SeamError::unreadable(
        &SecretSpec::source(),
        format!("credential {name} of {}", Named(installation)),
        Some(said),
    )
}

/// Absent, for `not`: a job that lacks what masks the key `name` of `installation`.
/// A start tries an unreadable end again with no end, and no wait makes an older
/// action newer, so this one ends it until somebody asks
/// (a-refused-apply-starts-again-only-on-a-new-fact).
fn unmasked(installation: &Installation, name: &CredentialName, not: &str) -> SeamError {
    SeamError::absent(
        &SecretSpec::source(),
        format!(
            "way to hide the credential {name} of {} in the job's log: {not}. Then ask for the \
             deploy once more, with `timber apply {} --again` at a computer",
            Named(installation),
            installation.name
        ),
    )
}

impl SecretSpec {
    /// The reader over the sign-ins that `sign_ins` finds, running timber's
    /// own binary at `program`.
    pub fn new(program: impl Into<PathBuf>, sign_ins: SignIns) -> SecretSpec {
        SecretSpec {
            tool: Tool::new(program, SecretSpec::source()),
            sign_ins,
            masks: Masks::bound(),
            short: RefCell::default(),
            says: |line| {
                // A closed stderr takes no deploy down.
                let _ = writeln!(std::io::stderr().lock(), "{line}");
            },
        }
    }

    /// `key`, by its `name`, is in no word from now on, or is told of once where it
    /// is too short for that.
    fn keeps_out(&self, name: &str, key: &[u8]) {
        keep_out_of_words(key);
        if is_too_short_to_hide(key) && self.short.borrow_mut().insert(name.to_string()) {
            (self.says)(&format!("timber apply: {name}: {SHORT}"));
        }
    }

    /// It with `masks` in place of this job's action.
    #[cfg(test)]
    pub(crate) fn masking(self, masks: Masks) -> SecretSpec {
        SecretSpec { masks, ..self }
    }

    /// The reader of this process, over `sign_ins`.
    pub fn bound(sign_ins: SignIns) -> SecretSpec {
        // An executable that cannot be named is run by its own name, whose
        // failure is the answer.
        let program = std::env::current_exe().unwrap_or_else(|_| "timber".into());
        SecretSpec::new(program, sign_ins)
    }

    /// The host and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Host, PROFILE)
    }
}

impl Credentials for SecretSpec {
    fn read(
        &self,
        installation: &Installation,
        place: &Place,
        names: &[CredentialName],
    ) -> SeamResult<Given> {
        let unread = |name: &str, said: String| unread(installation, name, said);
        let Some(first) = names.first() else {
            return Ok(Given::none());
        };
        if self.sign_ins.in_a_job() {
            let ready = self.masks.ready();
            ready.map_err(|not| unmasked(installation, first, &not))?;
        }
        let sign_ins = self
            .sign_ins
            .of(installation, &place.sign_in)
            .map_err(|said| unread(first.as_str(), said))?;
        for (variable, sign_in) in &sign_ins {
            self.keeps_out(variable, sign_in.as_bytes());
        }
        let request = Request {
            address: place.address.clone(),
            sign_in: place.sign_in.clone(),
            in_job: self.sign_ins.in_a_job(),
            component: installation.channel.component_name().to_string(),
            installation: installation.name.to_string(),
            names: names.to_vec(),
        };
        let asked = serde_json::to_vec(&request).expect("a request is plain data");
        let set: Vec<(&str, &OsStr)> = sign_ins
            .iter()
            .map(|(variable, value)| (variable.as_str(), OsStr::from_bytes(value.as_bytes())))
            .collect();
        let args = [WORD];
        let ran = self.tool.fed(None, &args, &DROPPED, &set, &asked)?;
        if ran.code != Some(0) {
            return Err(self.tool.failed(&args, &ran));
        }
        let printed = Zeroizing::new(ran.stdout);
        let answer: Answer = serde_json::from_slice(&printed).map_err(|_| {
            // The parser's words may quote a value.
            unread(
                first.as_str(),
                "timber's own reader answered no answer of its form".into(),
            )
        })?;
        let mut values = match answer {
            Answer::Read(values) => values,
            Answer::Unread(not) => {
                return Err(unread(&not.name, format!("{}: {}", not.place, not.said)))
            }
        };
        names.iter().try_fold(Given::none(), |given, name| {
            let value = values
                .remove(name)
                .and_then(|read| Some((STANDARD.decode(&*read.value).ok()?, read.fingerprint)));
            let (value, fingerprint) = value.ok_or_else(|| {
                unread(
                    name.as_str(),
                    "timber's own reader answered no value of it".into(),
                )
            })?;
            self.keeps_out(name.as_str(), &value);
            if self.sign_ins.in_a_job() {
                let asked = self.masks.ask(&value);
                asked.map_err(|not| unread(name.as_str(), not))?;
            }
            Ok(given.with(name.clone(), Secret::new(value), fingerprint))
        })
    }

    fn job_token(
        &self,
        installation: &Installation,
        names: &[CredentialName],
    ) -> SeamResult<Given> {
        names.iter().try_fold(Given::none(), |given, name| {
            let token = match self.sign_ins.in_a_job() {
                true => std::env::var_os(name.as_str())
                    .map(|token| Secret::new(token.into_vec()))
                    .filter(|token| !blank(token.as_bytes())),
                false => None,
            };
            let token = token.ok_or_else(|| {
                let said = match self.sign_ins.in_a_job() {
                    true => format!(
                        "it is the job's own token, which GitHub gives to a job alone, and this \
                         job's variable {name} is unset or empty: timber init actions writes the \
                         workflow that sets it"
                    ),
                    false => "it is the job's own token, which GitHub gives to a job alone, and \
                              this is no job of GitHub Actions"
                        .to_string(),
                };
                unread(installation, name.as_str(), said)
            })?;
            self.keeps_out(name.as_str(), token.as_bytes());
            Ok(given.with_job_token(name.clone(), token))
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName};

    use super::*;
    use crate::credentials::mask;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};

    const TIMBER: &str = "/bin/timber-under-test";
    const TOKEN: &str = "ops_9a8b7c";
    const VAULT: &str = "onepassword://boomdrive-site-live";

    fn live() -> Installation {
        Installation {
            name: InstallationName::new("live"),
            channel: ChannelId::new(Some(ComponentName::new("site")), ChannelName::new("beta")),
            waits: false,
            settings: json!({}),
        }
    }

    fn names(names: &[&str]) -> Vec<CredentialName> {
        names
            .iter()
            .map(|name| CredentialName::of(*name).unwrap())
            .collect()
    }

    fn answering(answer: serde_json::Value) -> impl Fn(&Call) -> std::io::Result<Ran> {
        move |_| Ok(printed(0, answer.to_string().as_bytes(), b""))
    }

    fn printed(code: i32, stdout: &[u8], stderr: &[u8]) -> Ran {
        Ran {
            code: Some(code),
            status: format!("exit status: {code}"),
            stdout: stdout.to_vec(),
            stderr: stderr.to_vec(),
            facts: Default::default(),
        }
    }

    /// The reader in a job whose one sign-in is `service_account_token`.
    fn in_a_job() -> SecretSpec {
        let held = |variable: &str| {
            (variable == "TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN")
                .then(|| Secret::new(TOKEN.as_bytes().to_vec()))
        };
        SecretSpec::new(TIMBER, SignIns::Job(Box::new(held)))
            .masking(mask::answering("masked\n", |_| ()))
    }

    /// The reader on a host whose weir's store no test here may ask.
    fn on_a_host() -> SecretSpec {
        let unasked = || panic!("weir's store was asked for");
        SecretSpec::new(TIMBER, SignIns::Host(Box::new(unasked)))
    }

    fn place(address: &str, sign_in: &[&str]) -> Place {
        Place {
            address: address.into(),
            sign_in: sign_in.iter().map(ToString::to_string).collect(),
        }
    }

    /// `CLOUDFLARE_SITES` of `live`, read in a job from the vault.
    fn read_sites() -> SeamResult<Given> {
        in_a_job().read(
            &live(),
            &place(VAULT, &["service_account_token"]),
            &names(&["CLOUDFLARE_SITES"]),
        )
    }

    fn read_one(name: &str) -> serde_json::Value {
        json!({ "read": { name: {
            "value": STANDARD.encode("cf-token\n"),
            "fingerprint": "hmac-sha256:00",
        } } })
    }

    fn unreadable(answer: SeamResult<Given>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, SecretSpec::source());
                (u.what, u.said.unwrap_or_default())
            }
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    // Requirement: The sign-in reaches SecretSpec's read alone

    #[test]
    fn the_reader_sees_each_sign_in_in_its_variable_and_no_argument_holds_it() {
        let reader = StandIn::new(TIMBER, answering(read_one("CLOUDFLARE_SITES")));
        let host = [
            ("SECRETSPEC_PROVIDER", "dotenv://the-hosts"),
            ("SECRETSPEC_PROFILE", "the-hosts"),
            ("SECRETSPEC_SCOPE", "the-hosts"),
            ("SECRETSPEC_REASON", "the-hosts"),
            ("TIMBER_SIGN_IN_ANOTHER", "the-hosts"),
            ("TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN", "the-hosts"),
        ];
        let given = under_env(&host, read_sites).unwrap();
        let name = &names(&["CLOUDFLARE_SITES"])[0];
        assert_eq!(given.secret(name).unwrap().as_bytes(), b"cf-token\n");
        assert_eq!(given.fingerprints()[name].as_str(), "hmac-sha256:00");

        let call = reader.calls().remove(0);
        assert_eq!(call.args_text(), [WORD]);
        assert_eq!(
            call.var("TIMBER_SIGN_IN_SERVICE_ACCOUNT_TOKEN"),
            Some(OsStr::new(TOKEN))
        );
        for (variable, _) in &host[..5] {
            assert_eq!(call.var(variable), None, "{variable}");
        }
        let asked: serde_json::Value = serde_json::from_slice(&call.input.unwrap()).unwrap();
        assert_eq!(
            asked,
            json!({
                "address": VAULT,
                "sign_in": ["service_account_token"],
                "in_job": true,
                "component": "site",
                "installation": "live",
                "names": ["CLOUDFLARE_SITES"],
            })
        );
    }

    // Requirement: A place with no sign-in is opened by the provider's own
    // session

    #[test]
    fn a_place_with_no_sign_in_leaves_the_hosts_own_session_to_the_provider() {
        let reader = StandIn::new(TIMBER, answering(read_one("CLOUDFLARE_SITES")));
        let host = [
            ("AWS_PROFILE", "deploys"),
            ("TIMBER_SIGN_IN_ANOTHER", "the-hosts"),
        ];
        under_env(&host, || {
            let place = place("awssm://eu-west-1", &[]);
            on_a_host().read(&live(), &place, &names(&["CLOUDFLARE_SITES"]))
        })
        .unwrap();
        let call = reader.calls().remove(0);
        assert_eq!(call.var("AWS_PROFILE"), Some(OsStr::new("deploys")));
        assert_eq!(call.var("TIMBER_SIGN_IN_ANOTHER"), None);
    }

    // Requirement: A sign-in that is missing is unreadable, and nothing is
    // asked

    #[test]
    fn a_missing_sign_in_runs_no_reader_and_names_the_credential() {
        let reader = StandIn::quiet(TIMBER);
        let place = place("vault://kv/site-live", &["role_id"]);
        let asked = names(&["CLOUDFLARE_SITES", "WORKOS"]);
        let (what, said) = unreadable(in_a_job().read(&live(), &place, &asked));
        assert_eq!(
            what,
            "credential CLOUDFLARE_SITES of installation live of site"
        );
        assert!(said.contains("TIMBER_SIGN_IN_ROLE_ID"), "{said}");
        assert!(said.contains("timber init"), "{said}");
        assert!(reader.calls().is_empty(), "the reader was run");
    }

    // Requirement: A credential that cannot be read is unreadable, naming
    // it and where timber looked

    #[test]
    fn what_the_reader_could_not_read_names_it_the_installation_and_the_place() {
        let _reader = StandIn::new(
            TIMBER,
            answering(json!({ "unread": {
                "name": "CLOUDFLARE_SITES",
                "place": VAULT,
                "said": "the store holds none",
            } })),
        );
        let (what, said) = unreadable(read_sites());
        assert_eq!(
            what,
            "credential CLOUDFLARE_SITES of installation live of site"
        );
        assert_eq!(said, format!("{VAULT}: the store holds none"));
    }

    #[test]
    fn a_reader_that_fails_or_answers_another_form_is_unreadable_with_no_value() {
        let failing = StandIn::new(TIMBER, |_| Ok(printed(101, b"", b"it stopped")));
        let (what, said) = unreadable(read_sites());
        assert_eq!(
            (what, said),
            (format!("{TIMBER} {WORD}"), "it stopped".into())
        );
        drop(failing);
        for answer in ["{\"read\": {\"cf-token-9a8b7c\": 1}}", "{\"read\": {}}"] {
            let _reader = StandIn::new(TIMBER, move |_| Ok(printed(0, answer.as_bytes(), b"")));
            let (what, said) = unreadable(read_sites());
            assert!(what.contains("CLOUDFLARE_SITES"), "{what}");
            assert!(!said.contains("cf-token-9a8b7c"), "{said}");
        }
    }

    // Requirement: A job has each key masked before a program has it

    /// What a job's action was asked to mask.
    type Asked = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    /// An action that masks each line, and what it was asked for.
    fn masked() -> (Masks, Asked) {
        let asked = Asked::default();
        let kept = asked.clone();
        let masks = mask::answering("masked\n", move |line| {
            kept.lock().unwrap().push(line.to_string());
        });
        (masks, asked)
    }

    #[test]
    fn a_job_asks_for_a_mask_of_each_key_and_a_computer_for_none() {
        let two = |_: &Call| {
            let key = |value: &str| json!({ "value": STANDARD.encode(value), "fingerprint": "hmac-sha256:00" });
            let read = json!({ "A": key("made-up-a\n"), "B": key("made\nup-b") });
            Ok(printed(
                0,
                json!({ "read": read }).to_string().as_bytes(),
                b"",
            ))
        };
        let _reader = StandIn::new(TIMBER, two);
        let names = names(&["A", "B"]);
        for (reader, sign_in, lines) in [
            (
                in_a_job(),
                &["service_account_token"][..],
                &["made-up-a", "made", "up-b", "bWFkZQp1cC1i"][..],
            ),
            (on_a_host(), &[], &[]),
        ] {
            let (masks, asked) = masked();
            let reader = reader.masking(masks);
            reader
                .read(&live(), &place(VAULT, sign_in), &names)
                .unwrap();
            assert_eq!(*asked.lock().unwrap(), lines);
        }
    }

    /// With no mask no key is handed on, so no program is started with one.
    #[test]
    fn a_job_whose_action_masks_nothing_hands_on_no_key() {
        let _reader = StandIn::new(TIMBER, answering(read_one("CLOUDFLARE_SITES")));
        let given = in_a_job().masking(mask::answering("no\n", |_| ())).read(
            &live(),
            &place(VAULT, &["service_account_token"]),
            &names(&["CLOUDFLARE_SITES"]),
        );
        let (what, said) = unreadable(given);
        assert!(what.contains("CLOUDFLARE_SITES"), "{what}");
        assert!(said.contains("another answer"), "{said}");
        assert!(!said.contains("cf-token"), "{said}");
    }

    // Requirement: A key of fewer than four characters is not hidden

    thread_local! {
        static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    #[test]
    fn a_key_too_short_to_hide_is_told_of_once_by_its_name() {
        for (key, told) in [("443\n", 1), ("4430", 0)] {
            let _reader = StandIn::new(
                TIMBER,
                answering(json!({ "read": { "PORT": {
                    "value": STANDARD.encode(key),
                    "fingerprint": "hmac-sha256:00",
                } } })),
            );
            let says = |line: &str| SAID.with_borrow_mut(|said| said.push(line.to_string()));
            let reader = SecretSpec { says, ..in_a_job() };
            for _ in 0..2 {
                let place = place(VAULT, &["service_account_token"]);
                reader.read(&live(), &place, &names(&["PORT"])).unwrap();
            }
            let line = "timber apply: PORT: This key is shorter than four characters. Timber \
                        can't keep it out of its words.";
            assert_eq!(SAID.take(), vec![line; told], "{key}");
        }
    }

    // Requirement: A job whose action can mask no key reads none

    #[test]
    fn a_job_with_no_one_to_mask_a_key_reads_none() {
        let reader = StandIn::new(TIMBER, answering(read_one("CLOUDFLARE_SITES")));
        let given = in_a_job().masking(Masks::bound()).read(
            &live(),
            &place(VAULT, &["service_account_token"]),
            &names(&["CLOUDFLARE_SITES"]),
        );
        // No wait makes an older action newer, so it is absent, which no timer tries
        // again.
        let Err(SeamError::Absent(none)) = given else {
            panic!("answered {given:?}")
        };
        for part in ["CLOUDFLARE_SITES", mask::MASKS] {
            assert!(none.what.contains(part), "no {part} in {}", none.what);
        }
        assert!(reader.calls().is_empty(), "the place was read");
    }

    // Requirement: A GitHub release's credential in a job is the job's own
    // token

    #[test]
    fn a_jobs_token_is_read_from_its_variable_with_no_fingerprint() {
        let reader = StandIn::quiet(TIMBER);
        let asked = names(&["TIMBER_RELEASES"]);
        let (masks, masked) = masked();
        let given = under_env(&[("TIMBER_RELEASES", "ghs_1")], || {
            let reader = in_a_job().masking(masks);
            reader.job_token(&live(), &asked)
        })
        .unwrap();
        assert!(
            masked.lock().unwrap().is_empty(),
            "GitHub masks it by itself"
        );
        assert_eq!(given.secret(&asked[0]).unwrap().as_bytes(), b"ghs_1");
        assert!(given.fingerprints().is_empty());
        assert!(reader.calls().is_empty(), "the reader was run");
    }

    #[test]
    fn a_blank_token_and_one_outside_a_job_name_the_credential() {
        let asked = names(&["TIMBER_RELEASES"]);
        for (reader, token) in [(in_a_job(), " "), (on_a_host(), "ghp_a_persons")] {
            let answer = under_env(&[("TIMBER_RELEASES", token)], || {
                reader.job_token(&live(), &asked)
            });
            let (what, said) = unreadable(answer);
            assert!(what.contains("TIMBER_RELEASES"), "{what}");
            assert!(said.contains("GitHub gives to a job alone"), "{said}");
            assert!(!said.contains("ghp_a_persons"), "{said}");
        }
    }
}
