//! The workflows of `.github/workflows/`, as `timber check` holds them to
//! the rules of a release. In every check, `timber.yml` is the workflow
//! that `timber init actions` writes, compared by its meaning
//! (every-merge-and-each-deploy-runs-one-timber-workflow), and it is read
//! beside `sluice.yml` and each workflow that a signer of the policy is
//! listed as, and no other ([`read_named`]). With `--strict-workflows`
//! every workflow is read ([`read_in`]), and two rules more hold
//! ([`steps`]): no other workflow publishes, deploys, builds a site or runs
//! a check by steps of its own
//! (a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins),
//! and no step installs Nix
//! (a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names). They
//! hold only where the repository asks for them
//! (each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it).
//!
//! Nothing in a workflow says that a step publishes or runs a check, so
//! [`ACTIONS`], [`COMMANDS`], [`CHECK_ACTIONS`], [`CHECK_COMMANDS`],
//! [`NIX_ACTIONS`] and [`NIX_SCRIPTS`] list what does. The list is a net
//! and no proof: a step that runs a script of the repository's, a composite
//! action and another repository's workflow pass.
//! The site's self-hosting guide gives the list, so a row added here is
//! added there.

use std::collections::BTreeSet;
use std::path::Path;

use timber_seams::{
    AppliedBy, DeclaredInstallation, NamedSigner, Seam, SeamError, SeamResult, Source, StartedBy,
};
use yaml_rust2::{Yaml, YamlLoader};

use timber_verify::written::key;

use super::release::{listed, signs_as_timber_yml, workflow_path, Broken};
use super::scripts::{commands, runs_by, Start};
use crate::profiles::policy::file::in_working_tree;
use crate::profiles::workflow::github::{ACTION_REPOSITORY, GITHUB_ACTIONS, WORKFLOW};

/// The folder GitHub reads a repository's workflows from.
pub const WORKFLOWS: &str = ".github/workflows";

/// The workflow of sluice's pool, which a repository's verdicts come from.
const SLUICE_YML: &str = ".github/workflows/sluice.yml";

const TIMBER_CLAIM: &str = "every-merge-and-each-deploy-runs-one-timber-workflow";
const TASKS_CLAIM: &str = "a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins";
const NIX_CLAIM: &str = "a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names";

/// The input of timber's action that `timber init actions` does not write
/// and the action's current major requires, with the one value it passes
/// at: a publish fails without it. This exception goes when the action
/// stops requiring the input.
const REGISTRY: (&str, &str) = ("registry", "${{ vars.TIMBER_REGISTRY }}");

/// What a step does that a workflow of the repository's own may not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Does {
    /// Publishes or deploys, which timber.yml's one step does.
    Publishes,
    /// Builds a site, which a task of the repository's does.
    Builds,
}

/// Each action that publishes, deploys or builds a site, by its name
/// before `@`, in lower case.
const ACTIONS: [(&str, Does); 11] = [
    ("actions/upload-pages-artifact", Does::Publishes),
    ("actions/deploy-pages", Does::Publishes),
    ("peaceiris/actions-gh-pages", Does::Publishes),
    ("jamesives/github-pages-deploy-action", Does::Publishes),
    ("cloudflare/wrangler-action", Does::Publishes),
    ("softprops/action-gh-release", Does::Publishes),
    ("ncipollo/release-action", Does::Publishes),
    ("docker/build-push-action", Does::Publishes),
    ("docker/login-action", Does::Publishes),
    ("pypa/gh-action-pypi-publish", Does::Publishes),
    (ACTION_REPOSITORY, Does::Publishes),
];

/// Each command that publishes, deploys or builds a site, by its first
/// words.
const COMMANDS: [(&str, Does); 23] = [
    ("timber publish", Does::Publishes),
    ("timber push", Does::Publishes),
    ("timber promote", Does::Publishes),
    ("timber apply", Does::Publishes),
    ("timber follow", Does::Publishes),
    ("npm publish", Does::Publishes),
    ("bun publish", Does::Publishes),
    ("pnpm publish", Does::Publishes),
    ("yarn publish", Does::Publishes),
    ("npm run build", Does::Builds),
    ("bun run build", Does::Builds),
    ("pnpm run build", Does::Builds),
    ("yarn run build", Does::Builds),
    ("astro build", Does::Builds),
    ("cargo publish", Does::Publishes),
    ("gh release create", Does::Publishes),
    ("gh release upload", Does::Publishes),
    ("docker push", Does::Publishes),
    ("docker login", Does::Publishes),
    ("oras push", Does::Publishes),
    ("skopeo copy", Does::Publishes),
    ("wrangler deploy", Does::Publishes),
    ("wrangler pages deploy", Does::Publishes),
];

/// Tools of which each word, or words, after their name runs a check. A
/// tool with none runs one by its name alone.
struct Row {
    tools: &'static [&'static str],
    then: &'static [&'static str],
}

impl Row {
    /// Each command of the row, by its first words.
    fn commands(&self) -> impl Iterator<Item = String> + '_ {
        self.tools.iter().flat_map(|tool| match self.then {
            [] => vec![tool.to_string()],
            then => then.iter().map(|t| format!("{tool} {t}")).collect(),
        })
    }
}

/// Each command that runs a check. moon's are each command of its that
/// runs a task, with the short name moon gives it.
const CHECK_COMMANDS: &[Row] = &[
    Row {
        tools: &["moon"],
        then: &["run", "r", "check", "c", "ci", "exec", "x"],
    },
    Row {
        tools: &["sluice"],
        then: &["exec", "job run"],
    },
    Row {
        tools: &["cargo"],
        then: &["test", "nextest", "clippy", "fmt", "check", "deny"],
    },
    Row {
        tools: &["npm", "pnpm", "yarn", "bun"],
        then: &[
            "test",
            "run test",
            "run lint",
            "run check",
            "run typecheck",
            "run format",
        ],
    },
    Row {
        tools: &["go"],
        then: &["test", "vet"],
    },
    Row {
        tools: &["playwright"],
        then: &["test"],
    },
    Row {
        tools: &["pre-commit"],
        then: &["run"],
    },
    Row {
        tools: &["openspec"],
        then: &["validate"],
    },
    Row {
        tools: &["nix"],
        then: &["flake check"],
    },
    Row {
        tools: &["convco"],
        then: &["check"],
    },
    Row {
        tools: &[
            "vitest",
            "jest",
            "pytest",
            "tox",
            "eslint",
            "prettier",
            "biome",
            "ruff",
            "mypy",
            "golangci-lint",
            "shellcheck",
            "actionlint",
            "treefmt",
            "commitlint",
        ],
        then: &[],
    },
];

/// Each action that runs a check, by its repository, at any path within it.
const CHECK_ACTIONS: &[&str] = &[
    "pre-commit/action",
    "golangci/golangci-lint-action",
    "wagoid/commitlint-github-action",
    "EmbarkStudios/cargo-deny-action",
    "super-linter/super-linter",
];

/// Each action that installs Nix, by its name before `@`, in lower case.
const NIX_ACTIONS: [&str; 4] = [
    "cachix/install-nix-action",
    "determinatesystems/nix-installer-action",
    "determinatesystems/determinate-nix-action",
    "nixbuild/nix-quick-install-action",
];

/// Where Nix's install scripts are, by a part of their address.
const NIX_SCRIPTS: [&str; 2] = ["nixos.org/nix/install", "install.determinate.systems"];

/// A workflow's file: its path in the repository, and what it holds or why
/// it cannot be read.
#[derive(Clone, Debug)]
pub struct Workflow {
    pub path: String,
    pub holds: SeamResult<Yaml>,
}

fn unreadable(path: &str, said: String) -> SeamError {
    SeamError::unreadable(&source(), path, Some(said))
}

fn source() -> Source {
    Source::new(Seam::Host, "checkout")
}

/// Each `.yml` and `.yaml` file of `.github/workflows/` in the working tree
/// whose root is `checkout`, in the order of their names; none where it
/// holds no such folder, or a symbolic link in its place, which git holds
/// as a file. Unreadable naming the folder where it cannot be listed.
pub fn read_in(checkout: &Path) -> SeamResult<Vec<Workflow>> {
    let mut at = checkout.to_path_buf();
    for part in Path::new(WORKFLOWS).components() {
        at.push(part);
        match std::fs::symlink_metadata(&at) {
            Ok(held) if held.is_dir() => {}
            Ok(_) => return Ok(Vec::new()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(unreadable(WORKFLOWS, e.to_string())),
        }
    }
    let names = std::fs::read_dir(&at)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|e| e.file_name()))
                .collect::<std::io::Result<Vec<_>>>()
        })
        .map_err(|e| unreadable(WORKFLOWS, e.to_string()))?;
    let paths = names
        .iter()
        .map(|name| name.to_string_lossy())
        .filter(|name| is_workflow(name))
        .map(|name| format!("{WORKFLOWS}/{name}"))
        .collect();
    Ok(read_each(checkout, paths))
}

/// `timber.yml`, `sluice.yml` and each workflow that one of `signers` is
/// listed as, in the working tree whose root is `checkout`, each once and in
/// the order of their names, those that it holds. Each is opened by its
/// path, and the folder is not listed. A listing whose path is not one file
/// name in the folder is passed over, since it may lead out of the checkout.
pub fn read_named(checkout: &Path, signers: &[NamedSigner]) -> Vec<Workflow> {
    let in_folder = |path: &&str| {
        path.strip_prefix(WORKFLOWS)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|name| !name.contains(['/', '\\']) && is_workflow(name))
    };
    let paths = signers
        .iter()
        .filter_map(workflow_path)
        .filter(in_folder)
        .chain([WORKFLOW, SLUICE_YML])
        .map(str::to_string)
        .collect();
    read_each(checkout, paths)
}

/// Whether GitHub reads a file of this name as a workflow.
fn is_workflow(name: &str) -> bool {
    name.ends_with(".yml") || name.ends_with(".yaml")
}

/// The workflow at each of `paths` that `checkout` holds as a file.
fn read_each(checkout: &Path, paths: BTreeSet<String>) -> Vec<Workflow> {
    let mut workflows = Vec::new();
    for path in paths {
        let holds = match in_working_tree(&source(), checkout, &path) {
            // No file of that name, or a folder.
            Ok(None) => continue,
            Ok(Some(bytes)) => parse(&path, bytes),
            Err(not) => Err(not),
        };
        workflows.push(Workflow { path, holds });
    }
    workflows
}

/// `bytes`, the workflow at `path`, one YAML document that is a mapping.
fn parse(path: &str, bytes: Vec<u8>) -> SeamResult<Yaml> {
    let text = String::from_utf8(bytes).map_err(|e| unreadable(path, e.to_string()))?;
    let documents =
        YamlLoader::load_from_str(&text).map_err(|e| unreadable(path, e.to_string()))?;
    match <[Yaml; 1]>::try_from(documents) {
        Ok([document @ Yaml::Hash(_)]) => Ok(document),
        _ => Err(unreadable(
            path,
            "it is no workflow, which is one mapping of YAML".into(),
        )),
    }
}

/// The first key at which `holds`, the checkout's `timber.yml`, differs in
/// its meaning from `written`, the text timber writes; none where the two
/// mean the same, the input `registry` passed over at its one value.
pub fn timber_yml(holds: &Yaml, written: &str) -> Option<Broken> {
    let written = YamlLoader::load_from_str(written)
        .ok()
        .and_then(|documents| documents.into_iter().next())
        .expect("timber writes one YAML document");
    let mut holds = holds.clone();
    pass_registry(&mut holds);
    let differs = difference("", Some(&holds), Some(&written))?;
    let or_nothing =
        |value: &Option<Yaml>| value.as_ref().map_or_else(|| "nothing".to_string(), shown);
    Some(Broken {
        file: WORKFLOW.into(),
        entry: differs.at,
        words: format!(
            "holds {}, where timber init actions writes {} from the policy",
            or_nothing(&differs.holds),
            or_nothing(&differs.writes)
        ),
        claim: TIMBER_CLAIM,
    })
}

/// [`REGISTRY`] taken out of the first step's inputs.
fn pass_registry(workflow: &mut Yaml) {
    let (name, value) = REGISTRY;
    let steps = ["jobs", "timber", "steps"]
        .into_iter()
        .try_fold(workflow, member);
    let Some(Yaml::Array(steps)) = steps else {
        return;
    };
    let inputs = steps.first_mut().and_then(|step| member(step, "with"));
    if let Some(Yaml::Hash(inputs)) = inputs {
        let name = Yaml::String(name.into());
        if inputs.get(&name).and_then(Yaml::as_str) == Some(value) {
            inputs.remove(&name);
        }
    }
}

fn member<'y>(at: &'y mut Yaml, key: &str) -> Option<&'y mut Yaml> {
    match at {
        Yaml::Hash(held) => held.get_mut(&Yaml::String(key.into())),
        _ => None,
    }
}

/// Where a file differs from what timber writes, what it holds there and
/// what timber writes there, each none where there is nothing.
struct Differs {
    at: String,
    holds: Option<Yaml>,
    writes: Option<Yaml>,
}

/// The first difference of `holds` and `writes` at the path `at`: the keys
/// of a mapping in the order timber writes them and then those timber does
/// not write, since the order of keys means nothing, and the parts of a
/// list in their order.
fn difference(at: &str, holds: Option<&Yaml>, writes: Option<&Yaml>) -> Option<Differs> {
    match (holds, writes) {
        (Some(Yaml::Hash(holds)), Some(Yaml::Hash(writes))) => writes
            .keys()
            .chain(holds.keys().filter(|name| !writes.contains_key(*name)))
            .find_map(|name| {
                let at = if at.is_empty() {
                    key_shown(name)
                } else {
                    format!("{at}.{}", key_shown(name))
                };
                difference(&at, holds.get(name), writes.get(name))
            }),
        (Some(Yaml::Array(holds)), Some(Yaml::Array(writes))) => (0..holds.len().max(writes.len()))
            .find_map(|i| difference(&format!("{at}[{i}]"), holds.get(i), writes.get(i))),
        (holds, writes) if holds == writes => None,
        (holds, writes) => Some(Differs {
            at: at.to_string(),
            holds: holds.cloned(),
            writes: writes.cloned(),
        }),
    }
}

/// `value` on one line, in YAML's flow form.
fn shown(value: &Yaml) -> String {
    match value {
        Yaml::String(text) => format!("{text:?}"),
        Yaml::Real(text) => text.clone(),
        Yaml::Integer(number) => number.to_string(),
        Yaml::Boolean(is) => is.to_string(),
        Yaml::Array(parts) => {
            let parts: Vec<String> = parts.iter().map(shown).collect();
            format!("[{}]", parts.join(", "))
        }
        Yaml::Hash(held) => {
            let parts: Vec<String> = held
                .iter()
                .map(|(name, value)| format!("{}: {}", key_shown(name), shown(value)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        Yaml::Null | Yaml::Alias(_) | Yaml::BadValue => "null".into(),
    }
}

/// A mapping's key as a path names it.
fn key_shown(name: &Yaml) -> String {
    name.as_str().map_or_else(|| shown(name), key)
}

/// The refusal of a checkout with no `timber.yml` where `publish` or one of
/// `installations` runs in GitHub Actions or one of `signers` is a workflow
/// `timber.yml`; none where none of them needs it.
pub fn missing(
    publish: Option<&StartedBy>,
    installations: &[DeclaredInstallation],
    signers: &[NamedSigner],
) -> Option<Broken> {
    let publishes = matches!(publish, Some(StartedBy::Ci(service)) if service == GITHUB_ACTIONS)
        .then(|| format!("[publish] of the policy names {GITHUB_ACTIONS}"));
    let runs = || {
        installations
            .iter()
            .find(|i| i.applied_by == Some(AppliedBy::Ci(GITHUB_ACTIONS.into())))
            .map(|i| {
                let of = match &i.channel.component {
                    Some(component) => format!(" of {component}"),
                    None => String::new(),
                };
                format!("the installation {}{of} runs in {GITHUB_ACTIONS}", i.name)
            })
    };
    let needs = publishes.or_else(runs).or_else(|| {
        signs_as_timber_yml(signers).map(|signer| format!("the signer {} is it", signer.id))
    })?;
    Some(Broken {
        file: WORKFLOW.into(),
        entry: "the file".into(),
        words: format!(
            "is not in the checkout, and {needs}: timber init actions writes it from the policy"
        ),
        claim: TIMBER_CLAIM,
    })
}

/// A step of a job, by the words that name it, with what it uses and runs.
struct Step<'y> {
    named: String,
    uses: Option<&'y str>,
    run: Option<&'y str>,
}

/// Each step of `workflow`'s jobs.
fn steps_of(workflow: &Yaml) -> Vec<Step<'_>> {
    let mut steps = Vec::new();
    for (name, job) in workflow["jobs"].as_hash().into_iter().flatten() {
        let job_named = name.as_str().map_or_else(|| shown(name), str::to_string);
        for (i, step) in job["steps"].as_vec().into_iter().flatten().enumerate() {
            steps.push(Step {
                named: match step["name"].as_str() {
                    Some(name) => format!("job {job_named}, step {name:?}"),
                    None => format!("job {job_named}, step {}", i + 1),
                },
                uses: step["uses"].as_str(),
                run: step["run"].as_str(),
            });
        }
    }
    steps
}

/// Each step of a workflow other than `timber.yml` that publishes, deploys
/// or builds a site, then each of one that runs a check, by the list or by
/// `command`, the repository's one check where its policy names one, and
/// then each step of any workflow that installs Nix, one refusal a step for
/// each of the three rules. A workflow that cannot be read is passed over,
/// since its own refusal stands.
pub fn steps(workflows: &[Workflow], command: Option<&str>) -> Vec<Broken> {
    let one = command.map(Start::of_command);
    let mut own = Vec::new();
    let mut checks = Vec::new();
    let mut nix = Vec::new();
    for workflow in workflows {
        let Ok(holds) = &workflow.holds else {
            continue;
        };
        for step in steps_of(holds) {
            if workflow.path != WORKFLOW {
                own.extend(publishes(&workflow.path, &step));
                checks.extend(runs_a_check(&workflow.path, &step, one.as_ref()));
            }
            nix.extend(installs_nix(&workflow.path, &step));
        }
    }
    own.append(&mut checks);
    own.append(&mut nix);
    own
}

/// The refusal of `step` where it publishes, deploys or builds a site.
fn publishes(path: &str, step: &Step<'_>) -> Option<Broken> {
    let mut does: Vec<Does> = Vec::new();
    let mut named: Vec<String> = Vec::new();
    if let Some(uses) = step.uses {
        if let Some((_, is)) = ACTIONS.iter().find(|(action, _)| is_action(uses, action)) {
            does.push(*is);
            named.push(format!("uses {}", action_name(uses)));
        }
    }
    let script = commands(step.run.unwrap_or_default());
    let mut runs = Vec::new();
    for (command, is) in COMMANDS {
        let words: Vec<String> = command.split(' ').map(String::from).collect();
        if script.iter().any(|run| runs_by(run, &words)) {
            does.push(is);
            runs.push(command);
        }
    }
    if !runs.is_empty() {
        named.push(format!("runs {}", listed(&runs)));
    }
    let (why, claim) = if does.contains(&Does::Publishes) {
        (
            "and timber.yml, which timber init actions writes, alone publishes and deploys",
            TIMBER_CLAIM,
        )
    } else if does.contains(&Does::Builds) {
        (
            "and a site is built by a task of the repository that a family tool's action runs, never by a workflow's own step",
            TASKS_CLAIM,
        )
    } else {
        return None;
    };
    Some(Broken {
        file: path.into(),
        entry: step.named.clone(),
        words: format!("{}, {why}", named.join(" and ")),
        claim,
    })
}

/// The refusal of `step` where it runs a check, `one` the repository's own.
fn runs_a_check(path: &str, step: &Step<'_>, one: Option<&Start>) -> Option<Broken> {
    let mut named = Vec::new();
    if let Some(uses) = step.uses {
        if CHECK_ACTIONS.iter().any(|known| is_within(uses, known)) {
            named.push(format!("uses {}", action_name(uses)));
        }
    }
    let runs = checks(step.run.unwrap_or_default(), one);
    if !runs.is_empty() {
        let runs: Vec<&str> = runs.iter().map(String::as_str).collect();
        named.push(format!("runs {}", listed(&runs)));
    }
    (!named.is_empty()).then(|| Broken {
        file: path.into(),
        entry: step.named.clone(),
        words: format!(
            "{}, and a check runs as a task that a gate requires, never by a workflow's own step",
            named.join(" and ")
        ),
        claim: TASKS_CLAIM,
    })
}

/// Each command of the script `text` that runs a check, `one` or one of the
/// list, in order, once.
fn checks(text: &str, one: Option<&Start>) -> Vec<String> {
    let script = commands(text);
    let mut runs: Vec<String> = Vec::new();
    for (at, command) in script.iter().enumerate() {
        let one = one.filter(|one| one.begins(&script[at..]));
        let listed = CHECK_COMMANDS.iter().flat_map(Row::commands).filter(|row| {
            let words: Vec<String> = row.split(' ').map(String::from).collect();
            runs_by(command, &words)
        });
        for name in one.map(Start::to_string).into_iter().chain(listed) {
            if !runs.contains(&name) {
                runs.push(name);
            }
        }
    }
    runs
}

/// The refusal of `step` where it installs Nix.
fn installs_nix(path: &str, step: &Step<'_>) -> Option<Broken> {
    let uses = step
        .uses
        .filter(|uses| NIX_ACTIONS.iter().any(|action| is_action(uses, action)))
        .map(|uses| format!("uses {}", action_name(uses)));
    let runs = || {
        let script = commands(step.run?);
        NIX_SCRIPTS
            .iter()
            .find(|part| script.iter().flatten().any(|word| word.contains(**part)))
            .map(|part| format!("runs the script of {part}"))
    };
    let does = uses.or_else(runs)?;
    Some(Broken {
        file: path.into(),
        entry: step.named.clone(),
        words: format!(
            "{does}, which installs Nix, and a job gets Nix from the setup that its policy names, which a family tool's action installs"
        ),
        claim: NIX_CLAIM,
    })
}

/// An action's name as the step writes it, before `@`.
fn action_name(uses: &str) -> &str {
    uses.split('@').next().unwrap_or(uses).trim()
}

/// Whether `uses` names `action` at any ref: GitHub reads an action's name
/// in any case.
fn is_action(uses: &str, action: &str) -> bool {
    action_name(uses).eq_ignore_ascii_case(action)
}

/// Whether `uses` names an action of the repository `known`, at any ref and
/// at any path within it, in any case.
fn is_within(uses: &str, known: &str) -> bool {
    let name = action_name(uses);
    name.get(..known.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(known))
        && matches!(name.as_bytes().get(known.len()), None | Some(b'/'))
}

#[cfg(test)]
mod testing {
    use super::*;

    /// `text` as the workflow `name` of a checkout.
    pub fn workflow(name: &str, text: &str) -> Workflow {
        let path = format!("{WORKFLOWS}/{name}");
        let holds = parse(&path, text.as_bytes().to_vec());
        Workflow { path, holds }
    }
}

#[cfg(test)]
mod timber_yml {
    use timber_core::Targets;
    use timber_seams::{ActionCommit, Branch, ClaimKind, SignerId, WorkflowPolicy};

    use super::testing::workflow;
    use super::*;
    use crate::bindings;
    use crate::profiles::policy::file::{PolicyFile, POLICY_FILE};
    use crate::profiles::workflow::github::written_from;

    const COMMIT: &str = "80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b";

    /// What timber writes from a policy with no channel pattern and no
    /// installation, at the commit `action` where it names one.
    fn written(action: Option<&str>) -> String {
        let dir = tempfile::TempDir::new().unwrap();
        let (bound, adapters) = bindings::targets_over_nothing(dir.path()).unwrap();
        let targets = Targets {
            bound: &bound,
            adapters: &adapters,
        };
        let action = action.map(ActionCommit::new);
        let main = Branch::new("main");
        let policy = WorkflowPolicy {
            action,
            ..WorkflowPolicy::default()
        };
        written_from(&main, policy, targets, &bindings::tools_over_nothing())
            .unwrap()
            .text
    }

    /// The first difference of `holds` from what timber writes with no
    /// commit of its action named.
    fn read(holds: &str) -> Option<Broken> {
        let holds = workflow("timber.yml", holds).holds.unwrap();
        super::timber_yml(&holds, &written(None))
    }

    /// What timber writes with the line `registry` at `value`.
    fn with_registry(value: &str) -> String {
        written(None).replace(
            "        with:\n",
            &format!("        with:\n          # by hand\n          registry: {value}\n"),
        )
    }

    // Requirement: timber.yml is the workflow that timber init actions
    // writes

    #[test]
    fn comments_layout_and_the_registry_pass() {
        assert_eq!(read(&written(None)), None);
        let own = with_registry("${{ vars.TIMBER_REGISTRY }}")
            .replace("on:\n", "# our own words\n\"on\":\n")
            .replace("permissions: {}\njobs:", "permissions:\n  {}\n\njobs:");
        assert_ne!(own, written(None));
        assert_eq!(read(&own), None);
    }

    #[test]
    fn the_order_of_keys_means_nothing() {
        let text = written(None);
        let moved = format!(
            "permissions: {{}}\n{}",
            text.replace("\npermissions: {}", "")
        );
        assert_ne!(moved, text);
        assert_eq!(read(&moved), None);
    }

    #[test]
    fn a_registry_of_another_value_is_refused() {
        let broken = read(&with_registry("ghcr.io/acme")).unwrap();
        assert_eq!(broken.entry, "jobs.timber.steps[0].with.registry");
        assert!(broken.words.contains("\"ghcr.io/acme\""), "{broken}");
    }

    #[test]
    fn a_second_step_is_refused_by_its_place() {
        let broken = read(&format!("{}      - run: bun run build\n", written(None))).unwrap();
        assert_eq!(broken.file, ".github/workflows/timber.yml");
        assert_eq!(broken.entry, "jobs.timber.steps[1]");
        assert_eq!(broken.claim, TIMBER_CLAIM);
        assert!(broken.words.contains("bun run build"), "{broken}");
        assert!(broken.words.contains("writes nothing"), "{broken}");
    }

    #[test]
    fn an_action_the_policy_does_not_name_is_refused() {
        let broken = read(&written(Some(COMMIT))).unwrap();
        assert_eq!(broken.entry, "jobs.timber.steps[0].uses");
        for named in [COMMIT, "boomdrivedev/timber-action@v1"] {
            assert!(broken.words.contains(named), "{broken}");
        }
    }

    #[test]
    fn a_key_left_out_is_refused_naming_what_timber_writes() {
        let broken = read(&written(None).replace("\npermissions: {}", "")).unwrap();
        assert_eq!(broken.entry, "permissions");
        assert!(broken.words.contains("holds nothing"), "{broken}");
        assert!(broken.words.contains("writes {}"), "{broken}");
    }

    #[test]
    fn a_file_that_is_no_workflow_is_unreadable_naming_it() {
        for text in [
            "jobs: [",
            "",
            "just words",
            "a: 1\n---\nb: 2\n",
            "a: 1\na: 2\n",
        ] {
            let Err(SeamError::Unreadable(u)) = workflow("timber.yml", text).holds else {
                panic!("{text:?} is not unreadable")
            };
            assert_eq!(u.what, ".github/workflows/timber.yml");
            assert!(u.said.is_some());
        }
    }

    // Requirement: A checkout that needs timber.yml holds it

    /// The installations of the policy `text`.
    fn installations(text: &str) -> Vec<DeclaredInstallation> {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join(".config")).unwrap();
        std::fs::write(dir.path().join(POLICY_FILE), text).unwrap();
        let stated = PolicyFile::new(dir.path()).stated_in(dir.path()).unwrap();
        stated.installations.unwrap()
    }

    fn signer(verified_by: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new("main"),
            verified_by: verified_by.into(),
            kinds: vec![ClaimKind::Provenance],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    const WEB: &str = "\
[[component]]
name = \"web\"
outputs = []
paths = [\"site/**\"]
prefix = \"web-v\"

[installations.web.live]
channel = \"stable\"
";

    #[test]
    fn a_checkout_that_needs_the_file_is_refused_naming_the_command() {
        let runs = installations(&format!("{WEB}runs = {{ ci = \"github-actions\" }}\n"));
        let signs = signer("https://github.com/acme/web/.github/workflows/timber.yml");
        for (broken, named) in [
            (missing(None, &runs, &[]), "live of web"),
            (missing(None, &[], &[signs]), "the signer main"),
        ] {
            let broken = broken.unwrap();
            assert_eq!(broken.file, ".github/workflows/timber.yml");
            for named in ["timber init actions", named] {
                assert!(broken.words.contains(named), "{broken}");
            }
        }
    }

    #[test]
    fn a_checkout_that_github_actions_serves_nothing_of_needs_no_file() {
        let key = signer("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv host@laptop");
        let other = signer("https://github.com/acme/web/.github/workflows/publish.yml");
        assert_eq!(missing(None, &installations(WEB), &[key, other]), None);
    }

    // The files read

    #[test]
    fn each_yaml_file_of_the_folder_is_read_in_the_order_of_their_names() {
        let dir = tempfile::TempDir::new().unwrap();
        assert!(read_in(dir.path()).unwrap().is_empty());
        let at = dir.path().join(WORKFLOWS);
        std::fs::create_dir_all(at.join("folder.yml")).unwrap();
        for (name, text) in [("b.yaml", "on: push\n"), ("a.yml", "["), ("README.md", "#")] {
            std::fs::write(at.join(name), text).unwrap();
        }
        let read = read_in(dir.path()).unwrap();
        let paths: Vec<&str> = read.iter().map(|w| w.path.as_str()).collect();
        assert_eq!(
            paths,
            [".github/workflows/a.yml", ".github/workflows/b.yaml"]
        );
        assert!(read[0].holds.is_err());
        assert!(read[1].holds.is_ok());
    }
}

#[cfg(test)]
mod read_named {
    use timber_seams::{ClaimKind, SignerId};

    use super::*;

    /// A signer listed as the workflow at `path` of `acme/web`.
    fn signer(path: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new("forge"),
            verified_by: format!("https://github.com/acme/web/{path}"),
            kinds: vec![ClaimKind::Verdict],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    /// The files read, by path and whether each reads, of a checkout that
    /// holds each of `files` as a workflow, beside `docs.yml`, which is no
    /// YAML, where the signers are listed as the workflows at `listed`.
    fn read(files: &[&str], listed: &[&str]) -> Vec<(String, bool)> {
        let dir = tempfile::TempDir::new().unwrap();
        for file in files {
            let at = dir.path().join(file);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, "on: push\n").unwrap();
        }
        let at = dir.path().join(WORKFLOWS);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("docs.yml"), "[").unwrap();
        let signers: Vec<NamedSigner> = listed.iter().map(|path| signer(path)).collect();
        super::read_named(dir.path(), &signers)
            .into_iter()
            .map(|file| (file.path, file.holds.is_ok()))
            .collect()
    }

    const OTHER: &str = ".github/workflows/pool.yml";

    #[test]
    fn the_two_files_and_a_signers_are_read_in_the_order_of_their_names() {
        let files = [WORKFLOW, SLUICE_YML, OTHER, ".github/workflows/ci.yml"];
        let read_files = |paths: &[&str]| -> Vec<(String, bool)> {
            paths.iter().map(|path| (path.to_string(), true)).collect()
        };
        assert_eq!(read(&files, &[]), read_files(&[SLUICE_YML, WORKFLOW]));
        assert_eq!(
            read(&files, &[&format!("{OTHER}@refs/heads/main")]),
            read_files(&[OTHER, SLUICE_YML, WORKFLOW])
        );
    }

    #[test]
    fn a_file_that_two_name_is_read_once() {
        let read = read(&[WORKFLOW, OTHER], &[WORKFLOW, OTHER, OTHER]);
        assert_eq!(read, [(OTHER.into(), true), (WORKFLOW.into(), true)]);
    }

    #[test]
    fn a_signers_path_out_of_the_folder_is_not_opened() {
        for path in [
            ".github/workflows/../../out.yml",
            ".github/workflows/../out.yml",
            ".github/workflows/own/out.yml",
            ".github/workflows/out.txt",
            ".github/workflows/",
        ] {
            let held = [
                ".github/workflows/own/out.yml",
                ".github/out.yml",
                "out.yml",
            ];
            assert_eq!(read(&held, &[path]), [], "{path}");
        }
    }

    #[test]
    fn a_file_that_is_not_there_is_not_read() {
        assert_eq!(read(&[], &[OTHER]), []);
        let empty = tempfile::TempDir::new().unwrap();
        assert!(super::read_named(empty.path(), &[signer(OTHER)]).is_empty());
    }

    #[test]
    fn a_file_that_is_no_yaml_is_read_only_where_a_signer_names_it() {
        let docs = ".github/workflows/docs.yml";
        assert_eq!(read(&[], &[]), []);
        assert_eq!(read(&[], &[docs]), [(docs.into(), false)]);
    }
}

#[cfg(test)]
mod steps {
    use super::testing::workflow;
    use super::*;

    /// The refusals of the workflow `name` whose job `build` holds one step
    /// of the `lines`.
    fn step(name: &str, lines: &str) -> Vec<Broken> {
        let lines = lines.replace('\n', "\n        ");
        super::steps(
            &[workflow(
                name,
                &format!("on: push\njobs:\n  build:\n    steps:\n      - {lines}\n"),
            )],
            None,
        )
    }

    /// The refusals of a step that runs the script `text`.
    fn script_of(text: &str) -> Vec<Broken> {
        step(
            "own.yml",
            &format!("run: |\n  {}", text.replace('\n', "\n  ")),
        )
    }

    // Requirement: No other workflow publishes, deploys or builds a site by
    // steps of its own

    const PAGES: &str = "\
on: push
jobs:
  build:
    steps:
      - uses: actions/checkout@v5
      - run: bun run --bun build
  deploy:
    steps:
      - name: Deploy the pages
        uses: actions/deploy-pages@v4
";

    #[test]
    fn a_pages_workflow_is_refused_for_its_build_and_its_deploy() {
        let refused = super::steps(&[workflow("pages.yml", PAGES)], None);
        assert_eq!(refused.len(), 2, "{refused:?}");
        for broken in &refused {
            assert_eq!(broken.file, ".github/workflows/pages.yml");
        }
        assert_eq!(refused[0].entry, "job build, step 2");
        assert!(refused[0].words.contains("bun run build"), "{}", refused[0]);
        assert_eq!(refused[0].claim, TASKS_CLAIM);
        assert_eq!(refused[1].entry, "job deploy, step \"Deploy the pages\"");
        assert!(refused[1].words.contains("actions/deploy-pages"));
        assert_eq!(refused[1].claim, TIMBER_CLAIM);
    }

    #[test]
    fn a_publish_by_hand_is_refused_once() {
        let refused = script_of("set -eu\ntimber publish --branch main");
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(refused[0].words.contains("timber publish"));
        let refused = script_of("docker login ghcr.io\ndocker push ghcr.io/acme/web");
        assert_eq!(refused.len(), 1, "{refused:?}");
        for named in ["docker login", "docker push"] {
            assert!(refused[0].words.contains(named), "{}", refused[0]);
        }
    }

    #[test]
    fn words_that_run_nothing_are_not_refused() {
        for text in [
            "# wrangler deploy\necho \"npm publish runs elsewhere\"",
            "echo done # npm publish",
            "echo npm publish",
            "echo \"it's the build\" # timber publish",
            "echo \"an open quote # npm publish",
            "npm ci\npublish",
            "npm --version; publish",
            "timber check",
        ] {
            assert_eq!(script_of(text), [], "{text}");
        }
    }

    #[test]
    fn a_command_is_read_through_a_continued_line_options_and_joints() {
        for text in [
            "npm \\\n  publish",
            "npm --silent --tag=next publish",
            "wrangler pages --x deploy dist",
            "cd site && npm publish; echo done",
            "cd site;npm publish;echo done",
            "out=$(npm publish) || exit 1",
            "if ! npm publish; then exit 1; fi",
            "# a comment ends its line \\\nnpm publish",
            "echo \"an open quote\nnpm publish",
            "sh -c \"npm publish\"",
            "out=`npm publish`",
            "serve & npm publish>log",
        ] {
            assert_eq!(script_of(text).len(), 1, "{text}");
        }
    }

    #[test]
    fn an_action_is_read_in_any_case_and_at_any_ref() {
        for uses in [
            "Actions/Deploy-Pages@v4",
            "actions/deploy-pages",
            "JamesIves/github-pages-deploy-action@v4",
        ] {
            let refused = step("own.yml", &format!("uses: {uses}"));
            assert_eq!(refused.len(), 1, "{uses}");
            assert!(refused[0].words.contains(action_name(uses)));
        }
        for uses in [
            "actions/checkout@v5",
            "acme/actions/deploy-pages@v4",
            "./actions/deploy-pages",
        ] {
            assert_eq!(step("own.yml", &format!("uses: {uses}")), [], "{uses}");
        }
    }

    /// Each row of the table once, so no row is written in a form that
    /// nothing matches.
    #[test]
    fn every_row_of_the_table_is_refused() {
        for (action, _) in ACTIONS {
            let refused = step("own.yml", &format!("uses: {action}@v1"));
            assert_eq!(refused.len(), 1, "{action}");
            assert!(refused[0].words.contains(action), "{}", refused[0]);
        }
        for (command, _) in COMMANDS {
            let refused = script_of(&format!("{command} it"));
            assert_eq!(refused.len(), 1, "{command}");
            assert!(refused[0].words.contains(command), "{}", refused[0]);
        }
        for action in NIX_ACTIONS {
            let refused = step("own.yml", &format!("uses: {action}@v1"));
            assert_eq!(refused.len(), 1, "{action}");
            assert_eq!(refused[0].claim, NIX_CLAIM);
        }
        for part in NIX_SCRIPTS {
            let refused = script_of(&format!("curl -L https://{part} | sh"));
            assert_eq!(refused.len(), 1, "{part}");
            assert!(refused[0].words.contains(part), "{}", refused[0]);
        }
    }

    /// The steps of the workflows that sluice writes, with the repository's
    /// own step that pushes each build's cache entry. `cli:policy` reads
    /// timber's own whole.
    const POOL: &str = "\
on: workflow_dispatch
jobs:
  run:
    steps:
      - uses: boomdrivedev/sluice-action@75d2ebbfb17e05ddce3367d74c13dc93c9114bbe
        id: sluice
      - uses: boomdrivedev/timber-action/push@80a7b3ab2dbf9746b7fea6bd0ac36c1e24b8348b
        with:
          checkout: ${{ steps.sluice.outputs.checkout }}
          registry: ${{ vars.TIMBER_REGISTRY }}
  sign:
    needs: run
    steps:
      - uses: actions/checkout@08c6903cd8c0fde910a37f88322edcfb5dd907a8
      - name: Install sluice
        run: |
          curl -fsSL -o \"$archive\" \\
            \"https://github.com/boomdrivedev/sluice/releases/download/sluice-aa6d00d/sluice.tar.gz\"
          tar -xzf \"$archive\" -C \"$RUNNER_TEMP/bin\"
      - run: |
          sluice job sign --claim \"$CLAIM\" --branch \"$BRANCH\" \\
            --from \"$RUNNER_TEMP/sluice-run\"
      - uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6
";

    const POOL_PR: &str = "\
on: pull_request
jobs:
  checks:
    steps:
      - uses: boomdrivedev/sluice-action@75d2ebbfb17e05ddce3367d74c13dc93c9114bbe
";

    #[test]
    fn the_pools_workflows_pass() {
        let pool = [
            workflow("sluice.yml", POOL),
            workflow("sluice-pr.yml", POOL_PR),
        ];
        assert_eq!(steps_of(pool[0].holds.as_ref().unwrap()).len(), 6);
        assert_eq!(steps_of(pool[1].holds.as_ref().unwrap()).len(), 1);
        assert_eq!(super::steps(&pool, None), []);
    }

    #[test]
    fn timber_yml_publishes_and_another_workflow_does_not() {
        let uses = "uses: boomdrivedev/timber-action@v1";
        assert_eq!(step("timber.yml", uses), []);
        assert_eq!(step("other.yml", uses).len(), 1);
    }

    #[test]
    fn a_job_with_no_steps_of_its_own_and_a_file_that_cannot_be_read_pass() {
        let called = "on: push\njobs:\n  call:\n    uses: acme/web/.github/workflows/x.yml@main\n";
        let read = [workflow("own.yml", called), workflow("bad.yml", "[")];
        assert_eq!(super::steps(&read, None), []);
        assert_eq!(
            super::steps(&[workflow("none.yml", "on: push\n")], None),
            []
        );
    }

    // Requirement: No other workflow runs a check by steps of its own

    /// The one refusal of `refused`, by the rule on checks, and its words
    /// before the reason.
    fn check_of(refused: Vec<Broken>) -> String {
        let [broken] = &refused[..] else {
            panic!("not one refusal: {refused:?}")
        };
        assert_eq!(broken.claim, TASKS_CLAIM);
        let (does, _) = broken
            .words
            .split_once(", and a check runs as a task that a gate requires")
            .unwrap_or_else(|| panic!("{broken}"));
        does.to_string()
    }

    #[test]
    fn a_task_run_in_a_job_is_refused_naming_the_job_and_the_command() {
        let ci = "on: push\njobs:\n  test:\n    steps:\n      - run: moon run app:test\n";
        let refused = super::steps(&[workflow("ci.yml", ci)], None);
        assert_eq!(refused[0].file, ".github/workflows/ci.yml");
        assert_eq!(refused[0].entry, "job test, step 1");
        assert_eq!(check_of(refused), "runs moon run");
    }

    #[test]
    fn a_check_behind_a_shell_is_refused() {
        let refused = script_of("set -eu\ndevenv shell -- cargo test --workspace");
        assert_eq!(check_of(refused), "runs cargo test");
        let refused = script_of("tox\nmypy .\ntox");
        assert_eq!(check_of(refused), "runs tox and mypy");
    }

    #[test]
    fn the_policys_one_command_is_refused_where_the_policy_names_it() {
        let run = "on: push\njobs:\n  test:\n    steps:\n      - run: sh run-tests.sh\n";
        let read = [workflow("ci.yml", run)];
        let refused = super::steps(&read, Some("sh run-tests.sh"));
        assert_eq!(check_of(refused), "runs sh run-tests.sh");
        for other in [None, Some("sh other.sh"), Some("")] {
            assert_eq!(super::steps(&read, other), [], "{other:?}");
        }
    }

    #[test]
    fn a_check_is_refused_among_the_pools_steps_and_not_in_timber_yml() {
        let run = "run: moon run app:lint";
        let refused = step("sluice.yml", run);
        assert_eq!(refused[0].file, ".github/workflows/sluice.yml");
        assert_eq!(check_of(refused), "runs moon run");
        assert_eq!(step("timber.yml", run), []);
    }

    #[test]
    fn an_action_that_runs_a_check_is_refused_in_any_case_and_at_any_path() {
        for uses in ["Pre-Commit/action@v3", "super-linter/super-linter/slim@v7"] {
            let refused = step("own.yml", &format!("uses: {uses}"));
            assert_eq!(check_of(refused), format!("uses {}", action_name(uses)));
        }
        for uses in ["pre-commit/actions@v1", "actions/checkout@v5", "./lint"] {
            assert_eq!(step("own.yml", &format!("uses: {uses}")), [], "{uses}");
        }
    }

    #[test]
    fn words_that_run_no_check_are_not_refused() {
        for text in [
            "# cargo test\necho \"moon run app:test\"",
            "npm install eslint",
            "nix build .#app",
            "cargo build --release",
            "moon query tasks",
            "sluice job sign",
        ] {
            assert_eq!(script_of(text), [], "{text}");
        }
    }

    #[test]
    fn every_row_of_the_list_of_checks_is_refused() {
        let commands: Vec<String> = CHECK_COMMANDS.iter().flat_map(Row::commands).collect();
        assert_eq!(commands.len(), 7 + 2 + 6 + 24 + 2 + 5 + 14);
        for command in commands {
            let refused = script_of(&format!("{command} --all it"));
            assert_eq!(check_of(refused), format!("runs {command}"));
        }
        for action in CHECK_ACTIONS {
            let refused = step("own.yml", &format!("uses: {action}@v1"));
            assert_eq!(check_of(refused), format!("uses {action}"));
        }
    }

    #[test]
    fn a_step_that_breaks_each_rule_is_refused_for_each_in_their_order() {
        let refused = script_of("curl https://nixos.org/nix/install | sh\nnpm test\nnpm publish");
        let claims: Vec<&str> = refused.iter().map(|broken| broken.claim).collect();
        assert_eq!(claims, [TIMBER_CLAIM, TASKS_CLAIM, NIX_CLAIM]);
    }

    // Requirement: No step of a workflow installs Nix

    #[test]
    fn an_action_that_installs_nix_is_refused_in_any_workflow() {
        let uses = "uses: cachix/install-nix-action@75c75c31ebece974e48ebc36b4ad125bd97bd97b";
        for name in ["cache.yml", "timber.yml"] {
            let refused = step(name, uses);
            assert_eq!(refused.len(), 1, "{refused:?}");
            assert_eq!(refused[0].file, format!(".github/workflows/{name}"));
            assert_eq!(refused[0].entry, "job build, step 1");
            assert!(refused[0].words.contains("cachix/install-nix-action"));
        }
    }

    #[test]
    fn nixs_install_script_is_refused() {
        for text in [
            "curl -L https://nixos.org/nix/install | sh",
            "sh <(curl -L \"https://nixos.org/nix/install\") --daemon",
        ] {
            let refused = script_of(text);
            assert_eq!(refused.len(), 1, "{text}");
            assert!(refused[0].words.contains("nixos.org/nix/install"));
        }
        assert_eq!(script_of("# https://nixos.org/nix/install"), []);
    }
}
