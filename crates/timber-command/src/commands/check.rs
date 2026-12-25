//! `timber check`: a checkout read before a merge, and refused for each
//! part of its `.config/timber.toml` that an apply would refuse, by the one
//! reading that apply runs at the landed head ([`timber_core::reading`]),
//! and then for each rule of a release that it breaks and that timber owns
//! (each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it).
//! A gate runs it from a task that the repository writes, with a timber
//! that the repository pins
//! (a-plugins-check-is-a-program-that-its-project-pins-and-runs).
//!
//! It reads the working tree that holds the folder it runs in, committed
//! or not: `.config/timber.toml` and each root's file it names,
//! `.config/sluice.toml` by sluice's own reader ([`gates`]), and, of
//! `.github/workflows/`, `timber.yml`, `sluice.yml` and each workflow that
//! a signer of the policy names ([`workflows`]). With `--strict-workflows`
//! it reads every workflow there, and holds the others to the rules on
//! their steps, which bind only a repository that asks for them. It reads
//! nothing else: no bindings file, no key, no credential, no store and no network,
//! and it runs no program. An installation that reads a key where the
//! policy holds no `[secrets]` is refused, whatever runs it; but the
//! address that `timber init` kept is on GitHub or on the machine that
//! applies the installation, so a pass says nothing of whether the policy's
//! address is that one, which each apply asks
//! (a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42). So it is bound to nothing, and governs nothing:
//! a publish, a move and an apply read the policy at a landed revision
//! (the-policy-is-read-from-a-landed-revision). The targets that read each
//! installation's settings are the repository's definitions and timber's
//! own adapters, bound over no store; an adapter that only a host defines
//! is absent, since a check that a gate requires fails what it cannot
//! judge (a-gate-check-fails-what-it-cannot-read).
//!
//! The rules are this command's alone ([`release`]): an apply judges none.
//! Three rules that the claim gives to timber are not held here, and a pass
//! says nothing of them: that the task `[build.outputs]` names is a task of
//! the runner, and that a component's paths hold every file its outputs,
//! its flake and its plugins are built from, which both wait on a reader of
//! the runner's tasks in a library of sluice's; and that the command for
//! the end of each run is `timber push --left`, which waits on sluice's
//! setting for it.

mod gates;
mod release;
mod scripts;
mod workflows;

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{
    answer_json, reading, written_from, History, ReadInstallation, Targets, WORKFLOW,
};
use timber_seams::{
    Branch, ComponentName, InstallationName, RequiredClaim, Seam, SeamError, SeamResult, Source,
    TargetProfile, Why,
};

use crate::profiles::policy::file::{InCheckout, PolicyFile, POLICY_FILE};
use crate::{bindings, render};
use release::{Broken, Parts};

/// The branch whose workflow `timber.yml` is, the one that `timber init
/// actions` takes where it is given none.
const MAIN: &str = "main";

#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
    /// Read every workflow of the checkout, and refuse each step outside
    /// timber.yml that publishes, deploys, builds a site or runs a check,
    /// and each step that installs Nix. It is for a repository that does
    /// all of these through its tools' own actions. Without it, timber.yml,
    /// sluice.yml and each workflow that a signer of the policy names are
    /// read, and no other.
    #[arg(long)]
    pub strict_workflows: bool,
}

/// An installation of a policy that reads: its component where it is
/// one's, its name, and the adapter its target names, none where it names
/// no target and nothing applies it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckedInstallation {
    pub component: Option<ComponentName>,
    pub installation: InstallationName,
    pub adapter: Option<TargetProfile>,
}

impl CheckedInstallation {
    fn of(read: ReadInstallation<'_>) -> CheckedInstallation {
        CheckedInstallation {
            component: read.declared.channel.component,
            installation: read.declared.name,
            adapter: read.declared.target.map(|table| table.profile),
        }
    }
}

/// One refusal of the check: a part of `file` that is not an answer, the
/// policy's as an apply says it, or a rule of a release that is broken.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Refusal {
    Unread { file: String, not: SeamError },
    Broken(Broken),
}

impl Refusal {
    /// `not`, a refusal of the policy file.
    fn of_policy(not: SeamError) -> Refusal {
        Refusal::Unread {
            file: POLICY_FILE.into(),
            not,
        }
    }

    fn code(&self) -> i32 {
        match self {
            Refusal::Unread { not, .. } => render::code(not),
            Refusal::Broken(_) => render::REFUSED,
        }
    }

    /// The refusal in the one form every command prints an answer that is
    /// not one; a broken rule's with the rule's words as its message, and
    /// its file, its entry and its claim among its members.
    fn document(&self) -> Value {
        match self {
            Refusal::Unread { not, .. } => answer_json::<()>(&Err(not.clone())),
            Refusal::Broken(broken) => {
                let source = Source::new(Seam::Host, "checkout");
                let refused = SeamError::refused(&source, Why::Said, Some(broken.words.clone()));
                let mut value = answer_json::<()>(&Err(refused));
                let error = &mut value["error"];
                error["message"] = json!(broken.words);
                error["file"] = json!(broken.file);
                error["entry"] = json!(broken.entry);
                error["claim"] = json!(broken.claim);
                value
            }
        }
    }
}

/// Each refusal once, in the order found.
#[derive(Default)]
struct Refusals(Vec<Refusal>);

impl Refusals {
    fn push(&mut self, refusal: Refusal) {
        if !self.0.contains(&refusal) {
            self.0.push(refusal);
        }
    }

    /// What `answer` answers, or none, the refusal of `file` kept.
    fn or<T>(&mut self, file: &str, answer: SeamResult<T>) -> Option<T> {
        answer
            .map_err(|not| {
                self.push(Refusal::Unread {
                    file: file.into(),
                    not,
                })
            })
            .ok()
    }

    fn broken(&mut self, found: impl IntoIterator<Item = Broken>) {
        for broken in found {
            self.push(Refusal::Broken(broken));
        }
    }
}

/// Each installation of the policy, or every refusal of the checkout.
type Checked = Result<Vec<CheckedInstallation>, Vec<Refusal>>;

/// `timber check` in the folder `at`: exit 0 where nothing is refused, and
/// otherwise the exit of the worst of its refusals.
pub fn run(args: &CheckArgs, at: &Path, out: &mut dyn Write) -> i32 {
    let checked = check(at, args.strict_workflows);
    let _ = if args.json {
        render::document(out, &document(&checked))
    } else {
        text(out, &checked)
    };
    match &checked {
        Ok(_) => render::OK,
        Err(refused) => render::worst(refused.iter().map(Refusal::code)),
    }
}

/// The checkout that holds `at` judged whole: the reading's refusals
/// first, and then the rules'. A checkout with no policy is absent, and
/// nothing else of it is judged, since it is no repository of timber's.
/// `strict` holds the other workflows to their rules too.
fn check(at: &Path, strict: bool) -> Checked {
    let one = |not: SeamError| vec![Refusal::of_policy(not)];
    let root = History::working_tree_of(at).map_err(one)?;
    let (bound, adapters) = bindings::targets_over_nothing(&root).map_err(one)?;
    let targets = Targets {
        bound: &bound,
        adapters: &adapters,
    };
    let mut refused = Refusals::default();
    let policy = match PolicyFile::new(&root).read_in(&root) {
        Err(not @ SeamError::Absent(_)) => return Err(one(not)),
        read => refused.or(POLICY_FILE, read),
    };
    let mut installations = Vec::new();
    // Each key that timber does not know, which the parts below are read
    // without, so one such key hides nothing else that is wrong
    // (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
    PolicyFile::new(&root)
        .unknown_in(&root)
        .into_iter()
        .for_each(|not| refused.push(Refusal::of_policy(not)));
    if let Some(policy) = &policy {
        match reading(policy.stated.clone(), targets, None) {
            Ok(read) => {
                installations = read
                    .installations
                    .into_iter()
                    .map(CheckedInstallation::of)
                    .collect();
            }
            Err(nots) => nots
                .into_iter()
                .for_each(|not| refused.push(Refusal::of_policy(not))),
        }
        // What an apply does not ask, and a rule below rests on.
        refused.or(POLICY_FILE, policy.patterns.clone());
        refused.or(POLICY_FILE, policy.signers.clone());
        // What another command asks of the policy in force, which would
        // refuse it once it has landed.
        for not in &policy.beside {
            refused.push(Refusal::of_policy(not.clone()));
        }
    }
    rules(&root, policy.as_ref(), targets, strict, &mut refused);
    if refused.0.is_empty() {
        Ok(installations)
    } else {
        Err(refused.0)
    }
}

/// Each rule of a release that the checkout at `root` breaks, and each
/// file beside its policy that cannot be read, those on its other workflows
/// only where `strict`. A rule that rests on a part of `policy` that was
/// refused is passed over, since that refusal stands.
fn rules(
    root: &Path,
    policy: Option<&InCheckout>,
    targets: Targets<'_>,
    strict: bool,
    refused: &mut Refusals,
) {
    let gates = gates::read_in(root);
    let files = if strict {
        refused.or(workflows::WORKFLOWS, workflows::read_in(root))
    } else {
        let signers = policy.and_then(|p| p.signers.as_deref().ok());
        Some(workflows::read_named(root, signers.unwrap_or_default()))
    };
    if let Some(files) = files {
        for file in &files {
            refused.or(&file.path, file.holds.clone());
        }
        if let Some(policy) = policy {
            timber_yml(&files, policy, targets, refused);
        }
        if strict {
            let gates = gates.as_ref().ok().and_then(Option::as_ref);
            let command = gates.and_then(|gates| gates.command.as_deref());
            refused.broken(workflows::steps(&files, command));
        }
    }
    let gates = refused.or(gates::SLUICE_FILE, gates).flatten();
    let claims: Option<&[RequiredClaim]> = policy.and_then(|p| match &p.stated.acceptance {
        Ok(required) => Some(required.claims()),
        Err(SeamError::Absent(_)) => Some(&[]),
        Err(_) => None,
    });
    refused.broken(release::broken(Parts {
        declarations: policy.and_then(|p| p.stated.declarations.as_ref().ok()),
        claims,
        signers: policy.and_then(|p| p.signers.as_deref().ok()),
        gates: gates.as_ref(),
    }));
}

/// `timber.yml` among `files` held to what timber writes from `policy`, or,
/// where the checkout holds none, refused where the policy needs it.
fn timber_yml(
    files: &[workflows::Workflow],
    policy: &InCheckout,
    targets: Targets<'_>,
    refused: &mut Refusals,
) {
    let stated = &policy.stated;
    let Some(file) = files.iter().find(|file| file.path == WORKFLOW) else {
        let installations = stated.installations.as_deref().unwrap_or_default();
        let signers = policy.signers.as_deref().unwrap_or_default();
        refused.broken(workflows::missing(installations, signers));
        return;
    };
    let (Ok(holds), Ok(patterns), Ok(installations), Ok(action), Ok(secrets)) = (
        &file.holds,
        &policy.patterns,
        &stated.installations,
        &stated.action,
        &stated.secrets,
    ) else {
        return;
    };
    // What the reading did not refuse of the installations, such as two
    // applied in CI under one name, is refused here in timber's own words.
    let written = written_from(
        &Branch::new(MAIN),
        patterns.clone(),
        installations.clone(),
        targets,
        action.as_ref(),
        secrets.as_ref(),
    );
    if let Some(written) = refused.or(POLICY_FILE, written) {
        refused.broken(workflows::timber_yml(holds, &written.text));
    }
}

/// `not` in one refusal's words, which follow the name of `file`: what the
/// reader said of the file; for a target, what could not be read and what
/// its adapter said; and for a part that is not there, what lacks it.
fn words(file: &str, not: &SeamError) -> String {
    match not {
        SeamError::Unreadable(u) => match &u.said {
            Some(said) if u.what == file => said.clone(),
            Some(said) => format!("{}: {said}", u.what),
            None => not.to_string(),
        },
        SeamError::Absent(_) | SeamError::Refused(_) => not.to_string(),
    }
}

/// Each refusal, the file and why; or, of a checkout with none, each
/// installation with its adapter.
fn text(out: &mut dyn Write, checked: &Checked) -> io::Result<()> {
    match checked {
        Err(refused) => {
            for refusal in refused {
                match refusal {
                    Refusal::Unread { file, not } => {
                        writeln!(out, "{file}: {}", words(file, not).trim_end())?
                    }
                    Refusal::Broken(broken) => writeln!(out, "{broken}")?,
                }
            }
        }
        Ok(installations) => {
            writeln!(out, "{POLICY_FILE} reads, and nothing in it is refused")?;
            for checked in installations {
                let named = match &checked.component {
                    Some(component) => format!("{} of {component}", checked.installation),
                    None => checked.installation.to_string(),
                };
                match &checked.adapter {
                    Some(adapter) => writeln!(out, "  {named}: {adapter}")?,
                    None => writeln!(out, "  {named}: no target, and nothing applies it")?,
                }
            }
        }
    }
    Ok(())
}

/// The answer as one document: `refusals`, each in the one form every
/// command prints an answer that is not one, and `installations`, those of
/// a checkout with no refusal.
fn document(checked: &Checked) -> Value {
    let (installations, refused): (&[CheckedInstallation], &[Refusal]) = match checked {
        Ok(installations) => (installations, &[]),
        Err(refused) => (&[], refused),
    };
    let refusals: Vec<Value> = refused.iter().map(Refusal::document).collect();
    json!({ "refusals": refusals, "installations": installations })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use clap::Parser;
    use tempfile::TempDir;
    use timber_fakes::{FakeSigner, Fakes, TargetOp};
    use timber_seams::{
        Artifact, ArtifactMeta, Asker, Audience, Cause, ChannelId, ChannelName, Claim, ClaimKind,
        Digest, DriveStore, Ecosystem, EcosystemName, IndexMeta, Manifest, Moved, Promotion,
        Revision, Satisfied, Signer, SignerId, Store, Version,
    };
    use timber_verify::policy::{Givens, Parsed, ReadFrom};

    use super::*;
    use crate::{Binding, Cli};

    /// A scratch repository, its policy file written and committed on
    /// `main`, and in its working tree the `timber.yml` that timber writes
    /// from the policy.
    struct Scratch {
        dir: TempDir,
        head: Revision,
    }

    /// One component `web`, which declares what every policy here does,
    /// its one output packed as a file by the task `web:dist`.
    const WEB: &str = "\
[[component]]
name = \"web\"
outputs = [\"web.tar.gz\"]
paths = [\"site/**\"]
prefix = \"web-v\"
projections = { \"web.tar.gz\" = \"file\" }

[build.outputs.\"web.tar.gz\"]
task = \"web:dist\"

";

    /// A gate for main and for each bolt that requires `web:dist`, as
    /// `.config/sluice.toml` holds them.
    const GATES: &str = "\
[branches.\"bolt/*\"]
required = [\"web:dist\"]

[branches.main]
required = [\"web:dist\"]
";

    /// What the acceptance of a repository with [`GATES`] requires, and who
    /// signs it.
    const ACCEPTS: &str = "\
[signers.main]
workflow = \"https://github.com/acme/web/.github/workflows/timber.yml\"
kinds = [\"provenance\", \"promotion\"]

[signers.sluice]
ssh = \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv sluice@laptop\"
kinds = [\"verdict\"]

[acceptance]
require = [
  { kind = \"provenance\", signers = [\"main\"] },
  { kind = \"verdict\", check = \"web:dist\", signers = [\"sluice\"] },
]

";

    const STRICT: &str = "--strict-workflows";

    const CI: &str = "on: push\njobs:\n  test:\n    steps:\n      - run: npm test\n";

    const PAGES: &str = "\
on: push
jobs:
  deploy:
    steps:
      - uses: actions/deploy-pages@v4
";

    impl Scratch {
        /// `policy` after [`WEB`], committed.
        fn of(policy: &str) -> Scratch {
            let dir = TempDir::new().unwrap();
            let mut init = git2::RepositoryInitOptions::new();
            init.initial_head("main");
            let repo = git2::Repository::init_opts(dir.path(), &init).unwrap();
            write(dir.path(), &format!("{WEB}{policy}"));
            let mut index = repo.index().unwrap();
            index.add_path(Path::new(POLICY_FILE)).unwrap();
            let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
            let author = git2::Signature::now("timber", "timber@example.com").unwrap();
            let head = repo
                .commit(Some("HEAD"), &author, &author, "feat: web\n", &tree, &[])
                .unwrap();
            let scratch = Scratch {
                head: Revision::new(head.to_string()),
                dir,
            };
            scratch.write_workflow();
            scratch
        }

        /// The working tree's files at `paths` committed on `main`, its new
        /// head.
        fn land(&mut self, paths: &[&str]) {
            let repo = git2::Repository::open(self.dir.path()).unwrap();
            let mut index = repo.index().unwrap();
            for path in paths {
                index.add_path(Path::new(path)).unwrap();
            }
            let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
            let author = git2::Signature::now("timber", "timber@example.com").unwrap();
            let parent = repo.head().unwrap().peel_to_commit().unwrap();
            let head = repo
                .commit(
                    Some("HEAD"),
                    &author,
                    &author,
                    "feat: gates\n",
                    &tree,
                    &[&parent],
                )
                .unwrap();
            self.head = Revision::new(head.to_string());
        }

        /// A file of the working tree, committed or not.
        fn put(&self, path: &str, text: &str) {
            let path = self.dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        /// `timber.yml` as timber writes it from the policy, where the
        /// policy gives what it is made from.
        fn write_workflow(&self) {
            let at = self.dir.path();
            let (bound, adapters) = bindings::targets_over_nothing(at).unwrap();
            let targets = Targets {
                bound: &bound,
                adapters: &adapters,
            };
            let Ok(policy) = PolicyFile::new(at).read_in(at) else {
                return;
            };
            let (Ok(patterns), Ok(installations), Ok(action), Ok(secrets)) = (
                policy.patterns,
                policy.stated.installations,
                policy.stated.action,
                policy.stated.secrets,
            ) else {
                return;
            };
            let main = Branch::new(MAIN);
            if let Ok(written) = written_from(
                &main,
                patterns,
                installations,
                targets,
                action.as_ref(),
                secrets.as_ref(),
            ) {
                self.put(WORKFLOW, &written.text);
            }
        }

        fn at(&self) -> PathBuf {
            self.dir.path().to_path_buf()
        }

        fn check(&self) -> (i32, String) {
            check_in(&self.at(), &["check"])
        }

        /// The check with `--strict-workflows`.
        fn strict(&self) -> (i32, String) {
            check_in(&self.at(), &["check", STRICT])
        }

        /// The refusals of the check as its document holds them.
        fn refusals(&self) -> Vec<Value> {
            self.refusals_of(&["check", "--json"])
        }

        /// Those of the check with `--strict-workflows`.
        fn strict_refusals(&self) -> Vec<Value> {
            self.refusals_of(&["check", "--json", STRICT])
        }

        fn refusals_of(&self, args: &[&str]) -> Vec<Value> {
            let (code, printed) = check_in(&self.at(), args);
            assert_ne!(code, render::OK, "{printed}");
            let printed: Value = serde_json::from_str(&printed).unwrap();
            printed["refusals"].as_array().unwrap().clone()
        }
    }

    fn write(root: &Path, text: &str) {
        fs::create_dir_all(root.join(".config")).unwrap();
        fs::write(root.join(POLICY_FILE), text).unwrap();
    }

    /// `args` as the command line runs them in `at`, over the binding the
    /// command makes itself: none.
    fn check_in(at: &Path, args: &[&str]) -> (i32, String) {
        let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .expect("the arguments parse");
        let binding = cli.command.binding(at);
        assert!(binding.is_err(), "timber check bound something");
        let mut out = Vec::new();
        let code = crate::run(&cli, &binding, at, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// The installation `live` of `web` on stable, with the lines `more`.
    fn live(more: &str) -> String {
        format!("[installations.web.live]\nchannel = \"stable\"\n{more}\n")
    }

    const JENKINS: &str = "runs = { ci = \"jenkins\" }";

    // Requirement: timber check names each key that timber does not know

    const APROVERS: &str = "[channels.web.stable]\naprovers = [\"@release\"]\n";

    const WRITE_APPROVERS: &str = "[channels.web.stable] names aprovers, which timber does not \
                                   know: write approvers in its place";

    #[test]
    fn unknown_key_is_refused_beside_a_bad_installation() {
        let s = Scratch::of(&format!("{APROVERS}\n{}", live(JENKINS)));
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.contains(&format!("{POLICY_FILE}: {WRITE_APPROVERS}\n")),
            "{printed}"
        );
        assert!(printed.contains("jenkins"), "{printed}");
        assert!(!printed.contains("in the checkout: ["), "{printed}");

        let refusals = s.refusals();
        assert!(refusals.len() > 1, "{refusals:?}");
        let named: Vec<&Value> = refusals
            .iter()
            .filter(|r| r.to_string().contains("aprovers"))
            .collect();
        let [one] = named.as_slice() else {
            panic!("aprovers is named by {named:?}")
        };
        assert_eq!(one["error"]["said"], WRITE_APPROVERS, "{one}");
    }

    #[test]
    fn unknown_key_of_two_tables_is_two_refusals() {
        let s = Scratch::of(&format!("{APROVERS}\n[cache]\nexpire_aftr = \"3d\"\n"));
        let (_, printed) = s.check();
        for words in [
            WRITE_APPROVERS,
            "[cache] names expire_aftr, which timber does not know: write expire_after in its place",
        ] {
            let line = format!("{POLICY_FILE}: {words}");
            assert_eq!(
                printed.lines().filter(|l| *l == line).count(),
                1,
                "{printed}"
            );
        }
    }

    #[test]
    fn unknown_key_in_no_table_refuses_nothing() {
        let s = Scratch::of(&live(""));
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    // Requirement: timber check names every renamed key at once

    /// Two channels bound by `bound_to`, `stable`'s table the last.
    const BOUND_TO: &str = "[channels.web.next]\nbound_to = \"beta\"\n\n\
                            [channels.web.stable]\nbound_to = \"beta\"\n";

    #[test]
    fn renamed_key_of_the_cache_is_refused_with_the_time_to_write() {
        let (_, printed) = Scratch::of("[cache]\nkeep_days = 14\n").check();
        assert_eq!(
            printed,
            format!(
                "{POLICY_FILE}: [cache] names keep_days, which is expire_after now: \
                 write expire_after = \"14d\" in its place\n"
            )
        );
    }

    #[test]
    fn renamed_key_of_two_channels_is_two_refusals() {
        let s = Scratch::of(BOUND_TO);
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let words = ["next", "stable"].map(|channel| {
            format!(
                "[channels.web.{channel}] names bound_to, which is promotes_from now: \
                 write promotes_from = \"beta\" in its place"
            )
        });
        let lines = words.clone().map(|words| format!("{POLICY_FILE}: {words}"));
        assert_eq!(printed.lines().collect::<Vec<_>>(), lines, "{printed}");

        let refusals = s.refusals();
        let said: Vec<&Value> = refusals.iter().map(|r| &r["error"]["said"]).collect();
        assert_eq!(said, words.each_ref().map(|words| words.as_str()));
    }

    /// A soak time of two parts is refused beside the two renamed keys, in
    /// the text and in the document.
    #[test]
    fn renamed_key_beside_a_bad_soak_time_is_three_refusals() {
        let s = Scratch::of(&format!(
            "{BOUND_TO}require = [{{ kind = \"report\", installation = \"live\", \
             soak_time = \"1h30m\", signers = [\"deployer\"] }}]\n\n\
             [signers.deployer]\nssh = \"ssh-ed25519 DDDD\"\nkinds = [\"report\"]\n\n{}",
            live("")
        ));
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert_eq!(printed.lines().count(), 3, "{printed}");
        assert_eq!(
            printed
                .matches("write promotes_from = \"beta\" in its place")
                .count(),
            2,
            "{printed}"
        );
        let soak = "[channels.web.stable] soak_time: `1h30m` has more than one part: write `90m`";
        assert!(printed.contains(soak), "{printed}");

        let refusals = s.refusals();
        assert_eq!(refusals.len(), 3, "{refusals:?}");
        let named = refusals.iter().filter(|r| r.to_string().contains(soak));
        assert_eq!(named.count(), 1, "{refusals:?}");
    }

    #[test]
    fn renamed_key_hides_no_other_refusal() {
        let s = Scratch::of(&format!("{BOUND_TO}\n{}", live(JENKINS)));
        let (_, printed) = s.check();
        assert_eq!(printed.matches("names bound_to").count(), 2, "{printed}");
        assert!(printed.contains("jenkins"), "{printed}");
    }

    #[test]
    fn renamed_key_by_its_new_name_refuses_nothing() {
        let s = Scratch::of(
            "[cache]\nexpire_after = \"14d\"\n\n\
             [channels.web.stable]\npromotes_from = \"beta\"\n",
        );
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    #[test]
    fn renamed_key_that_holds_no_channel_is_told_once() {
        for (text, words) in [
            (
                "[channels.web.stable]\nbound_to = 3\n",
                "[channels.web.stable] names bound_to, which is promotes_from now: \
                 write promotes_from in its place, the name of a channel",
            ),
            (
                "[channels.web.stable]\nbound_to = 3\npromotes_from = \"beta\"\n",
                "[channels.web.stable] names bound_to, which is promotes_from now: \
                 remove it, since the table names promotes_from too",
            ),
            (
                "[cache]\nkeep_days = -1\n",
                "[cache] names keep_days, which is expire_after now: \
                 write expire_after in its place, a whole number and one unit such as \"30d\"",
            ),
        ] {
            let (_, printed) = Scratch::of(text).check();
            assert_eq!(printed, format!("{POLICY_FILE}: {words}\n"));
        }
    }

    /// Acceptance and the layout name a channel's binding by neither name,
    /// each key told once, and beside a table that does not read.
    #[test]
    fn renamed_key_under_an_audience_is_told_once_for_each_name() {
        for table in ["[acceptance]", "[layout]"] {
            let lines = [
                format!("{POLICY_FILE}: {table} names bound_to, and only a channel is bound to another"),
                format!("{POLICY_FILE}: {table} names promotes_from, and only a channel promotes from another"),
            ];
            for more in ["require = []\n", ""] {
                let text =
                    format!("{table}\nbound_to = \"beta\"\npromotes_from = \"beta\"\n{more}");
                let (code, printed) = Scratch::of(&text).check();
                assert_eq!(code, render::UNREADABLE, "{printed}");
                for line in &lines {
                    let told = printed.lines().filter(|l| l == line).count();
                    assert_eq!(told, 1, "{line}\n{printed}");
                }
                if !more.is_empty() {
                    assert_eq!(printed.lines().count(), 2, "{printed}");
                }
            }
        }
    }

    // Requirement: timber check passes no policy that would be refused in
    // force

    /// The layout, a channel that no installation follows and the keeping
    /// time, which no apply reads.
    #[test]
    fn a_part_that_no_apply_reads_is_refused_where_it_would_be_in_force() {
        let asks = "require = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";
        for (text, named) in [
            (format!("[layout]\n{asks}"), ["[layout]", "laptop"]),
            (
                format!("[channels.web.edge]\npolicy = \"manual\"\n{asks}"),
                ["[channels.web.edge]", "laptop"],
            ),
            (
                "[cache]\nexpire_after = \"1h30m\"\n".into(),
                ["expire_after", "`90m`"],
            ),
        ] {
            let (code, printed) = Scratch::of(&text).check();
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert_eq!(printed.lines().count(), 1, "{printed}");
            assert!(named.iter().all(|n| printed.contains(n)), "{printed}");
        }
    }

    /// What the policy in force that `text` is refuses: every answer of it
    /// at a revision whose other files are each `held`.
    fn refused_in_force(text: &[u8], held: Option<&[u8]>) -> Vec<SeamError> {
        let read = Parsed::new(
            ReadFrom::Checked,
            Givens::shipped().unwrap(),
            Some(text.to_vec()),
            &|_| Ok(held.map(<[u8]>::to_vec)),
        );
        let read = match read {
            Ok(read) => read,
            Err(not) => return vec![not],
        };
        let channels = read.channels();
        let of_channels = channels.iter().flat_map(|channels| &channels.in_force);
        let audiences = [Audience::Acceptance, Audience::Layout, Audience::Upstream]
            .into_iter()
            .chain(of_channels.map(|c| Audience::Channel(c.channel.clone())));
        let mut answers: Vec<SeamResult<()>> = audiences
            .map(|audience| read.policy_for(&audience).map(drop))
            .collect();
        answers.extend([
            channels.map(drop),
            read.installations().map(drop),
            read.cache_kept().map(drop),
            read.declarations().map(drop),
            read.workflow_action().map(drop),
            read.secrets().map(drop),
        ]);
        answers
            .into_iter()
            .filter_map(Result::err)
            .filter(|not| !matches!(not, SeamError::Absent(_)))
            .collect()
    }

    /// Each wrong policy file of the reader's own cases that the policy in
    /// force refuses is refused by the check, in the same words. The cases
    /// that it does not refuse are those of a fragment of their own.
    #[test]
    fn each_wrong_policy_file_refused_in_force_is_refused_by_the_check() {
        let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("../timber-verify/src/policy/wrong");
        let mut judged = 0;
        let mut hidden = Vec::new();
        for case in fs::read_dir(cases).unwrap() {
            let case = case.unwrap().path();
            if case.extension().is_none_or(|e| e != "toml") {
                continue;
            }
            let name = case.file_stem().unwrap().to_string_lossy().into_owned();
            let text = fs::read(&case).unwrap();
            let held = fs::read(case.with_extension("json")).ok();
            let refused = refused_in_force(&text, held.as_deref());
            if refused.is_empty() {
                assert!(case.with_extension("givens").exists(), "{name} reads");
                continue;
            }
            judged += 1;
            let dir = TempDir::new().unwrap();
            git2::Repository::init(dir.path()).unwrap();
            let put = |path: &str, bytes: &[u8]| {
                let path = dir.path().join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, bytes).unwrap();
            };
            put(POLICY_FILE, &text);
            if let Some(held) = &held {
                put(".config/timber/roots/acme.json", held);
            }
            let (code, printed) = check_in(dir.path(), &["check"]);
            assert_ne!(code, render::OK, "{name} passes");
            for not in refused {
                let said = match &not {
                    SeamError::Unreadable(u) => u.said.clone().unwrap_or_default(),
                    not => words(POLICY_FILE, not),
                };
                for line in said.lines() {
                    if !printed.contains(line) {
                        hidden.push(format!("{name}: {line}\n  told {printed}"));
                    }
                }
            }
        }
        assert!(judged > 100, "{judged} cases judged");
        assert!(hidden.is_empty(), "{}", hidden.join("\n"));
    }

    // Requirement: timber check reads the checkout alone

    #[test]
    fn an_edit_not_yet_committed_is_what_is_read_from_any_folder_of_the_tree() {
        let s = Scratch::of(&live(""));
        assert_eq!(s.check().0, render::OK);
        write(
            &s.at(),
            &format!("{WEB}[installations.web.live]\nwaits = false\n"),
        );
        let within = s.at().join("site/pages");
        fs::create_dir_all(&within).unwrap();
        for at in [s.at(), within] {
            let (code, printed) = check_in(&at, &["check"]);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains("[installations.web.live]"), "{printed}");
        }
    }

    #[test]
    fn a_checkout_with_no_policy_is_absent_naming_the_file() {
        let s = Scratch::of("");
        fs::remove_file(s.at().join(POLICY_FILE)).unwrap();
        let (code, printed) = s.check();
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(
            printed.contains("holds no .config/timber.toml"),
            "{printed}"
        );
    }

    #[test]
    fn a_folder_of_no_repository_is_unreadable_naming_it() {
        let dir = TempDir::new().unwrap();
        let (code, printed) = check_in(dir.path(), &["check"]);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.contains(&dir.path().display().to_string()),
            "{printed}"
        );
    }

    // Requirement: timber check refuses each part of a policy that an
    // apply reads

    #[test]
    fn a_bad_installation_is_refused_on_a_line_that_names_it() {
        let (code, printed) = Scratch::of(&live(JENKINS)).check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.starts_with(".config/timber.toml: [installations.web.live]"),
            "{printed}"
        );
        assert!(printed.contains("runs.ci"), "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
    }

    #[test]
    fn the_table_of_the_older_form_is_refused_naming_the_one_to_write() {
        let older = "[environments.web.live]\nchannel = \"stable\"\n"; // boom: allow environment
        let (code, printed) = Scratch::of(older).check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        for named in [
            "[environments.web.live]", // boom: allow environment
            "[installations.web.live]",
        ] {
            assert!(printed.contains(named), "{printed}");
        }
    }

    #[test]
    fn a_workflow_table_that_cannot_be_read_is_refused() {
        let (code, printed) = Scratch::of("[workflow]\naction = \"v1\"\n").check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.starts_with(".config/timber.toml: [workflow]"),
            "{printed}"
        );
        assert!(printed.contains("full hash"), "{printed}");
    }

    #[test]
    fn two_parts_refused_are_two_refusals_in_text_and_in_the_document() {
        let s = Scratch::of(&format!(
            "[workflow]\naction = \"v1\"\n\n{}",
            live("target.cloudflare_workers = { floder = \"site\" }")
        ));
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(lines.len(), 2, "{printed}");
        assert!(lines[0].contains("[workflow]"), "{printed}");
        for named in ["floder", "live", "web"] {
            assert!(lines[1].contains(named), "{printed}");
        }
        let refusals = s.refusals();
        assert_eq!(refusals.len(), 2, "{refusals:?}");
        for (refusal, named) in refusals.iter().zip(["[workflow]", "floder"]) {
            assert_eq!(refusal["error"]["kind"], "unreadable", "{refusal}");
            assert!(refusal["error"].to_string().contains(named));
        }
    }

    #[test]
    fn a_claim_by_a_signer_not_named_is_refused() {
        let claim = "[acceptance]\nrequire = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";
        let (code, printed) = Scratch::of(claim).check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("[acceptance]"), "{printed}");
        assert!(printed.contains("laptop"), "{printed}");
    }

    // Requirement: timber check reads each target's settings by its adapter

    #[test]
    fn the_repositorys_definition_that_cannot_be_read_is_refused() {
        let (code, printed) = Scratch::of(&format!(
            "[adapters.fly.settings]\napp = {{}}\n\n{}",
            live("target.fly = { app = \"web\" }")
        ))
        .check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("[adapters.fly]"), "{printed}");
        assert!(printed.contains("apply"), "{printed}");
    }

    #[test]
    fn the_repositorys_definition_reads_the_settings() {
        let (code, printed) = Scratch::of(&format!(
            "[adapters.fly]\napply = [[\"flyctl\", \"{{{{app}}}}\"]]\n[adapters.fly.settings]\napp = {{}}\n\n{}",
            live("target.fly = { app = \"web\" }")
        ))
        .check();
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains("live of web: fly"), "{printed}");
    }

    #[test]
    fn an_adapter_that_only_a_host_defines_is_absent() {
        let (code, printed) = Scratch::of(&live("target.fly = { app = \"web\" }")).check();
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(printed.contains("holds no target profile fly"), "{printed}");
    }

    // Requirement: timber check refuses an installation that is applied
    // and names no target

    #[test]
    fn runs_with_no_target_is_absent_and_neither_passes() {
        let (code, printed) = Scratch::of(&live("runs = { ci = \"github-actions\" }")).check();
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(
            printed.contains("target of installation live of web"),
            "{printed}"
        );
        let (code, printed) =
            Scratch::of("[installations.web.staging]\nchannel = \"beta\"\n").check();
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains("staging of web: no target"), "{printed}");
    }

    // Requirement: Each refusal of timber check is one the reader can act
    // on

    #[test]
    fn a_policy_that_reads_names_each_installation_and_its_adapter() {
        let s = Scratch::of(&live("target.cloudflare_workers = { folder = \"site\" }"));
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(
            printed,
            ".config/timber.toml reads, and nothing in it is refused\n  \
             live of web: cloudflare_workers\n"
        );
        let (code, printed) = check_in(&s.at(), &["check", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            printed,
            json!({
                "refusals": [],
                "installations": [{
                    "component": "web",
                    "installation": "live",
                    "adapter": "cloudflare_workers",
                }],
            })
        );
    }

    #[test]
    fn the_exit_is_the_worst_refusals() {
        let s = Scratch::of(&format!(
            "[workflow]\naction = \"v1\"\n\n{}",
            live("target.fly = { app = \"web\" }")
        ));
        assert_eq!(s.refusals()[1]["error"]["kind"], "absent");
        assert_eq!(s.check().0, render::UNREADABLE);
    }

    // Requirement: timber check refuses each rule of a release that a
    // checkout breaks

    #[test]
    fn a_checkout_with_gates_that_breaks_no_rule_is_not_refused() {
        let s = Scratch::of(&format!("{ACCEPTS}{}", live("")));
        s.put(gates::SLUICE_FILE, GATES);
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    #[test]
    fn a_break_is_a_line_that_begins_with_its_file_and_entry_and_ends_with_its_claim() {
        let s = Scratch::of(ACCEPTS);
        s.put(
            gates::SLUICE_FILE,
            &GATES.replacen("web:dist", "web:check", 1),
        );
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
        assert!(
            printed.starts_with(".config/sluice.toml: [branches.\"bolt/*\"]: "),
            "{printed}"
        );
        assert!(
            printed
                .trim_end()
                .ends_with("(a-bolts-merge-builds-the-same-files-as-a-merge-into-main)"),
            "{printed}"
        );
        for named in ["web:dist", "web.tar.gz"] {
            assert!(printed.contains(named), "{printed}");
        }
    }

    #[test]
    fn two_rules_broken_beside_a_bad_installation_are_three_refusals() {
        let s = Scratch::of("");
        let untasked = WEB.replace("task = \"web:dist\"\n", "");
        write(&s.at(), &format!("{untasked}{}", live(JENKINS)));
        s.put(".github/workflows/pages.yml", PAGES);
        let (code, printed) = s.strict();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(lines.len(), 3, "{printed}");
        for (line, begins) in lines.iter().zip([
            ".config/timber.toml: [installations.web.live]",
            ".github/workflows/pages.yml: job deploy, step 1",
            ".config/timber.toml: [build.outputs.\"web.tar.gz\"]",
        ]) {
            assert!(line.starts_with(begins), "{printed}");
        }
    }

    #[test]
    fn a_break_in_the_document_says_refused_with_its_file_entry_and_claim() {
        let s = Scratch::of("");
        s.put(".github/workflows/pages.yml", PAGES);
        let refusals = s.strict_refusals();
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert_eq!(refusals[0]["error"]["kind"], "refused");
        assert_eq!(refusals[0]["error"]["file"], ".github/workflows/pages.yml");
        assert_eq!(refusals[0]["error"]["entry"], "job deploy, step 1");
        assert_eq!(
            refusals[0]["error"]["claim"],
            "every-merge-and-each-deploy-runs-one-timber-workflow"
        );
        assert!(refusals[0]["error"]
            .to_string()
            .contains("actions/deploy-pages"));
    }

    #[test]
    fn a_file_beside_the_policy_that_cannot_be_read_is_unreadable_naming_it() {
        let s = Scratch::of("");
        s.put(".github/workflows/pages.yml", "jobs: [");
        s.put(gates::SLUICE_FILE, "[mystery]\nkey = 1\n");
        let (code, printed) = s.strict();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.starts_with(".github/workflows/pages.yml: "),
            "{printed}"
        );
        let sluice = printed.find("\n.config/sluice.toml: ").expect(&printed);
        for named in ["mystery", gates::SLUICE_REVISION] {
            assert!(printed[sluice..].contains(named), "{printed}");
        }
    }

    /// A policy that is no TOML hides neither a workflow's break nor
    /// itself, and each rule that rests on the policy is passed over.
    #[test]
    fn a_policy_that_cannot_be_read_hides_no_break_of_a_workflow() {
        let s = Scratch::of("");
        write(&s.at(), "[[component\n");
        s.put(".github/workflows/pages.yml", PAGES);
        s.put(gates::SLUICE_FILE, "[branches.main]\nrequired = []\n");
        let refusals = s.strict_refusals();
        assert_eq!(refusals.len(), 2, "{refusals:?}");
        assert_eq!(refusals[0]["error"]["kind"], "unreadable");
        assert_eq!(refusals[1]["error"]["file"], ".github/workflows/pages.yml");
    }

    // Requirement: timber check reads other workflows only when asked

    #[test]
    fn workflows_of_the_repositorys_own_are_refused_only_with_the_flag() {
        let s = Scratch::of("");
        let nix = PAGES.replace("actions/deploy-pages@v4", "cachix/install-nix-action@v31");
        s.put(".github/workflows/cache.yml", &nix);
        s.put(".github/workflows/ci.yml", CI);
        s.put(".github/workflows/pages.yml", PAGES);
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");

        fs::remove_file(s.at().join(".github/workflows/cache.yml")).unwrap();
        let (code, printed) = s.strict();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(
            printed,
            "\
.github/workflows/pages.yml: job deploy, step 1: uses actions/deploy-pages, and timber.yml, which timber init actions writes, alone publishes and deploys (every-merge-and-each-deploy-runs-one-timber-workflow)
.github/workflows/ci.yml: job test, step 1: runs npm test, and a check runs as a task that a gate requires, never by a workflow's own step (a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins)
"
        );
    }

    #[test]
    fn another_workflow_that_is_no_yaml_is_unreadable_only_with_the_flag() {
        let s = Scratch::of("");
        s.put(".github/workflows/docs.yml", "[");
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
        let (code, printed) = s.strict();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(
            printed.starts_with(".github/workflows/docs.yml: "),
            "{printed}"
        );
    }

    #[test]
    fn a_workflow_that_a_signer_names_is_read_with_no_flag() {
        let s = Scratch::of(
            "\
[signers.forge]
workflow = \"https://github.com/acme/web/.github/workflows/pool.yml\"
kinds = [\"verdict\"]
",
        );
        assert_eq!(s.check().0, render::OK);
        s.put(".github/workflows/pool.yml", "[");
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
        assert!(
            printed.starts_with(".github/workflows/pool.yml: "),
            "{printed}"
        );
    }

    #[test]
    fn timber_yml_is_held_to_its_form_with_no_flag() {
        let s = Scratch::of("");
        let written = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();
        s.put(WORKFLOW, &format!("{written}      - run: npm test\n"));
        for (code, printed) in [s.check(), s.strict()] {
            assert_eq!(code, render::REFUSED, "{printed}");
            assert_eq!(printed.lines().count(), 1, "{printed}");
            assert!(
                printed.starts_with(".github/workflows/timber.yml: jobs.timber.steps[1]: "),
                "{printed}"
            );
        }
    }

    #[test]
    fn the_policys_one_command_is_refused_in_a_workflow_with_the_flag() {
        let s = Scratch::of("");
        s.put(
            ".github/workflows/ci.yml",
            &CI.replace("npm test", "sh run-tests.sh"),
        );
        let gates = GATES.replace("web:dist", "sh run-tests.sh");
        let tests = "[tests]\nrunner = \"command\"\ncommand = \"sh run-tests.sh\"\n";
        s.put(gates::SLUICE_FILE, &format!("{tests}{gates}"));
        let first = &s.strict_refusals()[0];
        assert_eq!(
            first["error"]["file"], ".github/workflows/ci.yml",
            "{first}"
        );
        assert!(
            first["error"].to_string().contains("sh run-tests.sh"),
            "{first}"
        );
    }

    #[test]
    fn a_signer_that_cannot_be_read_is_one_refusal() {
        let s = Scratch::of("[signers.main]\nkinds = [\"provenance\"]\n");
        s.put(gates::SLUICE_FILE, GATES);
        let refusals = s.refusals();
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(refusals[0].to_string().contains("[signers.main]"));
    }

    // Requirement: timber.yml is the workflow that timber init actions
    // writes, and a checkout that needs it holds it

    #[test]
    fn timber_yml_is_held_to_the_policy_of_the_checkout() {
        let installed = live(
            "runs = { ci = \"github-actions\" }\ntarget.cloudflare_workers = { folder = \"site\" }",
        );
        let s = Scratch::of(&installed);
        assert_eq!(s.check().0, render::OK);

        let commit = "80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b";
        write(
            &s.at(),
            &format!("{WEB}[workflow]\naction = \"{commit}\"\n\n{installed}"),
        );
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(
            printed.starts_with(".github/workflows/timber.yml: jobs.timber.steps[0].uses: "),
            "{printed}"
        );
        for named in [commit, "boomdrivedev/timber-action@v1"] {
            assert!(printed.contains(named), "{printed}");
        }

        fs::remove_file(s.at().join(WORKFLOW)).unwrap();
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("timber init actions"), "{printed}");
    }

    /// `b-c` of `a` and `c` of `a-b` join into one name.
    #[test]
    fn two_installations_of_one_name_in_ci_are_refused_as_the_workflow_refuses_them() {
        let s = Scratch::of("");
        let component = |name: &str| {
            format!("[[component]]\nname = \"{name}\"\noutputs = []\npaths = [\"{name}/**\"]\nprefix = \"{name}-v\"\n\n")
        };
        let installed = |component: &str, name: &str| {
            format!(
                "[installations.{component}.{name}]\nchannel = \"stable\"\n\
                 runs = {{ ci = \"github-actions\" }}\n\
                 target.cloudflare_workers = {{ folder = \"site\" }}\n\n"
            )
        };
        write(
            &s.at(),
            &format!(
                "{}{}{WEB}{}{}",
                component("a"),
                component("a-b"),
                installed("a", "b-c"),
                installed("a-b", "c")
            ),
        );
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
        assert!(printed.starts_with(".config/timber.toml: "), "{printed}");
        for named in ["b-c of a", "c of a-b", "a-b-c"] {
            assert!(printed.contains(named), "{printed}");
        }
    }

    // Requirement: timber check refuses an installation that reads a key
    // where the policy holds no `[secrets]`

    /// `github`, a GitHub release that `runs` runs, and `live`, a site of
    /// GitHub Actions, each naming a credential.
    fn a_release_and_a_site(runs: &str) -> String {
        format!(
            "[installations.web.github]\nchannel = \"stable\"\nruns = {{ {runs} }}\n\
             target.github_release = {{ assets = [\"web.tar.gz\"], credential = \"GITHUB_TOKEN\" }}\n\n{}",
            live("runs = { ci = \"github-actions\" }\ntarget.cloudflare_workers = { folder = \"site\", credentials = { CLOUDFLARE_API_TOKEN = \"CF_SITES\" } }")
        )
    }

    const IN_A_JOB: &str = "ci = \"github-actions\"";

    fn secrets(sign_in: &str) -> String {
        format!("[secrets]\nstore = \"awssm://eu-west-1\"\nsign_in = [{sign_in}]\n\n")
    }

    #[test]
    fn a_site_that_reads_a_key_with_no_store_is_refused_and_a_release_in_a_job_is_not() {
        let (code, printed) = Scratch::of(&a_release_and_a_site(IN_A_JOB)).check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
        assert!(
            printed.starts_with(".config/timber.toml: ")
                && printed.contains("web/live reads a key"),
            "{printed}"
        );
        for named in ["[secrets]", "store", "sign_in", "timber init"] {
            assert!(printed.contains(named), "{printed}");
        }
    }

    #[test]
    fn a_release_that_a_host_runs_with_no_store_is_refused() {
        let policy = a_release_and_a_site("kind = \"timber/apply\"");
        let (code, printed) = Scratch::of(&policy).check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(printed.lines().count(), 2, "{printed}");
        assert!(printed.contains("web/github reads a key"), "{printed}");
    }

    #[test]
    fn a_store_opened_by_no_sign_in_passes() {
        let policy = format!("{}{}", secrets(""), a_release_and_a_site(IN_A_JOB));
        let (code, printed) = Scratch::of(&policy).check();
        assert_eq!(code, render::OK, "{printed}");
    }

    #[test]
    fn a_sign_in_that_changed_refuses_the_workflow_written_before_it() {
        let installed = a_release_and_a_site(IN_A_JOB);
        let s = Scratch::of(&format!("{}{installed}", secrets("\"access_token\"")));
        let written = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();
        assert!(written.contains("TIMBER_SIGN_IN_ACCESS_TOKEN"), "{written}");
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");

        let changed = secrets("\"service_account_token\"");
        write(&s.at(), &format!("{WEB}{changed}{installed}"));
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(
            printed.starts_with(".github/workflows/timber.yml: jobs.timber.env"),
            "{printed}"
        );
    }

    // Requirement: Apply reads the whole policy first, as timber check does

    /// `timber apply live` in the checkout of `s`, over `fakes` and the real
    /// policy file, git answered in the process: the exit code and the
    /// document.
    fn apply(s: &Scratch, fakes: &Fakes) -> (i32, String) {
        let mut seams = fakes.seams();
        seams.policy = Box::new(PolicyFile::new(s.at()));
        let binding = Ok(Binding {
            drive: crate::profiles::drive_store::drive::open::local(),
            seams,
            store: Source::new(Seam::Store, "layout /srv/timber/layout"),
            signer: Some(SignerId::new("host")),
            trust: vec![],
            upstreams: Default::default(),
            shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
            merges: std::sync::Arc::new(timber_fakes::FakeTreeMerge::default()),
        });
        let args = ["timber", "apply", "live", "--component", "web", "--json"];
        let cli = Cli::try_parse_from(args).unwrap();
        let _git = crate::profiles::landing::checkout::git();
        let mut out = Vec::new();
        let code = crate::run(&cli, &binding, &s.at(), &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// The policy committed and landed, read in its checkout and by an
    /// apply of `live` over the real policy file: one refusal in the same words, and nothing else asked.
    #[test]
    fn apply_refuses_the_same_policy_in_the_same_words() {
        let s = Scratch::of(&live(&format!("{JENKINS}\ntarget.fake = {{}}")));
        let checked = s.refusals();
        assert_eq!(checked.len(), 1, "{checked:?}");

        let mut fakes = Fakes::new();
        fakes.landing.land(&Branch::new("main"), &s.head);
        let target = fakes.target(&TargetProfile::new("fake"));
        let (code, printed) = apply(&s, &fakes);
        assert_eq!(code, render::UNREADABLE);
        let applied: Value = serde_json::from_str(&printed).unwrap();

        let said = |answer: &Value| answer["error"]["said"].as_str().unwrap().to_string();
        assert_eq!(said(&applied), said(&checked[0]));
        assert!(said(&applied).contains("[installations.web.live]"));
        assert_eq!(fakes.drive_store.calls().len(), 0, "the drive store");
        assert_eq!(fakes.store.calls().len(), 0, "the store");
        assert_eq!(fakes.signer.calls().len(), 0, "the signer");
        assert_eq!(target.calls().len(), 0, "the target");
    }

    // Requirement: timber check refuses each rule of a release that a
    // checkout breaks

    /// `web` 0.1.0 published from the landed head of `s` and moved to
    /// `beta` by main's job, applied to `live` through the command line
    /// over the real policy file: the exit code, the document with each
    /// hash that the tree changes named in place of itself, and whether the
    /// target was asked to apply it.
    fn applied(s: &Scratch) -> (i32, String, bool) {
        let main = SignerId::new("main");
        let mut fakes = Fakes::new();
        fakes.landing.land(&Branch::new(MAIN), &s.head);
        fakes.signer.hold(&SignerId::new("host"));
        let target = fakes.target(&TargetProfile::new("cloudflare_workers"));

        let (web, version) = (ComponentName::new("web"), Version::new("0.1.0"));
        let repo = git2::Repository::open(s.at()).unwrap();
        let head = repo.revparse_single(s.head.as_str()).unwrap();
        repo.tag_lightweight("web-v0.1.0", &head, false).unwrap();
        let meta = ArtifactMeta::new(
            Ecosystem::new("file"),
            EcosystemName::new("web.tar.gz"),
            version.clone(),
        )
        .unwrap();
        let layers = vec![fakes.store.put_bytes(b"the site").unwrap().digest];
        let artifact = Manifest::Artifact {
            meta: meta.clone(),
            layers,
        };
        let digest = fakes.store.put_artifact(&artifact).unwrap().digest;
        let artifacts = vec![Artifact {
            digest: digest.clone(),
            meta,
        }];
        let index = IndexMeta::new(web.clone(), version.clone(), artifacts)
            .unwrap()
            .published_from(s.head.clone(), None);
        let index = fakes
            .store
            .put_artifact(&Manifest::Index(index))
            .unwrap()
            .digest;

        let job = FakeSigner::new();
        job.hold(&main);
        job.in_run(&main, Some(&Branch::new(MAIN)));
        let provenance = Claim {
            subject: digest.clone(),
            kind: ClaimKind::Provenance,
            revision: s.head.clone(),
            build: None,
            body: Value::Null,
        };
        let provenance = job.sign(&provenance, &main).unwrap();
        fakes.store.attach(&digest, &provenance).unwrap();
        let beta = ChannelName::new("beta");
        let moved = Promotion {
            channel: beta.clone(),
            component: web.clone(),
            to: Moved {
                version,
                index: index.clone(),
            },
            from: None,
            predecessor: None,
            asked_by: None,
            asker: Some(Asker::Ci),
            cause: Some(Cause::Publish {
                revision: s.head.clone(),
                index: index.clone(),
            }),
            policy: Satisfied {
                revision: s.head.clone(),
                claims: vec![],
            },
            at: 1_793_000_000,
        };
        let moved = job.sign(&moved.claim(s.head.clone()), &main).unwrap();
        let channel = ChannelId::new(Some(web), beta);
        fakes.drive_store.append(&channel, &moved, None).unwrap();

        let (code, printed) = apply(s, &fakes);
        let answer: Value = serde_json::from_str(&printed).unwrap();
        let mut named = printed.replace(s.head.as_str(), "HEAD");
        named = named.replace(&index.to_string(), "INDEX");
        let report: Option<Digest> =
            serde_json::from_value(answer["value"]["report"]["value"].clone()).ok();
        if let Some(report) = report {
            named = named.replace(&report.to_string(), "REPORT");
        }
        let asked = target.calls().iter().any(|call| call.op == TargetOp::Apply);
        (code, named, asked)
    }

    /// An installation, a channel and the signers with which an apply
    /// converges, in a policy that breaks no rule.
    const APPLIED: &str = "\
[signers.host]
ssh = \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop\"
kinds = [\"report\"]

[channels.web.beta]
policy = \"auto\"
require = [{ kind = \"provenance\", signers = [\"main\"] }]

[installations.web.live]
channel = \"beta\"
target.cloudflare_workers = { folder = \"site\" }
";

    /// An apply judges none of the check's rules: over a landed tree that
    /// breaks two of them it converges as over one that breaks none.
    #[test]
    fn a_broken_rule_of_a_release_stops_no_apply() {
        let policy = format!("{ACCEPTS}{APPLIED}");
        let mut kept = Scratch::of(&policy);
        kept.put(gates::SLUICE_FILE, GATES);
        kept.land(&[POLICY_FILE, gates::SLUICE_FILE]);
        let (code, printed) = kept.check();
        assert_eq!(code, render::OK, "{printed}");

        let mut breaks = Scratch::of(&policy);
        let npm = WEB.replace("\"file\"", "\"npm\"");
        write(&breaks.at(), &format!("{npm}{policy}"));
        breaks.put(
            gates::SLUICE_FILE,
            &GATES.replacen("web:dist", "web:check", 1),
        );
        breaks.land(&[POLICY_FILE, gates::SLUICE_FILE]);
        let refusals = breaks.refusals();
        assert_eq!(refusals.len(), 2, "{refusals:?}");
        assert_eq!(refusals[0]["error"]["file"], POLICY_FILE);
        assert!(refusals[0].to_string().contains("npm"), "{refusals:?}");
        assert_eq!(refusals[1]["error"]["file"], gates::SLUICE_FILE);

        let (code, printed, asked) = applied(&breaks);
        assert_eq!(code, render::OK, "{printed}");
        assert!(asked, "the target applied nothing: {printed}");
        assert_eq!((code, printed, asked), applied(&kept));
    }
}
