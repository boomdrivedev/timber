//! `timber init actions`: the one workflow, `.github/workflows/timber.yml`,
//! that every merge into the governed branch or into a branch a channel
//! pattern names, the deletion of such a branch, and each deploy the
//! cloud asks for run: one job whose one step is timber's action, and no
//! other step (every-merge-and-each-deploy-runs-one-timber-workflow,
//! timber-runs-in-a-ci-job-by-its-own-action,
//! a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action).
//!
//! The text is made from the governed branch, and from the channel
//! patterns, the commit of timber's action, the names in `sign_in` and the
//! credentials of each GitHub release, and whether GitHub is told of a
//! deploy, that the policy in the checkout names, committed or not, so the policy and the workflow land
//! in one merge (the-policy-is-read-from-a-landed-revision,
//! each-bolt-moves-an-alpha-channel-of-its-own): the step names that
//! commit by its full hash while timber's release is stuck, and `v1`
//! where the policy names none
//! (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build). The job's
//! variables are the address of the dispatch's installation's place and each
//! sign-in that `[secrets]` names, as GitHub gives them to that
//! installation, and each credential of a GitHub release and that which
//! tells GitHub of a deploy as the job's own token, so the file names no
//! other credential, no provider's variable, no
//! installation and no value; it names no registry, since a job learns
//! its registry when it signs in
//! (timber-binds-the-registry-of-the-checkouts-drive), and no revision,
//! host, drive or timber version, so the same policy writes the same
//! bytes.
//!
//! The answer names, beside the text, each installation applied in CI
//! with the credentials that its target and the tools told of its deploys
//! name, which that installation's own place holds (timber-gets-each-credential-through-secretspec): asked of
//! its target, which reads its own settings and no credential
//! (timber-keeps-no-credential). It asks the policy and the targets, never
//! the landing, and writes nothing: the command writes the file the answer
//! carries, and every surface renders this one answer
//! (every-surface-renders-the-one-cores-answer).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use timber_seams::{
    sign_in_variable, ActionCommit, AppliedBy, Branch, BranchPattern, ChannelPattern,
    ComponentName, CredentialName, DeclaredInstallation, Installation, InstallationId,
    InstallationName, SeamResult, Seams, Secrets, TargetTable, ToolTold, WorkflowPolicy,
};

use crate::place::one_of_each_joined_name;
use crate::Targets;

/// Where the workflow is written, under the checkout's root.
pub const WORKFLOW: &str = ".github/workflows/timber.yml";

/// The CI service whose installations' applies this workflow runs: the
/// cloud dispatches this job for them alone.
pub const GITHUB_ACTIONS: &str = "github-actions";

/// timber's action, the job's one step
/// (timber-runs-in-a-ci-job-by-its-own-action), at its major version
/// where the policy names no commit of it.
pub const ACTION: &str = "boomdrivedev/timber-action@v1";

/// timber's action, which the step names at a commit the policy names.
pub const ACTION_REPOSITORY: &str = "boomdrivedev/timber-action";

/// The target whose credentials, in this workflow's job, are the job's
/// own token: a GitHub release of the checkout's own repository, which
/// the job's `contents: write` lets the token make.
pub const GITHUB_RELEASE: &str = "github_release";

/// The adapter of timber's own that tells GitHub of a deploy, in this
/// workflow's job with the job's own token.
const GITHUB: &str = "github";

/// What the workflow is asked: the governed branch, whose pushes it runs
/// on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsAsk {
    pub branch: Branch,
}

/// One installation whose apply runs in `github-actions`, of its
/// component where it is one's, and the credentials that its target and the
/// tools told of its deploys name, each once in order by name: in
/// `credentials`, each key that its place holds; in `job_token`, each that
/// the job gives as its own token, a `github_release` target's and that of
/// timber's own `github`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowInstallation {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
    pub credentials: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
}

/// The workflow made from the policy in the checkout: the governed
/// branch, whose pushes it runs on; the branch patterns its push and deletion triggers name, each
/// once in order by prefix; the commit of timber's action the policy
/// names, none where it names none; each installation applied in CI, by
/// component and then name, with the credentials its
/// place holds; and `text`, the file's bytes,
/// made from the branch, the patterns, the commit, the names in `sign_in`
/// and the credentials that are the job's token alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsWorkflow {
    pub branch: Branch,
    pub branches: Vec<BranchPattern>,
    pub action: Option<ActionCommit>,
    pub installations: Vec<WorkflowInstallation>,
    pub text: String,
}

/// The workflow's text, and what of the policy it is made from, as
/// [`written_from`] makes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenWorkflow {
    pub branches: Vec<BranchPattern>,
    pub installations: Vec<WorkflowInstallation>,
    pub text: String,
}

/// The workflow made from what the policy in the checkout declares for
/// it (the-policy-is-read-from-a-landed-revision), in this order: the
/// policy's one answer, its patterns, its installations, the commit of
/// timber's action and `[secrets]`, for the names of what opens a place;
/// and, for each installation whose apply runs in `github-actions` and that
/// names a target, the credentials its target answers, the target found
/// as an apply finds it. A refused, unreadable or absent answer of any of
/// these is the answer, and nothing after it is asked. Two installations
/// applied in CI whose component and name join into one name, whatever its
/// case, are refused naming each and the name, before any target is asked:
/// the job names its set of secrets by the joined name, and GitHub keeps
/// one of a name in a repository.
pub fn actions(seams: &Seams, ask: &ActionsAsk) -> SeamResult<ActionsWorkflow> {
    let WorkflowPolicy {
        patterns,
        installations,
        tools,
        action,
        secrets,
    } = seams.policy.workflow()?;
    let written = written_from(
        &ask.branch,
        patterns,
        installations,
        &tools,
        Targets::bound_in(seams),
        action.as_ref(),
        secrets.as_ref(),
    )?;
    Ok(ActionsWorkflow {
        branch: ask.branch.clone(),
        branches: written.branches,
        action,
        installations: written.installations,
        text: written.text,
    })
}

/// The workflow that a policy of these parts makes, read from anywhere:
/// `branch`, which a push of runs it, the channel `patterns`, the
/// `declared` installations, whose targets are found among `targets`, the
/// `tools` told of their deploys, the commit of timber's `action` it names, and its `[secrets]`, of which the
/// file holds the names in `sign_in` alone. [`actions`] makes it of the
/// policy in the checkout, and `timber check` of the same policy, to hold
/// the checkout's file to it.
pub fn written_from(
    branch: &Branch,
    patterns: Vec<ChannelPattern>,
    declared: Vec<DeclaredInstallation>,
    tools: &[ToolTold],
    targets: Targets<'_>,
    action: Option<&ActionCommit>,
    secrets: Option<&Secrets>,
) -> SeamResult<WrittenWorkflow> {
    let mut branches: Vec<BranchPattern> = patterns
        .into_iter()
        .map(|pattern| pattern.branches)
        .collect();
    branches.sort_by(|a, b| a.prefix().cmp(b.prefix()));
    branches.dedup_by(|a, b| a.prefix() == b.prefix());

    let mut in_ci: Vec<_> = declared
        .into_iter()
        .filter(|declared| in_github_actions(declared.applied_by.as_ref()))
        .collect();
    in_ci.sort_by(|a, b| (&a.channel.component, &a.name).cmp(&(&b.channel.component, &b.name)));
    one_of_each_joined_name(&in_ci)?;

    let mut installations = Vec::with_capacity(in_ci.len());
    let mut uses = Uses::default();
    for declared in in_ci {
        let applied_by = declared.applied_by.as_ref();
        let target = declared.target.as_ref();
        uses.releases |= target.is_some_and(|table| takes_the_job_token(table, applied_by));
        uses.tells |=
            told_of(tools, &declared).any(|tool| job_token_of(tool, applied_by).is_some());
        let component = declared.channel.component.clone();
        let name = declared.name.clone();
        let Credentials { keys, job_token } = credentials_of(targets, tools, declared)?;
        installations.push(WorkflowInstallation {
            component,
            name,
            credentials: keys,
            job_token,
        });
    }

    let mut job_token: Vec<CredentialName> = installations
        .iter()
        .flat_map(|i| i.job_token.iter().cloned())
        .collect();
    job_token.sort();
    job_token.dedup();
    let sign_in = secrets.map_or(&[][..], Secrets::sign_in);
    let text = text(branch, &branches, action, sign_in, &job_token, uses);
    Ok(WrittenWorkflow {
        branches,
        installations,
        text,
    })
}

/// What the job's own token is for, as the workflow's header says it.
#[derive(Clone, Copy, Default)]
struct Uses {
    /// The GitHub release of an installation.
    releases: bool,
    /// Telling GitHub of a deploy.
    tells: bool,
}

/// Those of `tools` that are told of `declared`'s deploys.
fn told_of<'a>(
    tools: &'a [ToolTold],
    declared: &DeclaredInstallation,
) -> impl Iterator<Item = &'a ToolTold> {
    let installation = InstallationId::of(&declared.channel, &declared.name);
    tools.iter().filter(move |tool| tool.told_of(&installation))
}

/// The credentials that an installation's target and the tools told of its
/// deploys name, each once in order by name, parted into its keys and the
/// job's own token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Credentials {
    pub keys: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
}

/// Whether a job of `github-actions` runs the deploy that `applied_by`
/// runs.
pub(crate) fn in_github_actions(applied_by: Option<&AppliedBy>) -> bool {
    matches!(applied_by, Some(AppliedBy::Ci(ci)) if ci == GITHUB_ACTIONS)
}

/// Whether the credentials of the target `table` names are the job's own
/// token and no key: a `github_release` target's where `github-actions`
/// runs the installation. On a host there is no such token, so a release's
/// credential is a key as any other.
pub(crate) fn takes_the_job_token(table: &TargetTable, applied_by: Option<&AppliedBy>) -> bool {
    table.profile.as_str() == GITHUB_RELEASE && in_github_actions(applied_by)
}

/// The credential of a GitHub release in a job whose table names none, and
/// what tells GitHub of a deploy there: the job's own token, by timber's name
/// (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
const JOB_TOKEN: &str = "TIMBER_GITHUB_TOKEN";

/// The name of the job's own token, where it is what tells `tool` of a
/// deploy that `applied_by` runs, whatever `credential` its table names:
/// timber's own `github`, where `github-actions` runs the deploy. A
/// repository's own definition of `github` is a program's, told with its
/// table's key.
pub(crate) fn job_token_of(
    tool: &ToolTold,
    applied_by: Option<&AppliedBy>,
) -> Option<CredentialName> {
    let told = tool.definition.is_none()
        && tool.adapter.as_str() == GITHUB
        && in_github_actions(applied_by);
    told.then(|| CredentialName::of(JOB_TOKEN).expect("the job token's name is a credential's"))
}

/// The settings that the target `table` names is handed, as written, and
/// where its credentials are the job's own token
/// ([`takes_the_job_token`]), with [`JOB_TOKEN`] for a `credential` that it
/// does not name. A repository's own definition of `github_release` reads
/// its own settings, so a table of it is handed as written.
pub(crate) fn settings_of(table: &TargetTable, applied_by: Option<&AppliedBy>) -> Value {
    let mut settings = table.settings.clone();
    if table.definition.is_some() || !takes_the_job_token(table, applied_by) {
        return settings;
    }
    if let Some(named) = settings.as_object_mut() {
        if !named.contains_key("credential") && !named.contains_key("credentials") {
            named.insert("credential".into(), JOB_TOKEN.into());
        }
    }
    settings
}

/// The credentials that `declared`'s target answers for it, the target
/// found as an apply finds it, each the job's own token or a key as
/// [`takes_the_job_token`] says, and beside them the key of each of `tools`
/// that is told of its deploys, or the job's own token as [`job_token_of`]
/// says. A tool that takes no key has none, and one whose table names none
/// is named by the apply that it is not told of.
pub(crate) fn credentials_of(
    targets: Targets<'_>,
    tools: &[ToolTold],
    declared: DeclaredInstallation,
) -> SeamResult<Credentials> {
    let mut named = Credentials::default();
    for tool in told_of(tools, &declared).filter(|tool| tool.takes_a_key()) {
        match job_token_of(tool, declared.applied_by.as_ref()) {
            Some(token) => named.job_token.push(token),
            None => named.keys.extend(tool.credential.clone()),
        }
    }
    named.targets(targets, declared)?;
    for names in [&mut named.keys, &mut named.job_token] {
        names.sort();
        names.dedup();
    }
    Ok(named)
}

impl Credentials {
    /// Adds what `declared`'s target names; nothing where it names no
    /// target.
    fn targets(&mut self, targets: Targets<'_>, declared: DeclaredInstallation) -> SeamResult<()> {
        let Some(table) = declared.target else {
            return Ok(());
        };
        let releases = takes_the_job_token(&table, declared.applied_by.as_ref());
        let found = targets.of(&table)?;
        let installation = Installation {
            name: declared.name,
            channel: declared.channel,
            waits: declared.waits,
            settings: settings_of(&table, declared.applied_by.as_ref()),
        };
        let credentials = found.target().credentials(&installation)?;
        let names = if releases {
            &mut self.job_token
        } else {
            &mut self.keys
        };
        names.extend(credentials);
        Ok(())
    }
}

/// `component`'s installation `name` as an answer names it.
pub(crate) fn installation_named(
    component: &Option<ComponentName>,
    name: &InstallationName,
) -> String {
    match component {
        None => format!("installation {name}"),
        Some(component) => format!("installation {name} of {component}"),
    }
}

/// `text` as a string of a GitHub expression: in `'`, each `'` doubled.
fn expression_string(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// The governed branch in the push trigger's list: as written where it
/// is letters, digits, `.`, `_`, `-` and `/` and begins with a letter or
/// a digit, and otherwise in `'`, each `'` doubled.
fn branch_entry(branch: &Branch) -> String {
    let text = branch.as_str();
    let plain = text.starts_with(|c: char| c.is_ascii_alphanumeric())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'));
    if plain {
        text.to_string()
    } else {
        expression_string(text)
    }
}

/// The workflow's bytes, line by line in a fixed order: the header saying
/// that it is written from the policy beside it, and naming the governed
/// branch; the triggers, a push of the branch and of each
/// branch a pattern names, their deletion where a pattern is declared,
/// and the cloud's dispatch with its six inputs; no permission for the
/// workflow; and the one job, its condition on a deletion where a pattern
/// is declared, its machine, the set of secrets named for the dispatch's
/// component and installation, `repository` where it names no component,
/// with no deployment of its own, its concurrency, its four permissions,
/// its variables, the address that `timber init` kept for the dispatch's
/// installation and each of `sign_in`, in its order, as GitHub gives them
/// to the job, then each of `job_token` as the job's own token; and its one step,
/// timber's action, at the commit `action` names where it names one and at
/// `v1` otherwise, reading the drive from the repository's variable. Where
/// `action` names a commit, and where `sign_in` or
/// `job_token` names one, the header says so, with each of the `uses` of the
/// job's token.
fn text(
    branch: &Branch,
    patterns: &[BranchPattern],
    action: Option<&ActionCommit>,
    sign_in: &[String],
    job_token: &[CredentialName],
    uses: Uses,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut line = |text: &str| lines.push(text.to_string());
    line("# Written by `timber init actions` from the policy beside it:");
    line(&format!(
        "# a push of {branch} or of a branch that a channel pattern names, the"
    ));
    line("# deletion of such a branch, and the cloud's dispatch each run this one");
    line("# job, whose one step is timber's action");
    line("# (every-merge-and-each-deploy-runs-one-timber-workflow). The job is");
    line("# handed where the keys of the dispatch's installation are, as GitHub");
    line("# gives it to that installation");
    line("# (timber-gets-each-credential-through-secretspec); `timber init actions`");
    line("# names what each place holds, and with --force writes this file again.");
    line("# The variable SECRETSPEC_PROVIDER is the address of the installation's");
    line("# keys that `timber init` checked and kept: an apply whose policy names");
    line("# another is refused.");
    if !sign_in.is_empty() {
        line("# Each variable TIMBER_SIGN_IN_<NAME> is what opens that address, a name");
        line("# in the policy's sign_in, from the installation's own secret of that");
        line("# name, which `timber init` put there.");
    }
    if action.is_some() {
        line("# timber's release is stuck, so the step names timber's action at the");
        line("# commit the policy's [workflow] action names, by its full hash, in");
        line("# place of v1");
        line("# (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).");
    }
    if uses.releases {
        line("# Each credential of a GitHub release is the job's own token, which");
        line("# contents: write lets make the release in this repository.");
    }
    if uses.tells {
        line(&format!(
            "# {JOB_TOKEN} is the job's own token, which deployments: write"
        ));
        line("# lets show each deploy in this repository.");
    }
    line("name: timber");
    line("on:");
    line("  push:");
    let pushed: Vec<String> = std::iter::once(branch_entry(branch))
        .chain(
            patterns
                .iter()
                .map(|p| expression_string(&format!("{}/**", p.prefix()))),
        )
        .collect();
    line(&format!("    branches: [{}]", pushed.join(", ")));
    if !patterns.is_empty() {
        line("  delete:");
    }
    line("  workflow_dispatch:");
    line("    inputs:");
    line("      drive: {required: true}");
    line("      component: {}");
    line("      environment: {}"); // boom: allow environment
    line("      channel: {}");
    line("      after: {}");
    line("      machine: {}");
    line("permissions: {}");
    line("jobs:");
    line("  timber:");
    if !patterns.is_empty() {
        let starts = patterns
            .iter()
            .map(|p| {
                format!(
                    "startsWith(github.event.ref, {})",
                    expression_string(&format!("{}/", p.prefix()))
                )
            })
            .collect::<Vec<_>>()
            .join(" || ");
        line(&format!(
            "    if: github.event_name != 'delete' || (github.event.ref_type == 'branch' && ({starts}))"
        ));
    }
    line("    runs-on: ${{ inputs.machine || 'ubuntu-latest' }}");
    line("    environment:"); // boom: allow environment
    line("      name: ${{ inputs.environment && format('{0}-{1}', inputs.component || 'repository', inputs.environment) || '' }}"); // boom: allow environment
    line("      deployment: false");
    line("    concurrency:");
    // The group of every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a
    // (proposed): a deletion runs in its own branch's group, and the group
    // ends with the component, so one component's follow never takes the
    // place of another's. It departs from the accepted @cd1675e7209f until
    // the person accepts @7f26827cd36a.
    line("      group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}"); // boom: allow environment
    line("      cancel-in-progress: false");
    line("    permissions:");
    line("      contents: write");
    line("      deployments: write");
    line("      id-token: write");
    line("      packages: write");
    line("    env:");
    line("      SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}");
    for name in sign_in {
        let variable = sign_in_variable(name);
        line(&format!("      {variable}: ${{{{ secrets.{variable} }}}}"));
    }
    for name in job_token {
        line(&format!("      {name}: ${{{{ github.token }}}}"));
    }
    line("    steps:");
    match action {
        Some(commit) => line(&format!("      - uses: {ACTION_REPOSITORY}@{commit}")),
        None => line(&format!("      - uses: {ACTION}")),
    }
    line("        with:");
    line("          drive: ${{ vars.TIMBER_DRIVE }}");
    let mut text = lines.join("\n");
    text.push('\n');
    text
}
