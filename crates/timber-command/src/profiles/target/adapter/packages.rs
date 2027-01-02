//! The packages of the program an adapter runs, installed before any of
//! its runs, for each definition that names `packages`: an Alchemy
//! program's and a site's alike, from the program's own lockfile, exactly
//! as locked, with no install script of any package run
//! (timber-ships-an-adapter-for-each-place-a-site-is-served,
//! timbers-alchemy-adapter-reads-the-stacks-output).
//!
//! timber finds the lockfile itself: `bun install --frozen-lockfile` where
//! there is none exits zero and installs whatever version it finds. The
//! lockfile is in the program's folder, or in a folder above it inside the
//! checkout whose lockfile holds that folder as a workspace, and the
//! install runs where the lockfile is, so the one timber found is the one
//! it reads.
//!
//! The installer runs before any credential is held for the operation's runs
//! ([`begin_installed`](super::runs::Runs::begin_installed)).
//! It is handed no credential of the installation, neither in
//! the variable that the definition's runs read it in nor under its own
//! name, and nothing of the version. Of the host's variables it sees what a run
//! sees, so a private registry's token is named in the installation's `pass_env`
//! (an-agent-never-holds-a-key-and-a-tool-holds-one-for-one-run). Its
//! failure answers in its own last lines, with each secret that timber
//! knows of hidden.

use std::ffi::OsStr;
use std::io;
use std::path::{Component, Path, PathBuf};

use timber_seams::{Ended, SeamError, SeamResult, Tried, Why};

use super::runs::Operation;
use super::table::Named;
use crate::credentials::file;
use crate::credentials::sign_in::trimmed;
use crate::profiles::run::Ran;

/// What installs a program's packages, as a definition's `packages` names
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installer {
    Bun,
}

impl Installer {
    /// The installer `name` names, where timber knows one of that name.
    pub fn named(name: &str) -> Option<Installer> {
        match name {
            "bun" => Some(Installer::Bun),
            _ => None,
        }
    }
}

/// The arguments of bun's install: as locked, and no script.
const INSTALL: [&str; 3] = ["install", "--frozen-lockfile", "--ignore-scripts"];

/// bun's lockfile, and the binary one of older versions of bun, which it
/// still reads.
const LOCKFILE: &str = "bun.lock";
const BINARY: &str = "bun.lockb";

/// What bun says of a lockfile that does not fit `package.json`.
const MISFIT: &str = "lockfile is frozen";

/// How many of the installer's last lines an answer carries.
const LINES: usize = 20;

/// What stands in an answer for a secret.
const HIDDEN: &str = "[hidden]";

/// The ends of the names of variables that hold a secret, such as a
/// registry's token, which the installer may read.
const SECRETS: [&str; 8] = [
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "KEY",
    "CREDENTIAL",
    "CREDENTIALS",
    "AUTH",
];

/// The shortest value of such a variable that is hidden: a shorter one,
/// such as `1`, is no secret, and would hide the words around it.
const SHORTEST: usize = 6;

impl Operation<'_> {
    /// The packages of the program installed, where the definition names
    /// `packages`; nothing otherwise. Refused, saying what to do, where no
    /// lockfile fixes them or the lockfile does not fit the program's list;
    /// unreadable in the installer's last lines where it fails otherwise.
    pub(super) fn install(&self) -> SeamResult<()> {
        let runs = self.runs;
        let Some(Installer::Bun) = runs.definition.packages else {
            return Ok(());
        };
        let values = self.values(None);
        let folder = normal(&self.folder(&values)?);
        let checkout = normal(&runs.checkout);
        let refused = |said: String| SeamError::refused(runs.source, Why::Said, Some(said));
        let locked = locked(&checkout, &folder).map_err(|(lockfile, e)| {
            SeamError::unreadable(
                runs.source,
                format!("the lockfile {}", lockfile.display()),
                Some(e.to_string()),
            )
        })?;
        // By its place in the repository, since the version's own worktree is gone
        // once the person reads this.
        let shown = |at: &Path| match at.strip_prefix(&checkout) {
            Ok(within) if within.as_os_str().is_empty() => "the repository's root".to_string(),
            Ok(within) => format!("the repository's {}", within.display()),
            Err(_) => at.display().to_string(),
        };
        let Some(locked) = locked else {
            return Err(refused(format!(
                "no {LOCKFILE} fixes the packages of the program in {}, which the {} adapter \
                 installs as they are locked and never otherwise: run bun install there, commit \
                 the {LOCKFILE} that it writes, and publish a version of that commit",
                shown(&folder),
                runs.definition.name,
            )));
        };

        let (mut drop, mut set) = self.environment(&values, None);
        let credentials = &runs.table.credentials;
        set.retain(|(variable, _)| !credentials.contains_key(variable));
        drop.extend(credentials.keys().map(String::as_str));
        let set: Vec<(&str, &OsStr)> = set
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_os_str()))
            .collect();
        let tool = self.tool("bun");
        let ran = tool.ran(Some(&locked), &INSTALL, &drop, &set);
        let ran = ran.map_err(|not| not.tried(Tried::Install))?;
        if ran.code == Some(0) {
            return Ok(());
        }
        let said = last_words(&ran, &self.secrets()?);
        if String::from_utf8_lossy(&ran.stderr).contains(MISFIT) {
            return Err(refused(format!(
                "the lockfile in {} does not fit the packages that package.json names: run bun \
                 install there, commit the lockfile that it writes, and publish a version of that \
                 commit; bun said: {said}",
                shown(&locked)
            )));
        }
        Err(tool
            .unreadable(&INSTALL, said)
            .ended(ran.code.map(Ended::Code))
            .tried(Tried::Install))
    }

    /// Each secret that timber knows of, the longest first, so one that
    /// holds another is hidden whole: the installation's credentials, and
    /// each variable of the host's whose name says that it holds one.
    fn secrets(&self) -> SeamResult<Vec<String>> {
        let runs = self.runs;
        let mut secrets = Vec::new();
        for name in runs.table.credentials.values() {
            let named = Named(runs.installation);
            let secret = file::secret(runs.given, name, &named, runs.source)?;
            let text = trimmed(secret.as_bytes());
            secrets.push(String::from_utf8_lossy(text.as_bytes()).into_owned());
        }
        secrets.retain(|secret| !secret.is_empty());
        secrets.extend(
            std::env::vars_os()
                .filter(|(name, _)| {
                    let name = name.to_string_lossy().to_uppercase();
                    SECRETS.iter().any(|end| name.ends_with(end))
                })
                .map(|(_, value)| value.to_string_lossy().trim().to_string())
                .filter(|value| value.len() >= SHORTEST),
        );
        secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
        Ok(secrets)
    }
}

/// `path` with no `.` and no `..`, by its text alone.
pub(super) fn normal(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                normal.pop();
            }
            part => normal.push(part),
        }
    }
    normal
}

/// The folder whose lockfile fixes the packages of the program in
/// `folder`: `folder`, or the nearest above it, up to `checkout`, whose
/// lockfile holds `folder` as a workspace; none where there is none. A
/// lockfile that cannot be read is the error, with its path.
fn locked(checkout: &Path, folder: &Path) -> Result<Option<PathBuf>, (PathBuf, io::Error)> {
    if folder.join(LOCKFILE).is_file() || folder.join(BINARY).is_file() {
        return Ok(Some(folder.to_path_buf()));
    }
    let above = folder.ancestors().skip(1);
    for at in above.take_while(|at| at.starts_with(checkout)) {
        let lockfile = at.join(LOCKFILE);
        if !lockfile.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(&lockfile).map_err(|e| (lockfile, e))?;
        let workspace = folder.strip_prefix(at).expect("a folder above holds it");
        if holds(&text, &workspace.to_string_lossy()) {
            return Ok(Some(at.to_path_buf()));
        }
    }
    Ok(None)
}

/// Whether the text of a `bun.lock` holds the workspace at `path`. bun
/// writes each workspace as a line of its own, its path a key of an object,
/// as it writes no package, whose value is a list.
fn holds(lockfile: &str, path: &str) -> bool {
    let key = format!("{}: {{", serde_json::Value::from(path));
    lockfile
        .lines()
        .any(|line| line.trim_start().starts_with(&key))
}

/// The last lines `ran` printed on its standard error, with each of
/// `secrets` and what signs in to an address hidden; its exit where it
/// printed nothing.
fn last_words(ran: &Ran, secrets: &[String]) -> String {
    let mut said = String::from_utf8_lossy(&ran.stderr).into_owned();
    for secret in secrets {
        said = said.replace(secret.as_str(), HIDDEN);
    }
    let lines: Vec<String> = said
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .map(unsigned)
        .collect();
    if lines.is_empty() {
        return ran.status.clone();
    }
    lines[lines.len().saturating_sub(LINES)..].join("\n")
}

/// `line` with the user and the password of each address in it hidden:
/// `https://[hidden]@registry.example.com/`.
fn unsigned(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("://") {
        let (before, after) = rest.split_at(at + 3);
        out.push_str(before);
        let end = after
            .find(|c: char| c.is_whitespace() || "/?#\"'`<>".contains(c))
            .unwrap_or(after.len());
        rest = match after[..end].rfind('@') {
            Some(sign) => {
                out.push_str(HIDDEN);
                &after[sign..]
            }
            None => after,
        };
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;
    use timber_fakes::FakeStore;
    use timber_seams::{
        ChannelId, ChannelName, ComponentName, Given, Installation, InstallationName,
        RepositoryName, Target,
    };

    use super::super::tests::{git_at, in_a_tree_of_its_own, publish, refused};
    use super::super::{definition, Adapter};
    use super::*;
    use crate::credentials::file::stand_in::given;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call};
    use crate::profiles::target::one_store;

    const TOKEN: &str = "cf-token-1a2b3c";

    /// A definition that installs packages, applies and reads.
    const TOOL: &str = "at_revision = true\nfolder = \"{{folder}}\"\npackages = \"bun\"\n\
                        credentials = \"value\"\n\
                        env = { TOOL_HOME = \"{{scratch}}\", TOOL_VERSION = \"{{version}}\" }\n\
                        apply = [[\"tool\", \"deploy\"]]\n\
                        [settings]\nfolder = { default = \".\" }\n\
                        [read]\nrun = [[\"tool\", \"read\"]]\nindex = \"/index\"\nat = \"/at\"\n";

    /// A checkout holding each of `files`.
    fn checkout(files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (file, text) in files {
            let file = dir.path().join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        dir
    }

    fn installation(folder: &str) -> Installation {
        Installation {
            name: InstallationName::new("production"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("stable")),
            waits: false,
            settings: json!({
                "folder": folder,
                "pass_env": ["ACME_NPM_TOKEN"],
                "credentials": { "CLOUDFLARE_API_TOKEN": "CF_PRODUCTION" },
            }),
        }
    }

    /// What an apply of the program in `folder` of `checkout` answers.
    fn apply(checkout: &TempDir, folder: &str) -> SeamResult<()> {
        apply_given(checkout, folder, &holding())
    }

    /// The installation's one key.
    fn holding() -> Given {
        given(&[("CF_PRODUCTION", &format!("{TOKEN}\n"))])
    }

    fn apply_given(checkout: &TempDir, folder: &str, given: &Given) -> SeamResult<()> {
        apply_asking(checkout, folder, given, false)
    }

    /// The same, where `person` says whether one is there to ask.
    fn apply_asking(
        checkout: &TempDir,
        folder: &str,
        given: &Given,
        person: bool,
    ) -> SeamResult<()> {
        let store = FakeStore::new();
        let _git = git_at("r2", "");
        let target = Adapter::new(
            definition::read(&toml::from_str(TOOL).unwrap(), "tool", "a test").unwrap(),
            checkout.path(),
            Ok(RepositoryName {
                owner: "acme".into(),
                name: "web".into(),
            }),
            one_store(store.clone()),
        );
        let version = publish(&store, Some("r2"), &[], &[]);
        target.asks(person);
        target.apply(&installation(folder), &version, given)
    }

    /// A stand-in `bun` that fails, saying `said`.
    fn failing(said: impl Into<String>) -> StandIn {
        let said = said.into();
        StandIn::new("bun", move |_: &Call| Ok(Ran::exited(1, "", said.as_str())))
    }

    fn unread(answer: SeamResult<()>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            other => panic!("answered {other:?}, not unreadable"),
        }
    }

    #[test]
    fn the_installer_is_handed_no_key_and_nothing_of_the_version() {
        let bun = StandIn::quiet("bun");
        let tool = StandIn::quiet("tool");
        let checkout = checkout(&[("app/bun.lock", "{}")]);
        let host = [
            ("CLOUDFLARE_API_TOKEN", "the host's token"),
            ("CF_PRODUCTION", TOKEN),
            ("TIMBER_INDEX", "a host's own"),
            ("ACME_NPM_TOKEN", "npm_9f8e7d"),
            ("ACME_OTHER", "the host's"),
        ];
        under_env(&host, || apply(&checkout, "app")).unwrap();
        let [install] = bun.calls().try_into().unwrap();
        assert_eq!(install.args_text(), INSTALL);
        in_a_tree_of_its_own(install.dir.as_deref(), "app");
        for (name, value) in &install.env {
            assert_ne!(value, TOKEN, "{name:?} holds the key");
        }
        for variable in [
            "CLOUDFLARE_API_TOKEN",
            "CF_PRODUCTION",
            "TIMBER_INDEX",
            "TIMBER_VERSION",
            "TOOL_VERSION",
            "ACME_OTHER",
        ] {
            assert_eq!(install.var(variable), None, "the installer saw {variable}");
        }
        assert!(install.var("TOOL_HOME").is_some());
        assert!(
            install.var("ACME_NPM_TOKEN").is_some(),
            "its registry's token"
        );
        assert_eq!(
            tool.calls()[0].var("CLOUDFLARE_API_TOKEN"),
            Some(OsStr::new(TOKEN))
        );
    }

    /// A credential that cannot be held for the runs stops the apply, and by then
    /// the packages are installed: the installer ran while none was held.
    #[test]
    fn the_packages_are_installed_before_a_credential_is_held() {
        let bun = StandIn::quiet("bun");
        let tool = StandIn::quiet("tool");
        let checkout = checkout(&[("bun.lock", "{}")]);
        apply_given(&checkout, ".", &Given::none()).unwrap_err();
        assert_eq!(bun.calls().len(), 1);
        assert!(tool.calls().is_empty());
    }

    #[test]
    fn an_install_that_fails_says_that_it_could_not_install() {
        let _bun = failing("no such package");
        let checkout = checkout(&[("bun.lock", "{}")]);
        let not = apply(&checkout, ".").unwrap_err().to_string();
        assert!(not.contains("could not install packages with bun"), "{not}");
        assert!(not.contains("no such package"), "{not}");
    }

    #[test]
    fn the_installer_never_has_the_terminal() {
        let bun = StandIn::quiet("bun");
        let tool = StandIn::quiet("tool");
        let checkout = checkout(&[("bun.lock", "{}")]);
        apply_asking(&checkout, ".", &holding(), true).unwrap();
        assert!(!bun.calls()[0].terminal);
        assert!(tool.calls()[0].terminal);
    }

    #[test]
    fn a_program_with_no_lockfile_is_refused_and_nothing_runs() {
        let bun = StandIn::quiet("bun");
        let tool = StandIn::quiet("tool");
        // A lockfile above that holds another workspace, and a package of
        // the folder's name, fixes nothing of the program's.
        let above =
            "{\n  \"workspaces\": {\n    \"other\": {\n    },\n  },\n  \"packages\": {\n    \
                     \"app\": [\"app@1.0.0\", \"\", {}, \"sha512-x\"],\n  }\n}\n";
        for files in [
            &[("app/package.json", "{}")][..],
            &[("app/package.json", "{}"), ("bun.lock", above)][..],
        ] {
            let checkout = checkout(files);
            let said = refused(apply(&checkout, "app"));
            for words in [
                "no bun.lock",
                "in the repository's app,",
                "run bun install",
                "commit",
            ] {
                assert!(said.contains(words), "no {words:?} in {said}");
            }
        }
        assert!(bun.calls().is_empty() && tool.calls().is_empty());
    }

    #[test]
    fn a_workspaces_packages_are_installed_where_its_lockfile_is() {
        let bun = StandIn::quiet("bun");
        let _tool = StandIn::quiet("tool");
        let lockfile =
            "{\n  \"workspaces\": {\n    \"\": {\n      \"name\": \"root\",\n    },\n    \
                        \"workers/app\": {\n      \"name\": \"app\",\n    },\n  },\n}\n";
        let checkout = checkout(&[("bun.lock", lockfile), ("workers/app/package.json", "{}")]);
        apply(&checkout, "./workers/../workers/app").unwrap();
        in_a_tree_of_its_own(bun.calls()[0].dir.as_deref(), ".");
    }

    #[test]
    fn a_lockfile_that_does_not_fit_is_refused_saying_what_to_do() {
        let _bun = failing(
            "error: lockfile had changes, but lockfile is frozen\n\
             note: dependencies in package.json changed since bun.lock was saved: d2 was added\n",
        );
        let tool = StandIn::quiet("tool");
        let checkout = checkout(&[("bun.lock", "{}")]);
        let said = refused(apply(&checkout, "."));
        for words in ["does not fit", "run bun install", "commit", "d2 was added"] {
            assert!(said.contains(words), "no {words:?} in {said}");
        }
        assert!(tool.calls().is_empty());
    }

    #[test]
    fn a_failed_install_applies_nothing_and_says_its_last_lines() {
        let printed: String = (1..=30).map(|n| format!("line {n}\n\n")).collect();
        let _bun = failing(printed);
        let tool = StandIn::quiet("tool");
        let (what, said) = unread(apply(&checkout(&[("bun.lock", "{}")]), "."));
        assert_eq!(what, "bun install --frozen-lockfile --ignore-scripts");
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), LINES + 1);
        assert!(lines[LINES].contains("pass_env"), "{said}");
        assert_eq!((lines[0], lines[LINES - 1]), ("line 11", "line 30"));
        assert!(tool.calls().is_empty());
    }

    #[test]
    fn no_secret_is_in_the_answer_of_a_failed_install() {
        let _bun = failing(format!(
            "error: GET https://ci:pa55@npm.example.com/a - 401, npm_9f8e7d\n\
             at https://npm.example.com/a@1.0.0 with {TOKEN}\n"
        ));
        let _tool = StandIn::quiet("tool");
        let checkout = checkout(&[("bun.lock", "{}")]);
        let host = [("ACME_NPM_TOKEN", "npm_9f8e7d")];
        let (_, said) = unread(under_env(&host, || apply(&checkout, ".")));
        let (buns, _) = said.rsplit_once('\n').unwrap();
        assert_eq!(
            buns,
            "error: GET https://[hidden]@npm.example.com/a - 401, [hidden]\n\
             at https://npm.example.com/a@1.0.0 with [hidden]"
        );
    }
}
