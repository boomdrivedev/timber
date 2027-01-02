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
//! their steps, which bind only a repository that asks for them. Where the
//! policy asks the verdict of a check that is no output's task, it reads
//! moon's own files, which say whether that check makes files ([`tasks`]). Of
//! git's own copy of the remote it reads which branch is the default one, and
//! warns where that is not the one that the policy releases from
//! ([`warnings`]). It warns too of each variable that a definition of the
//! repository's mentions and that no run of it sees ([`variables`]). It reads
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
//! The rules are this command's alone ([`release`]), but for a verdict that no
//! landing can give, which a publish and a move of a channel refuse too: an
//! apply judges none. Three rules that the claim gives to timber are not held
//! here, and a pass says nothing of them: that the task `[build.outputs]` names is a task of
//! the runner, and that a component's paths hold every file its outputs,
//! its flake and its plugins are built from, which both wait on a reader of
//! the runner's tasks in a library of sluice's; and that the command that
//! ends each run is `timber push {folder}`, `.config/sluice.toml`'s
//! `[cache] push`, which waits on the reader of that setting.

pub(crate) mod gates;
pub(super) mod release;
pub(crate) mod runs;
mod scripts;
pub(crate) mod tasks;
mod variables;
mod workflows;

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{
    answer_json, default_decides, reading, History, ReadFor, ReadInstallation, Targets,
};
use timber_seams::{
    Branch, ChannelId, ChannelPattern, ComponentName, DeclaredInstallation, InstallationName,
    Required, RequiredClaim, Seam, SeamError, SeamResult, Source, TargetProfile, Tools, Why,
    WorkflowPolicy,
};

use crate::profiles::policy::file::{InCheckout, PolicyFile, POLICY_FILE};
use crate::profiles::target::adapter::table::with_the_channel;
use crate::profiles::workflow::github::{written_from, WORDS, WORKFLOW};
use crate::{bindings, render};
use release::{not_given, Broken, Parts, Requires};

/// The branch that a policy releases from: the one whose workflow `timber.yml`
/// is, and that `timber init actions` takes where it is given none.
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
    /// Each of its settings that names the channel, filled for a bolt that
    /// stands, for a person to read: none of an installation that follows no
    /// pattern, and none where no bolt stands.
    #[serde(skip)]
    pub filled: Vec<String>,
}

impl CheckedInstallation {
    fn of(
        read: ReadInstallation<'_>,
        patterns: &[ChannelPattern],
        branches: &[Branch],
    ) -> CheckedInstallation {
        CheckedInstallation {
            filled: filled(&read.declared, patterns, branches),
            component: read.declared.channel.component,
            installation: read.declared.name,
            adapter: read.declared.target.map(|table| table.profile),
        }
    }
}

/// Each setting of `declared` that names the channel, as an apply fills it for
/// the first of `branches` that the pattern it follows gives a channel.
fn filled(
    declared: &DeclaredInstallation,
    patterns: &[ChannelPattern],
    branches: &[Branch],
) -> Vec<String> {
    let follows = patterns.iter().find(|p| p.followed() == declared.channel);
    let stands = follows.and_then(|pattern| {
        let own = |branch: &Branch| Some((branch.clone(), pattern.own_of(branch).ok()??));
        branches.iter().find_map(own)
    });
    let settings = declared
        .target
        .as_ref()
        .and_then(|t| t.settings.as_object());
    let (Some((branch, channel)), Some(settings)) = (stands, settings) else {
        return Vec::new();
    };
    settings
        .iter()
        .filter_map(|(key, value)| {
            let written = value.as_str()?;
            let filled = with_the_channel(written, &channel.name);
            (filled != written).then(|| format!("{key} is {filled} for {branch}"))
        })
        .collect()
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
    let mut warnings = warnings(at);
    warnings.extend(unseen(at));
    let _ = if args.json {
        let mut value = document(&checked);
        render::with_warnings(&mut value, &warnings);
        render::document(out, &value)
    } else {
        text(out, &checked).and_then(|()| render::warning_lines(out, &warnings))
    };
    match &checked {
        Ok(_) => render::OK,
        Err(refused) => render::worst(refused.iter().map(Refusal::code)),
    }
}

/// What the checkout that holds `at` is warned of, which refuses nothing: that
/// the remote's default branch is not [`MAIN`], so a publish of it is refused
/// after the merge ([`timber_core::version::makes_versions`]). It is no part of
/// the checkout, and git's copy of the remote can be older than the remote, so
/// the words say how to read it again. None in a checkout with no policy.
fn warnings(at: &Path) -> Vec<String> {
    let main = Branch::new(MAIN);
    let beside = History::working_tree_of(at)
        .ok()
        .filter(|root| root.join(POLICY_FILE).is_file())
        .and_then(|root| History::default_beside(&root, &main));
    let warned = beside.map(|(remote, default)| {
        format!(
            "Timber makes no version of {main} here. {} That is what this clone last read of \
             {remote}: git remote set-head {remote} --auto reads it again.",
            default_decides(&default, &main)
        )
    });
    warned.into_iter().collect()
}

/// The warnings of the repository's own definitions in the checkout that holds
/// `at` ([`variables::unseen`], [`variables::stateless`]). A policy that cannot be read is refused by
/// [`check`], and warned of here in no way.
fn unseen(at: &Path) -> Vec<String> {
    let read = || {
        let root = History::working_tree_of(at).ok()?;
        let text = std::fs::read_to_string(root.join(POLICY_FILE)).ok()?;
        let file: toml::Table = toml::from_str(&text).ok()?;
        let stated = PolicyFile::new(&root).stated_in(&root).ok()?;
        let installations = stated.installations.unwrap_or_default();
        let adapters = file.get("adapters")?.as_table()?;
        let integrations = file.get("integrations").and_then(toml::Value::as_table);
        let integrations = integrations.cloned().unwrap_or_default();
        let mut warned = variables::unseen(adapters, &installations, &integrations);
        warned.extend(variables::stateless(adapters));
        Some(warned)
    };
    read().unwrap_or_default()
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
    let tools = bindings::tools_over_nothing();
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
        // Patterns that cannot be read are refused below.
        let patterns = policy.patterns.as_deref().unwrap_or_default();
        let of = ReadFor::Check(patterns);
        match reading(policy.stated.clone(), targets, of, &WORDS) {
            Ok(read) => {
                let branches = History::branches_of(&root);
                installations = read
                    .installations
                    .into_iter()
                    .map(|read| CheckedInstallation::of(read, patterns, &branches))
                    .collect();
            }
            Err(nots) => nots
                .into_iter()
                .for_each(|not| refused.push(Refusal::of_policy(not))),
        }
        // What an apply does not ask, and another command asks of the policy
        // in force, which refuses it once the file has landed.
        refused.or(POLICY_FILE, policy.patterns.clone());
        refused.or(POLICY_FILE, policy.signers.clone());
        for not in &policy.beside {
            refused.push(Refusal::of_policy(not.clone()));
        }
        refused.or(POLICY_FILE, policy.kept.clone());
    }
    rules(
        &root,
        policy.as_ref(),
        (targets, &tools),
        strict,
        &mut refused,
    );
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
    bound: (Targets<'_>, &dyn Tools),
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
            timber_yml(&files, policy, bound, refused);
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
    let channels: Vec<ChannelId> = policy
        .iter()
        .flat_map(|policy| policy.channels.iter().map(|(channel, _)| channel.clone()))
        .collect();
    refused.broken(release::broken(Parts {
        channels: &channels,
        declarations: policy.and_then(|p| p.stated.declarations.as_ref().ok()),
        claims,
        kept: policy.and_then(|p| p.kept.clone().ok()),
        patterns: policy.and_then(|p| p.patterns.as_deref().ok()),
        signers: policy.and_then(|p| p.signers.as_deref().ok()),
        gates: gates.as_ref(),
    }));
    let declarations = policy.and_then(|p| p.stated.declarations.as_ref().ok());
    if let (Some(policy), Some(declarations), Some(gates)) = (policy, declarations, &gates) {
        let requires = Requires {
            acceptance: claims.unwrap_or_default(),
            layout: policy.layout.as_ref().map_or(&[], Required::claims),
            channels: &policy.channels,
        };
        let runner = gates.runner.as_deref();
        let makes = |check: &str| tasks::makes(&tasks::Checkout(root), runner, check);
        for one in not_given(declarations, requires, &makes) {
            refused.push(match one.unread {
                None => Refusal::Broken(one.broken()),
                Some(_) => Refusal::of_policy(SeamError::unreadable(
                    &Source::new(Seam::Host, "checkout"),
                    one.entry.clone(),
                    Some(one.words()),
                )),
            });
        }
    }
}

/// The path of each file under `folder` in the working tree `checkout`,
/// however deep, in their order; empty where it holds no such folder. A
/// symbolic link to a folder is a file, as git holds it.
fn checkout_files_under(checkout: &Path, folder: &str) -> SeamResult<Vec<String>> {
    fn walk(at: &Path, name: &str, files: &mut Vec<String>) -> io::Result<()> {
        for entry in std::fs::read_dir(at)? {
            let entry = entry?;
            let name = format!("{name}/{}", entry.file_name().to_string_lossy());
            if entry.file_type()?.is_dir() {
                walk(&entry.path(), &name, files)?;
            } else {
                files.push(name);
            }
        }
        Ok(())
    }
    let at = checkout.join(folder);
    if !at.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    walk(&at, folder, &mut files)
        .map_err(|e| SeamError::unreadable(&gates::source(), folder, Some(e.to_string())))?;
    files.sort();
    Ok(files)
}

/// `timber.yml` among `files` held to what timber writes from `policy`, or,
/// where the checkout holds none, refused where the policy needs it.
fn timber_yml(
    files: &[workflows::Workflow],
    policy: &InCheckout,
    (targets, tools): (Targets<'_>, &dyn Tools),
    refused: &mut Refusals,
) {
    let stated = &policy.stated;
    let Some(file) = files.iter().find(|file| file.path == WORKFLOW) else {
        let installations = stated.installations.as_deref().unwrap_or_default();
        let signers = policy.signers.as_deref().unwrap_or_default();
        let publish = policy.publish.as_ref();
        refused.broken(workflows::missing(publish, installations, signers));
        return;
    };
    let (Ok(holds), Ok(patterns), Ok(installations), Ok(told), Ok(action), Ok(secrets)) = (
        &file.holds,
        &policy.patterns,
        &stated.installations,
        &stated.tools,
        &stated.action,
        &stated.secrets,
    ) else {
        return;
    };
    // What the reading did not refuse of the installations, such as two
    // applied in CI under one name, is refused here in timber's own words.
    let policy = WorkflowPolicy {
        patterns: patterns.clone(),
        installations: installations.clone(),
        tools: told.clone(),
        action: action.clone(),
        secrets: secrets.clone(),
        publish: policy.publish.clone(),
    };
    let written = written_from(&Branch::new(MAIN), policy, targets, tools);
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
/// installation with its adapter and what its settings fill to.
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
                for filled in &checked.filled {
                    writeln!(out, "    {filled}")?;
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
    use timber_core::provenance::{Carried, Found, Provenance};
    use timber_fakes::form::{ran, signed_by};
    use timber_fakes::{FakeSigner, FakeTarget, Fakes, TargetOp};
    use timber_seams::{
        AppliedBy, Artifact, ArtifactMeta, Asker, Audience, BuildId, Cause, ChannelId, ChannelName,
        Check, CredentialName, Digest, DriveStore, Ecosystem, EcosystemName, IndexMeta,
        LandedResult, LandedResults, Manifest, Moved, Origin, Outcome, OutputName, Promotion,
        Revision, Satisfied, Seams, Signer, SignerId, Store, Version,
    };
    use timber_verify::policy::{Givens, Parsed, ReadFrom};

    use super::*;
    use crate::commands::init::setup::fakes::World;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;
    use crate::profiles::target::adapter::Made;
    use crate::profiles::workflow::github::JOB_TOKEN;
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
checks = [\"web:dist\"]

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
            let (Ok(patterns), Ok(installations), Ok(tools), Ok(action), Ok(secrets)) = (
                policy.patterns,
                policy.stated.installations,
                policy.stated.tools,
                policy.stated.action,
                policy.stated.secrets,
            ) else {
                return;
            };
            let main = Branch::new(MAIN);
            let policy = WorkflowPolicy {
                patterns,
                installations,
                tools,
                action,
                secrets,
                publish: policy.publish,
            };
            let bound = bindings::tools_over_nothing();
            if let Ok(written) = written_from(&main, policy, targets, &bound) {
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

    // Requirement: Times or a zone outside their form are unreadable

    /// `web`'s `live`, bound to beta or to none, with the lines `keys`.
    fn scheduled(promotes_from: &str, keys: &str) -> Scratch {
        Scratch::of(&format!("[channels.web.live]\n{promotes_from}{keys}\n"))
    }

    /// The two keys are read before a merge as a landing reads them: a
    /// channel with both passes, and each wrong form is refused with its
    /// words, as text and as JSON.
    #[test]
    fn timber_check_reads_a_check_schedule() {
        const TO_BETA: &str = "promotes_from = \"beta\"\n";
        let nightly = "check_schedule = \"0 2 * * *\"\ntimezone = \"America/New_York\"";
        let (code, printed) = scheduled(TO_BETA, nightly).check();
        assert_eq!(code, render::OK, "{printed}");

        for (promotes_from, keys, words) in [
            (
                TO_BETA,
                "check_schedule = \"every night\"",
                "[channels.web.live] names check_schedule = \"every night\", which is no \
                 five-field cron: a schedule is five fields",
            ),
            (
                TO_BETA,
                "check_schedule = \"0 2 * * *\"\ntimezone = \"New York\"",
                "[channels.web.live] names timezone = \"New York\", and no time zone has that \
                 name: write an IANA name such as \"America/New_York\"",
            ),
            (
                "",
                "check_schedule = \"0 2 * * *\"",
                "[channels.web.live] names check_schedule, and live promotes from no other \
                 channel: name that channel in promotes_from, or take check_schedule out",
            ),
        ] {
            let s = scheduled(promotes_from, keys);
            let (code, printed) = s.check();
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains(words), "{words} is not in {printed}");
            let said = s.refusals().into_iter().any(|refusal| {
                let said = refusal["error"]["said"].as_str();
                said.is_some_and(|said| said.contains(words))
            });
            assert!(said, "no refusal of the document says {words}");
        }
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

    // Requirement: timber check prints what a preview's settings fill to

    #[test]
    fn each_setting_that_names_the_channel_is_shown_filled_for_a_bolt_that_stands() {
        let policy = "[channels.web.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n\
                      [channels.web.\"alpha-x\"]\npolicy = \"manual\"\n\n";
        let (code, printed) = Scratch::of(policy).check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("[channels.web.alpha-x]"), "{printed}");

        let s = preview(
            "alpha/*",
            "alchemy = { stage = \"p-{{channel_slug}}\", stack = \"web\" }",
        );
        let shown = |s: &Scratch| {
            let (code, printed) = s.check();
            assert_eq!(code, render::OK, "{printed}");
            let filled = printed.lines().filter(|line| line.contains(" for "));
            filled.map(str::to_string).collect::<Vec<_>>()
        };
        assert_eq!(shown(&s), [""; 0], "no bolt stands");
        let repo = git2::Repository::open(s.dir.path()).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        for branch in ["docs", "bolt/reads/the-store", "bolt/z"] {
            repo.branch(branch, &head, false).unwrap();
        }
        assert_eq!(
            shown(&s),
            ["    stage is p-alpha-reads-the-store-e068a938 for bolt/reads/the-store"]
        );
        let (_, document) = check_in(&s.at(), &["check", "--json"]);
        assert!(!document.contains("bolt/reads"), "{document}");
    }

    // Requirement: timber check refuses a gate on a channel pattern

    /// No channel is in force by the pattern, so nothing else of the check asks
    /// its table's policy.
    #[test]
    fn a_gate_on_a_pattern_is_refused_before_it_lands() {
        let of = |line: &str| {
            Scratch::of(&format!(
                "[signers.laptop]\n\
                 workflow = \"https://github.com/acme/web/.github/workflows/timber.yml\"\n\
                 kinds = [\"provenance\"]\n\n\
                 [channels.web.\"alpha/*\"]\nbranches = \"bolt/*\"\n{line}\n"
            ))
            .check()
        };
        for (line, named) in [
            (BY_LAPTOP.trim_end(), "require"),
            ("policy = \"manual\"", "policy"),
            ("promotes_from = \"beta\"", "promotes_from"),
            ("approvers = [\"@leads\"]", "approvers"),
            ("prereleases = false", "prereleases = false"),
        ] {
            let (code, printed) = of(line);
            assert_eq!(code, render::UNREADABLE, "{line}: {printed}");
            let named = format!("[channels.web.\"alpha/*\"] names {named}");
            assert!(printed.contains(&named), "{printed}");
        }
        for line in ["prereleases = true", "policy = \"auto\"", ""] {
            let (code, printed) = of(line);
            assert_eq!(code, render::OK, "{line}: {printed}");
        }
    }

    // Requirement: timber check refuses a preview at a place that is not its own

    /// `web`'s `preview`, which follows `follows` with the target `target`,
    /// where each bolt moves a channel of its own.
    fn preview(follows: &str, target: &str) -> Scratch {
        Scratch::of(&format!(
            "[channels.web.\"alpha/*\"]\nbranches = \"bolt/*\"\nprereleases = true\n\n\
             [installations.web.preview]\nchannel = \"{follows}\"\ntarget.{target}\n"
        ))
    }

    #[test]
    fn a_preview_of_each_bolt_at_one_place_is_refused_before_it_lands() {
        const SITE: &str = "cloudflare_workers = { folder = \"site\" }";
        let (code, printed) = preview("alpha/*", SITE).check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
        for named in [
            "web/preview follows alpha/*",
            "the Worker that the Wrangler configuration in site names",
            "an adapter whose setting for the place holds {{channel_slug}}",
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        let (code, printed) = preview("beta", SITE).check();
        assert_eq!(code, render::OK, "{printed}");

        let (code, printed) = preview("alpha/*", "alchemy = { stage = \"preview\" }").check();
        assert_eq!(code, render::REFUSED, "{printed}");
        for named in [
            "the stage preview of the stack web",
            "write {{channel_slug}} in its stage",
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        // Alchemy takes no `/` in a stage, so the true name is no way on.
        let slashed = "alchemy = { stage = \"preview-{{channel}}\" }";
        let (code, printed) = preview("alpha/*", slashed).check();
        assert_eq!(code, render::REFUSED, "{printed}");
        for named in ["preview-alpha/x", "write {{channel_slug}} in its stage"] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        let apart = "alchemy = { stage = \"preview-{{channel_slug}}\" }";
        let (code, printed) = preview("alpha/*", apart).check();
        assert_eq!(code, render::OK, "{printed}");
    }

    /// `web`'s `live` follows `beta` with the target `live`, and `preview`
    /// follows `follows`, one channel among them, with the target `previews`.
    fn beside_live(live: &str, follows: &str, previews: &str) -> (i32, String) {
        Scratch::of(&format!(
            "[channels.web.\"alpha/*\"]\nbranches = \"bolt/*\"\nprereleases = true\n\n\
             [channels.web.\"alpha/x\"]\nprereleases = true\n\n\
             [installations.web.live]\nchannel = \"beta\"\ntarget.{live}\n\n\
             [installations.web.preview]\nchannel = \"{follows}\"\ntarget.{previews}\n"
        ))
        .check()
    }

    /// The places are compared, never the way that a setting or a channel is
    /// written.
    #[test]
    fn a_preview_where_another_installation_is_is_refused_however_it_is_written() {
        let site = "cloudflare_workers = { folder = \"site\" }";
        let same_site = "cloudflare_workers = { folder = \"./site/\" }";
        let stage = |name: &str| format!("alchemy = {{ stage = \"{name}\" }}");
        let of_stack = |stage: &str, stack: &str, folder: &str| {
            format!(
                "alchemy = {{ stage = \"{stage}\", stack = \"{stack}\", folder = \"{folder}\" }}"
            )
        };
        for (live, follows, previews) in [
            (site.to_string(), "alpha/x", same_site.to_string()),
            (stage("next"), "alpha/x", stage("next")),
            (stage("alpha-x"), "alpha/x", stage("{{channel_slug}}")),
            (stage("alpha-x"), "alpha/*", stage("{{channel_slug}}")),
            // The deploy never reads `stack`, so another one is no other place.
            (stage("next"), "alpha/x", of_stack("next", "other", ".")),
            (stage("next"), "alpha/x", of_stack("next", "other", "./")),
            // Two programs can name one stack.
            (stage("next"), "alpha/x", of_stack("next", "web", "infra")),
        ] {
            let (code, printed) = beside_live(&live, follows, &previews);
            assert_eq!(code, render::REFUSED, "{live} and {previews}: {printed}");
            let of = format!("web/preview follows {follows}");
            for named in [
                of.as_str(),
                "where web/live is, which follows beta",
                "a preview never goes out over another installation",
            ] {
                assert!(printed.contains(named), "{named} is not in {printed}");
            }
        }
        let other = "cloudflare_workers = { folder = \"previews\" }";
        for (live, follows, previews) in [
            (site.to_string(), "alpha/x", other.to_string()),
            (stage("live"), "alpha/*", stage("p-{{channel_slug}}")),
            (stage("next"), "alpha/x", of_stack("next", "other", "infra")),
            // `beta` is no preview, so what it shares is its author's to say.
            (site.to_string(), "beta", site.to_string()),
        ] {
            let (code, printed) = beside_live(&live, follows, &previews);
            assert_eq!(code, render::OK, "{live} and {previews}: {printed}");
        }
    }

    // Requirement: timber check passes no policy that would be refused in
    // force

    /// Provenance by `laptop`, whom a file names as a signer or, wrongly, does not.
    const BY_LAPTOP: &str = "require = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";

    #[test]
    fn a_part_that_no_apply_reads_is_refused_where_it_would_be_in_force() {
        for (text, named) in [
            (format!("[layout]\n{BY_LAPTOP}"), ["[layout]", "laptop"]),
            (format!("[upstream]\n{BY_LAPTOP}"), ["[upstream]", "laptop"]),
            (
                format!("[channels.web.edge]\npolicy = \"manual\"\n{BY_LAPTOP}"),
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

    /// One run names every wrong part, each wrong channel that nothing
    /// follows among them, and a wrong channel hides no other.
    #[test]
    fn each_wrong_channel_that_nothing_follows_is_named_in_one_run() {
        let channel =
            |name: &str| format!("[channels.web.{name}]\npolicy = \"manual\"\n{BY_LAPTOP}\n");
        let (code, printed) = Scratch::of(&format!(
            "[layout]\n{BY_LAPTOP}\n[upstream]\n{BY_LAPTOP}\n{}{}",
            channel("edge"),
            channel("night")
        ))
        .check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let tables = [
            "[layout]",
            "[upstream]",
            "[channels.web.edge]",
            "[channels.web.night]",
        ];
        for table in tables {
            let line = format!("{POLICY_FILE}: {table}");
            let told = printed.lines().filter(|l| l.starts_with(&line)).count();
            assert_eq!(told, 1, "{table}\n{printed}");
        }
        assert_eq!(printed.lines().count(), tables.len(), "{printed}");
    }

    /// What a read of the policy in force refuses of `text`: every answer
    /// that a command asks of it, at a revision whose other files are each
    /// `held`.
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
        let in_force = channels.iter().flat_map(|channels| &channels.in_force);
        let audiences = [Audience::Acceptance, Audience::Layout, Audience::Upstream]
            .into_iter()
            .chain(in_force.map(|c| Audience::Channel(c.channel.clone())));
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
            read.tools_told().map(drop),
        ]);
        answers
            .into_iter()
            .filter_map(Result::err)
            .filter(|not| !matches!(not, SeamError::Absent(_)))
            .collect()
    }

    /// Each wrong policy file of the reader's own cases that a read of the
    /// policy in force refuses is refused by the check, in the same words.
    /// The cases that it does not refuse are those of a fragment of their
    /// own.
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
            if code == render::OK {
                hidden.push(format!("{name} passes"));
            }
            for not in refused {
                let said = match &not {
                    SeamError::Unreadable(u) => u.said.clone().unwrap_or_default(),
                    not => words(POLICY_FILE, not),
                };
                for line in said.lines().filter(|line| !printed.contains(line)) {
                    hidden.push(format!("{name}: {line}\n  told {printed}"));
                }
            }
        }
        assert!(judged > 100, "{judged} cases judged");
        assert!(hidden.is_empty(), "{}", hidden.join("\n"));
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

    // Requirement: timber check names each variable that a definition mentions
    // and no run of it sees

    #[test]
    fn a_variable_that_no_run_sees_is_warned_of_until_the_installation_names_it() {
        let of = |more: &str| {
            Scratch::of(&format!(
                "[adapters.fly]\nat_revision = true\napply = [[\"sh\", \"-c\", \"flyctl deploy $FLY_REGION\"]]\n\n{}",
                live(&format!("target.fly = {{ {more} }}"))
            ))
            .check()
        };
        let (code, printed) = of("");
        assert_eq!(code, render::OK, "{printed}");
        let warned = printed.lines().last().unwrap();
        assert!(warned.starts_with("warning: [adapters.fly]"), "{printed}");
        assert!(warned.contains("pass_env = [\"FLY_REGION\"]"), "{printed}");
        let (code, printed) = of("pass_env = [\"FLY_REGION\"]");
        assert_eq!(code, render::OK, "{printed}");
        assert!(!printed.contains("warning"), "{printed}");
    }

    // Requirement: timber check warns of an own adapter that names no state

    #[test]
    fn an_own_adapter_that_says_nothing_of_its_state_is_warned_of() {
        for (says, warned) in [
            ("", true),
            ("at_revision = false\n", true),
            ("at_revision = true\n", false),
            ("state = \"kept\"\n", false),
        ] {
            let (code, printed) = Scratch::of(&format!(
                "[adapters.fly]\n{says}apply = [[\"flyctl\", \"deploy\"]]\n\n{}",
                live("target.fly = {}")
            ))
            .check();
            assert_eq!(code, render::OK, "{printed}");
            let line = printed.lines().find(|line| line.starts_with("warning: "));
            assert_eq!(line.is_some(), warned, "{says}: {printed}");
            for words in ["[adapters.fly]", "state", "packages", "at_revision = true"] {
                assert!(line.is_none_or(|line| line.contains(words)), "{printed}");
            }
        }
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

    // Requirement: timber check warns where the remote's default branch is
    // another than main

    /// The checkout's `remote`, whose copy names `default` as its default
    /// branch and holds each of `branches`; nothing answers at its address.
    fn copied(s: &Scratch, remote: &str, default: Option<&str>, branches: &[&str]) {
        let repo = git2::Repository::open(s.at()).unwrap();
        repo.remote(remote, "https://127.0.0.1:1/acme/web").unwrap();
        let head = git2::Oid::from_str(s.head.as_str()).unwrap();
        let copy = |name: &str| format!("refs/remotes/{remote}/{name}");
        for branch in branches {
            repo.reference(&copy(branch), head, true, "").unwrap();
        }
        if let Some(default) = default {
            repo.reference_symbolic(&copy("HEAD"), &copy(default), true, "")
                .unwrap();
        }
    }

    #[test]
    fn a_default_branch_that_is_not_main_is_warned_of_and_refuses_nothing() {
        for remote in ["origin", "upstream"] {
            let s = Scratch::of("");
            copied(&s, remote, Some("develop"), &["develop", "main"]);
            let (code, printed) = s.check();
            assert_eq!(code, render::OK, "{printed}");
            let warning = format!(
                "Timber makes no version of main here. develop is the remote's default branch, \
                 so its policy decides. To release from main, make main the remote's default \
                 branch. That is what this clone last read of {remote}: git remote set-head \
                 {remote} --auto reads it again."
            );
            assert_eq!(
                printed.lines().last(),
                Some(format!("warning: {warning}").as_str())
            );
            let (code, printed) = check_in(&s.at(), &["check", "--json"]);
            assert_eq!(code, render::OK, "{printed}");
            let printed: Value = serde_json::from_str(&printed).unwrap();
            assert_eq!(printed["warnings"], json!([warning]));
            assert_eq!(printed["refusals"], json!([]));
        }
    }

    #[test]
    fn a_default_branch_is_warned_of_beside_a_refusal_whose_exit_stands() {
        let s = Scratch::of(&live(JENKINS));
        copied(&s, "origin", Some("develop"), &["develop", "main"]);
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert_eq!(printed.lines().count(), 2, "{printed}");
        assert!(printed.contains("\nwarning: "), "{printed}");
    }

    #[test]
    fn a_default_branch_that_is_main_or_not_known_is_not_warned_of() {
        let silent = |s: &Scratch| {
            let (code, printed) = s.check();
            assert_eq!(code, render::OK, "{printed}");
            assert!(!printed.contains("warning"), "{printed}");
            let (_, printed) = check_in(&s.at(), &["check", "--json"]);
            assert!(!printed.contains("warnings"), "{printed}");
        };
        silent(&Scratch::of(""));
        for (default, branches) in [
            (Some("main"), &["develop", "main"][..]),
            (None, &["develop", "main"][..]),
        ] {
            let s = Scratch::of("");
            copied(&s, "origin", default, branches);
            silent(&s);
        }
        // Several remotes and no origin: none of them is the one.
        let s = Scratch::of("");
        copied(&s, "one", Some("develop"), &["develop", "main"]);
        copied(&s, "two", Some("develop"), &["develop", "main"]);
        silent(&s);
        // No branch main: nothing is released from it.
        let s = Scratch::of("");
        copied(&s, "origin", Some("trunk"), &["trunk"]);
        let repo = git2::Repository::open(s.at()).unwrap();
        let mut main = repo.find_branch("main", git2::BranchType::Local).unwrap();
        main.rename("trunk", true).unwrap();
        silent(&s);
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

    // Requirement: The policy asks no verdict of a check that makes no file

    /// A file whose tasks moon's projects inherit.
    const INHERITED: &str = ".moon/tasks/all/node.yml";

    /// moon's files of a repository whose project `web` has `dist`, which
    /// makes the output, `docs`, which makes a file that is no output, and
    /// `lint` and the inherited `test`, which make none.
    fn put_moon(s: &Scratch) {
        s.put(".moon/workspace.yml", "projects:\n  web: 'site'\n");
        s.put(INHERITED, "tasks:\n  test:\n    command: 'test'\n");
        s.put(
            "site/moon.yml",
            "tasks:\n  dist:\n    command: 'tar'\n    outputs: ['web.tar.gz']\n  \
             docs:\n    command: 'docs'\n    outputs: ['docs']\n  \
             lint:\n    command: 'lint'\n",
        );
        s.put(
            gates::SLUICE_FILE,
            &format!("[tests]\nrunner = \"moon\"\n\n{GATES}"),
        );
    }

    /// [`ACCEPTS`] with the verdict of `check` too.
    fn accepts_too(check: &str) -> String {
        ACCEPTS.replace(
            "signers = [\"sluice\"] },\n]",
            &format!(
                "signers = [\"sluice\"] }},\n  {{ kind = \"verdict\", check = \"{check}\", \
                 signers = [\"sluice\"] }},\n]"
            ),
        )
    }

    #[test]
    fn a_verdict_of_a_check_that_makes_no_file_is_refused_with_the_way_on() {
        let s = Scratch::of(&accepts_too("web:lint"));
        put_moon(&s);
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(
            printed,
            ".config/timber.toml: [acceptance]: requires { kind = \"verdict\", check = \
             \"web:lint\" }, and web:lint makes no file, so no landing names a signed result of \
             it and no release carries one: take that line out, since the merge queue has judged \
             web:lint already, before the landing \
             (timber-carries-sluices-signed-results-into-its-store)\n"
        );
    }

    #[test]
    fn a_verdict_of_a_check_that_makes_a_file_that_is_no_output_is_not_refused() {
        let s = Scratch::of(&accepts_too("web:docs"));
        put_moon(&s);
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    #[test]
    fn a_verdict_of_a_check_that_timber_cannot_read_is_unreadable_as_such() {
        let s = Scratch::of(&accepts_too("web:lint"));
        put_moon(&s);
        let queue = format!("[tests]\nrunner = \"nextest\"\n\n{GATES}");
        s.put(gates::SLUICE_FILE, &queue);
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let begins = ".config/timber.toml: [acceptance]: requires { kind = \"verdict\", check = \
                      \"web:lint\" }, and timber cannot read whether web:lint makes files";
        assert!(printed.starts_with(begins), "{printed}");
        assert!(printed.contains("the runner nextest"), "{printed}");
        assert!(!printed.contains("makes no file"), "{printed}");
    }

    /// The channel `stable` of `web`, which requires the verdict of `check`.
    fn stable_asks(check: &str) -> String {
        format!(
            "{ACCEPTS}[channels.web.stable]\nrequire = [{{ kind = \"verdict\", check = \
             \"{check}\", signers = [\"sluice\"] }}]\n"
        )
    }

    /// `args` over `policy` landed with moon's files, its landing saying
    /// `results`: what it printed, its exit and what the drive store recorded.
    fn asked_over(policy: &str, results: LandedResults, args: &[&str]) -> (i32, String, Fakes) {
        let mut s = Scratch::of(policy);
        put_moon(&s);
        s.land(&[
            POLICY_FILE,
            gates::SLUICE_FILE,
            ".moon/workspace.yml",
            INHERITED,
            "site/moon.yml",
        ]);
        // The history that a publish claims its tag in: the checkout itself.
        let repo = git2::Repository::open(s.at()).unwrap();
        repo.remote("origin", s.at().to_str().unwrap()).unwrap();
        let fakes = Fakes::new();
        fakes.landing.land(&Branch::new(MAIN), &s.head);
        fakes.landing.results(&s.head, results);
        let args: Vec<&str> = args
            .iter()
            .map(|arg| if *arg == "HEAD" { s.head.as_str() } else { arg })
            .collect();
        let (code, printed) = over(&s, &fakes, &args);
        (code, printed.replace(s.head.as_str(), "HEAD"), fakes)
    }

    const PUBLISH: [&str; 2] = ["publish", "HEAD"];

    /// With no revision too, before the publish and so before any move.
    #[test]
    fn publish_of_a_branch_refuses_a_verdict_that_no_landing_gives() {
        for policy in [accepts_too("web:lint"), stable_asks("web:lint")] {
            let (code, printed, fakes) = asked_over(&policy, LandedResults::OfOthers, &["publish"]);
            assert_eq!(code, render::REFUSED, "{printed}");
            assert!(printed.contains("web:lint makes no file"), "{printed}");
            assert!(
                !printed.contains("the reports"),
                "a move was made: {printed}"
            );
            assert!(fakes.store.calls().is_empty(), "the store was asked");
        }
    }

    #[test]
    fn a_publish_refuses_a_verdict_that_no_landing_gives_before_it_writes() {
        for (policy, entry, check) in [
            (accepts_too("web:lint"), "[acceptance]", "web:lint"),
            (accepts_too("web:test"), "[acceptance]", "web:test"),
            (stable_asks("web:lint"), "channel web/stable", "web:lint"),
        ] {
            let (code, printed, fakes) = asked_over(&policy, LandedResults::OfOthers, &PUBLISH);
            assert_eq!(code, render::REFUSED, "{printed}");
            let line = format!(
                ".config/timber.toml at HEAD: {entry}: requires {{ kind = \"verdict\", check = \
                 \"{check}\" }}, and {check} makes no file"
            );
            assert!(printed.contains(&line), "{line} is not in {printed}");
            assert_eq!(fakes.drive_store.refusals_recorded().len(), 1);
            assert!(fakes.drive_store.policies_recorded().is_empty());
            assert!(fakes.drive_store.publishes_recorded().is_empty());
        }
    }

    #[test]
    fn a_publish_passes_over_what_a_landing_can_give() {
        let lint = LandedResult {
            check: Check::new("web:lint"),
            system: "linux-x64".into(),
            digest: Digest::of(b"a result"),
        };
        for (check, results) in [
            ("web:docs", LandedResults::OfOthers),
            ("web:lint", LandedResults::Before),
            ("web:lint", LandedResults::Named(vec![lint])),
        ] {
            let (_, printed, _) = asked_over(&accepts_too(check), results, &PUBLISH);
            assert!(
                !printed.contains("take that line out"),
                "{check}: {printed}"
            );
        }
    }

    #[test]
    fn a_move_refuses_a_verdict_that_no_landing_gives_of_its_own_channel_alone() {
        let policy = stable_asks("web:lint");
        let promote = |to| ["promote", "0.1.0", "--to", to, "--component", "web"];
        for args in [&promote("stable")[..], &["follow"], &["follow", "0.1.0"]] {
            let (code, printed, _) = asked_over(&policy, LandedResults::OfOthers, args);
            assert_eq!(code, render::REFUSED, "{args:?}: {printed}");
            let named = "channel web/stable: requires";
            assert!(printed.contains(named), "{args:?}: {printed}");
        }
        let (_, printed, _) = asked_over(&policy, LandedResults::OfOthers, &promote("edge"));
        assert!(!printed.contains("take that line out"), "{printed}");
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

    // Requirement: Cache entries are kept for at least 14 days

    /// The checkout has no policy of sluice's, and the rule holds there too.
    #[test]
    fn a_cache_kept_for_less_than_14_days_is_refused() {
        let s = Scratch::of("[cache]\nexpire_after = \"13d\"\n");
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(printed.lines().count(), 1, "{printed}");
        let start = format!("{POLICY_FILE}: [cache]: expire_after = \"13d\" ");
        assert!(printed.starts_with(&start), "{printed}");
        assert!(printed.contains("write \"14d\" or more"), "{printed}");

        for passes in ["[cache]\nexpire_after = \"14d\"\n", ""] {
            let (code, printed) = Scratch::of(passes).check();
            assert_eq!(code, render::OK, "{passes}: {printed}");
        }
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

    // Requirement: The GitHub profile alone writes the workflow

    /// The policy names every part that the text is made from, and the file
    /// that `timber init actions` writes of it is the one the check wants.
    #[test]
    fn init_actions_and_the_check_read_one_text() {
        let policy = format!(
            "[workflow]\naction = \"80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b\"\n\n{}\
             [channels.web.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n{}",
            secrets("\"access_token\""),
            a_release_and_a_site(IN_A_JOB)
        );
        let s = Scratch::of(&policy);
        let _ = fs::remove_file(s.at().join(WORKFLOW));

        let mut fakes = Fakes::new();
        let release = fakes.target(&TargetProfile::new("github_release"));
        release.credentials(&InstallationName::new("github"), ["GITHUB_TOKEN"]);
        release.credentials_given_by(AppliedBy::Ci("github-actions".into()));
        let site = fakes.target(&TargetProfile::new("cloudflare_workers"));
        site.credentials(&InstallationName::new("live"), ["CF_SITES"]);
        let (code, printed) = over(&s, &fakes, &["init", "actions"]);
        assert_eq!(code, render::OK, "{printed}");
        let written = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();
        for held in [
            "'bolt/**'",
            "timber-action@80a7b3ab",
            "TIMBER_SIGN_IN_ACCESS_TOKEN",
            "GITHUB_TOKEN: ${{ github.token }}",
        ] {
            assert!(written.contains(held), "{held} is not in\n{written}");
        }

        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    // Requirement: A checkout that needs timber.yml holds it

    const PUBLISH_ON_GITHUB: &str = "[publish]\nruns = { ci = \"github-actions\" }\n";

    const PUBLISH_BY_A_CLOCK: &str = "[publish]\nruns = { schedule = \"launchd\" }\n";

    /// `timber.yml` is the one that the policy's publish gives: a change of
    /// `[publish]` alone has it written anew.
    #[test]
    fn publish_moved_from_github_refuses_the_workflow_that_a_push_runs() {
        let s = Scratch::of(PUBLISH_ON_GITHUB);
        assert_eq!(s.check().0, render::OK);
        let on_github = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();

        write(&s.at(), WEB);
        assert_eq!(s.check().0, render::OK, "a policy that names nothing");

        write(&s.at(), &format!("{WEB}{PUBLISH_BY_A_CLOCK}"));
        let (code, printed) = s.check();
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(
            printed.starts_with(".github/workflows/timber.yml: on.push"),
            "{printed}"
        );
        s.write_workflow();
        assert_ne!(
            fs::read_to_string(s.at().join(WORKFLOW)).unwrap(),
            on_github
        );
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    #[test]
    fn publish_on_github_needs_the_workflow_and_a_publish_elsewhere_does_not() {
        for (policy, needs) in [
            (PUBLISH_ON_GITHUB, true),
            (PUBLISH_BY_A_CLOCK, false),
            ("", false),
        ] {
            let s = Scratch::of(policy);
            fs::remove_file(s.at().join(WORKFLOW)).unwrap();
            let (code, printed) = s.check();
            if !needs {
                assert_eq!(code, render::OK, "{printed}");
                continue;
            }
            assert_eq!(code, render::REFUSED, "{printed}");
            for named in [WORKFLOW, "[publish]", "timber init actions"] {
                assert!(printed.contains(named), "{named} is not in {printed}");
            }
        }
    }

    /// A `[publish]` that cannot be read is refused in the reader's words, on
    /// a line of its own.
    #[test]
    fn publish_that_cannot_be_read_is_refused_naming_its_key() {
        let s = Scratch::of("[publish]\nruns = { preview = \"sluice\" }\n");
        let (code, printed) = s.check();
        assert_eq!(code, render::UNREADABLE, "{printed}");
        for named in ["[publish]", "runs.preview"] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert_eq!(printed.lines().count(), 1, "{printed}");
    }

    /// `b-c` of `a` and `c` of `a-b`, which join into one name, each run by
    /// `runs`, landed in a checkout that holds a `timber.yml`.
    fn of_one_joined_name(runs: &str) -> Scratch {
        let component = |name: &str| {
            format!("[[component]]\nname = \"{name}\"\noutputs = []\npaths = [\"{name}/**\"]\nprefix = \"{name}-v\"\n\n")
        };
        let installed = |component: &str, name: &str| {
            format!(
                "[installations.{component}.{name}]\nchannel = \"stable\"\n\
                 runs = {{ {runs} }}\n\
                 target.cloudflare_workers = {{ folder = \"site\" }}\n\n"
            )
        };
        let mut s = Scratch::of("");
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
        s.land(&[POLICY_FILE]);
        s
    }

    #[test]
    fn two_installations_of_one_name_in_ci_are_refused_as_the_workflow_refuses_them() {
        let (code, printed) = of_one_joined_name(IN_A_JOB).check();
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
             target.github_release = {{ files = [\"web.tar.gz\"], credential = \"GITHUB_TOKEN\" }}\n\n{}",
            live("runs = { ci = \"github-actions\" }\ntarget.cloudflare_workers = { folder = \"site\", credentials = { CLOUDFLARE_API_TOKEN = \"CF_SITES\" } }")
        )
    }

    const IN_A_JOB: &str = "ci = \"github-actions\"";

    const ON_A_HOST: &str = "kind = \"timber/apply\"";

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
        let policy = a_release_and_a_site(ON_A_HOST);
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

    // Requirement: A release's table holds the adapter's settings and an
    // installation's keys

    /// The refusal of the policy by `timber check` over `cli` and its release
    /// table of `github` with `keys`, which names `cli`'s `github` and each of
    /// `named`.
    fn release_refused(keys: &str, named: &[&str]) {
        let (code, printed) = Scratch::of(&release_of_cli(keys)).check();
        assert_ne!(code, render::OK, "{printed}");
        let refused = printed.lines().next().unwrap();
        assert!(refused.starts_with(".config/timber.toml: "), "{printed}");
        for named in ["github of cli"].iter().chain(named) {
            assert!(refused.contains(named), "{named}: {printed}");
        }
    }

    /// The component `cli`, whose release `github` makes with `keys`.
    fn release_of_cli(keys: &str) -> String {
        format!(
            "[[component]]\nname = \"cli\"\noutputs = [\"cli.tar.gz\"]\npaths = [\"cli/**\"]\n\
             prefix = \"cli-v\"\nprojections = {{ \"cli.tar.gz\" = \"file\" }}\n\n\
             [build.outputs.\"cli.tar.gz\"]\ntask = \"cli:dist\"\n\n\
             [integrations.github.releases.cli]\nchannel = \"stable\"\n{keys}\n"
        )
    }

    /// It takes the job's own token, so the policy names no `[secrets]`.
    #[test]
    fn integration_of_github_passes_with_no_secrets() {
        let s = Scratch::of(&release_of_cli("files = [\"cli.tar.gz\"]"));
        let written = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();
        assert!(written.contains("TIMBER_GITHUB_TOKEN"), "{written}");
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
    }

    #[test]
    fn integration_with_a_misspelled_setting_is_refused_naming_it() {
        release_refused(
            "file = [\"cli.tar.gz\"]",
            &["file", "files", "draft", "credential"],
        );
    }

    #[test]
    fn integration_with_the_old_name_of_files_is_refused_naming_both() {
        release_refused("assets = [\"cli.tar.gz\"]", &["assets", "files"]);
    }

    #[test]
    fn integration_that_a_kind_runs_is_refused_with_no_credential() {
        release_refused("runs = { kind = \"timber/apply\" }", &["credential"]);
    }

    // Requirement: Apply reads the whole policy first, as timber check does

    /// `timber apply live` in the checkout of `s`, as [`over`] runs it: the
    /// exit code and the document.
    fn apply(s: &Scratch, fakes: &Fakes) -> (i32, String) {
        over(s, fakes, &["apply", "live", "--component", "web", "--json"])
    }

    /// `args` as the command line runs them in the checkout of `s`, over
    /// `fakes`, the real policy file and the GitHub profile's words, git
    /// answered in the process: the exit code and what it printed.
    fn over(s: &Scratch, fakes: &Fakes, args: &[&str]) -> (i32, String) {
        run_in(s, &Ok(bound(s, fakes, |_| ())), args)
    }

    /// The binding of [`over`], in which `bind` binds what else a test needs.
    fn bound(s: &Scratch, fakes: &Fakes, bind: impl FnOnce(&mut Seams)) -> Binding {
        let mut seams = fakes.seams();
        seams.policy = Box::new(PolicyFile::new(s.at()));
        seams.ci = WORDS;
        bind(&mut seams);
        let origin =
            git2::Repository::open(s.at()).is_ok_and(|repo| repo.find_remote("origin").is_ok());
        Binding {
            state: None,
            drive: crate::profiles::drive_store::drive::open::local(),
            seams,
            store: Source::new(Seam::Store, "layout /srv/timber/layout"),
            signer: Some(SignerId::new("host")),
            trust: vec![],
            upstreams: Default::default(),
            landing_remote: origin.then(|| "origin".into()),
            landing_profile: None,
            shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
            merges: std::sync::Arc::new(timber_fakes::FakeTreeMerge::default()),
        }
    }

    /// `args` as the command line runs them in the checkout of `s` over
    /// `binding`: the exit code and what it printed.
    fn run_in(s: &Scratch, binding: &SeamResult<Binding>, args: &[&str]) -> (i32, String) {
        let args = std::iter::once("timber").chain(args.iter().copied());
        let cli = Cli::try_parse_from(args).unwrap();
        let _git = crate::profiles::landing::checkout::git();
        let mut out = Vec::new();
        let code = crate::run(&cli, binding, &s.at(), &mut out);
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
    /// target was asked to apply it. `set` sets what else the test needs of
    /// the fakes, such as the credentials that the target names and the
    /// address kept.
    fn applied(s: &Scratch, set: impl FnOnce(&Fakes, &FakeTarget)) -> (i32, String, bool) {
        applied_bound(s, |fakes, target, _| set(fakes, target))
    }

    /// [`applied`], in which `set` binds what else the test needs too.
    fn applied_bound(
        s: &Scratch,
        set: impl FnOnce(&Fakes, &FakeTarget, &mut Seams),
    ) -> (i32, String, bool) {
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
            meta: meta.clone(),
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
        // The build record carries the pass of `web:dist` that the acceptance
        // asks of what a check built.
        let build = BuildId::new("b7e1");
        let passed = [("web:dist", Outcome::Pass)];
        let result = ran(s.head.as_str(), build.as_str(), &passed);
        let provenance = Provenance {
            output: OutputName::new("web.tar.gz"),
            ecosystem: meta.ecosystem().clone(),
            name: meta.name().clone(),
            version: version.clone(),
            outcome: Outcome::Pass,
            made_by: None,
            executor: None,
            carried: vec![Carried {
                found: Found {
                    seam: Seam::Landing,
                    revision: s.head.clone(),
                    at: "the landing's record".into(),
                },
                check: Check::new("web:dist"),
                build: build.clone(),
                outcome: Outcome::Pass,
                signer: SignerId::new("sluice"),
                envelope: signed_by("sluice", result),
            }],
        };
        let origin = Origin {
            address: Some(timber_fakes::address()),
            branch: Some(Branch::new(MAIN)),
        };
        let provenance = provenance
            .claim(digest.clone(), s.head.clone(), build)
            .naming(&origin, Some(&web));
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
            asker: Asker::Ci,
            cause: Some(Cause::Publish {
                revision: s.head.clone(),
                index: index.clone(),
            }),
            executor: None,
            policy: Satisfied {
                revision: s.head.clone(),
                claims: vec![],
            },
            at: 1_793_000_000,
        };
        let moved = job.sign(&moved.claim(s.head.clone()), &main).unwrap();
        let live = InstallationName::new("live");
        fakes.drive_store.declares(&[(&web, &live, &beta)]);
        let channel = ChannelId::new(Some(web), beta);
        fakes.drive_store.append(&channel, &moved, None).unwrap();

        let binding = Ok(bound(s, &fakes, |seams| set(&fakes, &target, seams)));
        let args = ["apply", "live", "--component", "web", "--json"];
        let (code, printed) = run_in(s, &binding, &args);
        let answer: Value = serde_json::from_str(&printed).unwrap();
        let mut named = printed.replace(s.head.as_str(), "HEAD");
        for id in ["start", "run"] {
            let given = answer[id].as_str().expect("a run began");
            named = named.replace(given, id);
        }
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

        let (code, printed, asked) = applied(&breaks, |_, _| ());
        assert_eq!(code, render::OK, "{printed}");
        assert!(asked, "the target applied nothing: {printed}");
        assert_eq!((code, printed, asked), applied(&kept, |_, _| ()));
    }

    // Requirement: The refusal of a key's place is held word for word

    /// Holds that `printed`, a command's document, refuses in `sentence`,
    /// the whole of it.
    fn refuses_in(printed: &str, sentence: &str) {
        let said = format!("\"said\": \"{sentence}\"");
        assert!(printed.contains(&said), "{said} is not in\n{printed}");
    }

    /// `timber check` and `timber apply live` over one policy with no
    /// `[secrets]`, whose `web/live` reads a key and is run by `runs`, each
    /// refused in `sentence`.
    fn no_store_is_refused_in(runs: &str, sentence: &str) {
        let s = Scratch::of(&live(&format!(
            "runs = {{ {runs} }}\ntarget.cloudflare_workers = {{ folder = \"site\", \
             credentials = {{ CLOUDFLARE_API_TOKEN = \"CF_SITES\" }} }}"
        )));
        let (code, printed) = check_in(&s.at(), &["check", "--json"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        refuses_in(&printed, sentence);

        let mut fakes = Fakes::new();
        fakes.landing.land(&Branch::new(MAIN), &s.head);
        let target = fakes.target(&TargetProfile::new("cloudflare_workers"));
        target.credentials(&InstallationName::new("live"), ["CF_SITES"]);
        let (code, printed) = apply(&s, &fakes);
        assert_eq!(code, render::REFUSED, "{printed}");
        refuses_in(&printed, sentence);
    }

    #[test]
    fn refusal_words_no_store_in_a_job() {
        no_store_is_refused_in(
            IN_A_JOB,
            "web/live reads a key, and the policy holds no [secrets], which says where its keys are: write [secrets] with store, their address, and sign_in, the names of what opens it, land it, and run timber init on a machine that is signed in to GitHub",
        );
    }

    #[test]
    fn refusal_words_no_store_on_a_host() {
        no_store_is_refused_in(
            ON_A_HOST,
            "web/live reads a key, and the policy holds no [secrets], which says where its keys are: write [secrets] with store, their address, and sign_in, the names of what opens it, land it, and run timber init on the machine that applies it",
        );
    }

    /// `timber apply live`, `runs` running it, whose key the policy says is
    /// at `vault://b/web-live` and for which `kept` is kept, refused in
    /// `sentence`.
    fn the_address_is_refused_in(runs: &str, kept: Option<&str>, sentence: &str) {
        let s = Scratch::of(&format!(
            "{ACCEPTS}[secrets]\nstore = \"vault://b/{{installation}}\"\nsign_in = []\n\n\
             {APPLIED}runs = {{ {runs} }}\n"
        ));
        let (code, printed, asked) = applied(&s, |fakes, target| {
            target.credentials(&InstallationName::new("live"), ["CF_SITES"]);
            if let Some(kept) = kept {
                fakes.kept.keep("web/live", kept);
            }
        });
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(!asked, "the target applied: {printed}");
        refuses_in(&printed, sentence);
    }

    #[test]
    fn refusal_words_address_none_kept_in_a_job() {
        the_address_is_refused_in(
            IN_A_JOB,
            None,
            "the policy says that the keys of web/live are at vault://b/web-live, and GitHub keeps none for it: check that address, and run timber init on a machine that is signed in to GitHub, which keeps it",
        );
    }

    #[test]
    fn refusal_words_address_another_kept_in_a_job() {
        the_address_is_refused_in(
            IN_A_JOB,
            Some("vault://a/web-live"),
            "the policy says that the keys of web/live are at vault://b/web-live, and the one kept where it runs is vault://a/web-live: check that address, and run timber init on a machine that is signed in to GitHub, which keeps it",
        );
    }

    #[test]
    fn refusal_words_address_none_kept_on_a_host() {
        the_address_is_refused_in(
            ON_A_HOST,
            None,
            "the policy says that the keys of web/live are at vault://b/web-live, and this machine keeps none for it: check that address, and run timber init on this machine, which keeps it",
        );
    }

    // Requirement: The refusal of one joined name is held word for word

    /// `args` over the landed policy of `s`, refused in `sentence`.
    fn the_policy_is_refused_in(s: &Scratch, args: &[&str], sentence: &str) {
        let fakes = Fakes::new();
        fakes.landing.land(&Branch::new(MAIN), &s.head);
        let (code, printed) = over(s, &fakes, args);
        assert_eq!(code, render::REFUSED, "{args:?}: {printed}");
        refuses_in(&printed, sentence);
    }

    #[test]
    fn refusal_words_one_joined_name_in_jobs() {
        let sentence = "the installation b-c of a and installation c of a-b join into one name, a-b-c, whatever its case, and would share one place for their keys and one on GitHub: name them apart";
        let s = of_one_joined_name(IN_A_JOB);
        the_policy_is_refused_in(&s, &["init", "--json"], sentence);
        the_policy_is_refused_in(&s, &["init", "actions", "--json"], sentence);
        let (code, printed) = check_in(&s.at(), &["check", "--json"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        refuses_in(&printed, sentence);
    }

    #[test]
    fn refusal_words_one_joined_name_on_hosts() {
        the_policy_is_refused_in(
            &of_one_joined_name(ON_A_HOST),
            &["init", "--json"],
            "the installation b-c of a and installation c of a-b join into one name, a-b-c, whatever its case, and would share one place for their keys and one on GitHub: name them apart",
        );
    }

    // Requirement: A told tool says what credential the run of a deploy gives
    // it; The target fills in the job's token for a table with none

    /// The credentials of `web/live` as `timber init actions` and `timber
    /// init` each give them over the landed policy of `s`, the targets and
    /// the tools being timber's own as those commands bind them: the keys of
    /// its place, and those that are the job's own token. The first leaves
    /// the checkout's `timber.yml` as it is, and the second asks a person
    /// for nothing where there is no key.
    fn initialized(s: &Scratch) -> [(Vec<String>, Vec<String>); 2] {
        let _git = crate::profiles::landing::checkout::git();
        let fakes = Fakes::new();
        fakes.landing.land(&Branch::new(MAIN), &s.head);
        let own = |seams: &mut Seams| {
            let (targets, adapters) = bindings::targets_over_nothing(&s.at()).unwrap();
            seams.targets = targets;
            seams.adapters = Box::new(adapters);
            seams.tools = Box::new(bindings::tools_over_nothing());
        };
        let binding = Ok(bound(s, &fakes, own));
        let (code, printed) = run_in(s, &binding, &["init", "actions", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let answer: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(answer["value"]["written"], false, "{printed}");
        let live = &answer["value"]["installations"][0];
        let names = |key: &str| serde_json::from_value(live[key].clone()).unwrap();
        let actions = (names("credentials"), names("job_token"));

        let binding = bound(s, &fakes, own);
        let ask = timber_core::SetupAsk {
            branch: Branch::new(MAIN),
        };
        let history = binding.history(&s.at()).unwrap();
        let needs = timber_core::setup(&binding.seams, &history, &ask).unwrap();
        let [live] = needs.installations.as_slice() else {
            panic!("{needs:?}")
        };
        let given = live.credentials.clone().unwrap();
        let texts = |of: Vec<_>| of.iter().map(ToString::to_string).collect();
        let asks = World::new().asks_of(needs.installations.clone());
        assert_eq!(asks.is_empty(), given.keys.is_empty(), "{asks:?}");
        [actions, (texts(given.keys), texts(given.job_token))]
    }

    /// A policy that tells GitHub of each deploy of `web/live`, which a job
    /// runs: the job's own token tells it, and no command names a key.
    #[test]
    fn each_command_gives_the_jobs_token_to_what_tells_github() {
        let mut s = Scratch::of(&format!(
            "{ACCEPTS}{APPLIED}runs = {{ {IN_A_JOB} }}\naddress = \"https://web.example.com\"\n\n\
             [integrations.github]\ndeployments = true\n"
        ));
        s.put(gates::SLUICE_FILE, GATES);
        s.land(&[POLICY_FILE, gates::SLUICE_FILE]);
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
        let written = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();
        let line = format!("      {JOB_TOKEN}: ${{{{ github.token }}}}");
        assert_eq!(written.lines().filter(|l| *l == line).count(), 1);

        let token = (vec![], vec![JOB_TOKEN.to_string()]);
        assert_eq!(initialized(&s), [token.clone(), token]);

        let gh = StandIn::new("gh", |_| {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        });
        let mut credentials = None;
        let (code, printed, asked) = applied_bound(&s, |fakes, _, seams| {
            let name = CredentialName::of(JOB_TOKEN).unwrap();
            fakes
                .credentials
                .holds(&name, "the-jobs-token", "hmac-sha256:none");
            credentials = Some(fakes.credentials.clone());
            let (tellers, ..) = crate::profiles::tools::tests::tellers(&fakes.store);
            seams.tools = Box::new(tellers);
        });
        assert_eq!(code, render::OK, "{printed}");
        assert!(asked, "the target applied nothing: {printed}");
        assert!(!gh.calls().is_empty(), "GitHub was told nothing");
        let reads = credentials.unwrap().reads();
        assert_eq!(reads.len(), 1, "{reads:?}");
        assert_eq!(reads[0].place, None);
        assert_eq!(reads[0].names, [CredentialName::of(JOB_TOKEN).unwrap()]);
    }

    /// A policy with a `github_release` of the repository's own, whose table
    /// names no credential: its table is handed as written, so no command
    /// names a credential, and the workflow says nothing of a release's.
    #[test]
    fn each_command_gives_a_repositorys_own_release_nothing() {
        let own = APPLIED.replace(
            "target.cloudflare_workers = { folder = \"site\" }",
            "target.github_release = {}",
        );
        let mut s = Scratch::of(&format!(
            "{ACCEPTS}{own}runs = {{ {IN_A_JOB} }}\n\n\
             [adapters.github_release]\napply = [[\"gh\", \"release\", \"view\"]]\n"
        ));
        s.put(gates::SLUICE_FILE, GATES);
        s.land(&[POLICY_FILE, gates::SLUICE_FILE]);
        let (code, printed) = s.check();
        assert_eq!(code, render::OK, "{printed}");
        let written = fs::read_to_string(s.at().join(WORKFLOW)).unwrap();
        for absent in [JOB_TOKEN, "a GitHub release", "github.token"] {
            assert!(!written.contains(absent), "{absent} is in\n{written}");
        }

        assert_eq!(initialized(&s), [(vec![], vec![]), (vec![], vec![])]);

        let gh = StandIn::new("gh", |_| Ok(Ran::exited(0, "", "")));
        let mut credentials = None;
        let (_, printed, _) = applied_bound(&s, |fakes, _, seams| {
            credentials = Some(fakes.credentials.clone());
            let store = fakes.store.clone();
            let reaching = move || Ok(crate::profiles::target::one_store(store.clone()));
            let repository = Ok(timber_seams::RepositoryName {
                owner: "acme".into(),
                name: "web".into(),
            });
            let made = Made::new(Box::new(reaching), &s.at(), repository);
            seams.adapters = Box::new(made);
        });
        assert_eq!(gh.calls().len(), 1, "{printed}");
        assert!(credentials.unwrap().reads().is_empty(), "{printed}");
    }
}
