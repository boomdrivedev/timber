//! `timber init actions`: the one workflow, `.github/workflows/timber.yml`,
//! that every merge into the governed branch or into a branch a channel
//! pattern names, the deletion of such a branch, and each deploy the
//! cloud asks for run: one job whose one step is timber's action, and no
//! other step (every-merge-and-each-deploy-runs-one-timber-workflow,
//! timber-runs-in-a-ci-job-by-its-own-action,
//! a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action).
//!
//! The text is made from the governed branch, the channel patterns and
//! the commit of timber's action the policy names at its landed head
//! alone (the-policy-is-read-from-a-landed-revision,
//! each-bolt-moves-an-alpha-channel-of-its-own): the step names that
//! commit by its full hash while timber's release is stuck, and `v1`
//! where the policy names none
//! (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build). The job's
//! variables name the store of the dispatch's installation and the token
//! that opens it, as GitHub gives them to that installation, and each
//! credential of a GitHub release as the job's own token, so the file
//! names no other credential, no installation and no value; it names no registry, since a job learns
//! its registry when it signs in
//! (timber-binds-the-registry-of-the-checkouts-drive), and no revision,
//! host, drive or timber version, so the same policy writes the same
//! bytes.
//!
//! The answer names, beside the text, each installation applied in CI
//! with the credentials its target names, which that installation's own
//! store holds (timber-gets-each-credential-through-secretspec): asked of
//! its target, which reads its own settings and no credential
//! (timber-keeps-no-credential). It asks the landing, the policy and the
//! targets, and writes nothing: the command writes the file the answer
//! carries, and every surface renders this one answer
//! (every-surface-renders-the-one-cores-answer).

use serde::{Deserialize, Serialize};
use timber_seams::{
    ActionCommit, AppliedBy, Branch, BranchPattern, ChannelPattern, ComponentName, CredentialName,
    DeclaredInstallation, Installation, InstallationName, Revision, Seam, SeamError, SeamResult,
    Seams, Source, Why,
};

use crate::{declared, policy_channels_at, History, Landed, Targets, BOUND};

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

/// What the workflow is asked: the branch whose landed head holds the
/// policy it is made from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsAsk {
    pub branch: Branch,
}

/// One installation whose apply runs in `github-actions`, of its
/// component where it is one's, and the credentials its target names,
/// each once in order by name: in `credentials`, each that its own store
/// holds; in `job_token`, each that the job gives as its own token, a
/// `github_release` target's; none where it names no target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowInstallation {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
    pub credentials: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
}

/// The workflow made from the policy at `revision`, the branch's landed
/// head: the branch patterns its push and deletion triggers name, each
/// once in order by prefix; the commit of timber's action the policy
/// names, none where it names none; each installation applied in CI, by
/// component and then name, with the credentials its
/// store holds; and `text`, the file's bytes,
/// made from the branch, the patterns, the commit and the credentials
/// that are the job's token alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsWorkflow {
    pub branch: Branch,
    pub revision: Revision,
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

fn policy() -> Source {
    Source::new(Seam::Policy, BOUND)
}

/// The workflow made from the policy at `ask.branch`'s head, in this
/// order: the head, once the landing says the branch landed it, refused
/// naming the branch and the revision before the policy is asked where it
/// has not (the-policy-is-read-from-a-landed-revision); the channels
/// answer, its patterns; the installations; the components declared; the
/// commit of timber's action; and,
/// for each installation whose apply runs in `github-actions` and that
/// names a target, the credentials its target answers, the target found
/// as an apply finds it. A refused, unreadable or absent answer of any of
/// these is the answer, and nothing after it is asked. Two installations
/// applied in CI of one name are refused naming each and the name, before
/// any target is asked: the job names its set of secrets by the
/// installation's name alone, and GitHub keeps one of a name in a
/// repository.
pub fn actions(seams: &Seams, history: &History, ask: &ActionsAsk) -> SeamResult<ActionsWorkflow> {
    let head = history.head(&ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let channels = policy_channels_at(seams.policy.as_ref(), &landed)?;
    let declared_installations = seams.policy.installations(landed.revision())?;
    declared(seams, &landed)?;
    let action = seams.policy.workflow_action(landed.revision())?;
    let written = written_from(
        &ask.branch,
        channels.patterns,
        declared_installations,
        Targets::bound_in(seams),
        action.as_ref(),
    )?;
    Ok(ActionsWorkflow {
        branch: ask.branch.clone(),
        revision: head,
        branches: written.branches,
        action,
        installations: written.installations,
        text: written.text,
    })
}

/// The workflow that a policy of these parts makes, read from anywhere:
/// `branch`, which a push of runs it, the channel `patterns`, the
/// `declared` installations, whose targets are found among `targets`, and
/// the commit of timber's `action` it names. [`actions`] makes it of the
/// policy at a landed revision, and `timber check` of a checkout's, to hold
/// the checkout's file to it.
pub fn written_from(
    branch: &Branch,
    patterns: Vec<ChannelPattern>,
    declared: Vec<DeclaredInstallation>,
    targets: Targets<'_>,
    action: Option<&ActionCommit>,
) -> SeamResult<WrittenWorkflow> {
    let mut branches: Vec<BranchPattern> = patterns
        .into_iter()
        .map(|pattern| pattern.branches)
        .collect();
    branches.sort_by(|a, b| a.prefix().cmp(b.prefix()));
    branches.dedup_by(|a, b| a.prefix() == b.prefix());

    let mut in_ci: Vec<_> = declared
        .into_iter()
        .filter(|declared| declared.applied_by == Some(AppliedBy::Ci(GITHUB_ACTIONS.into())))
        .collect();
    in_ci.sort_by(|a, b| (&a.channel.component, &a.name).cmp(&(&b.channel.component, &b.name)));
    one_of_each_name(&in_ci)?;

    let mut installations = Vec::with_capacity(in_ci.len());
    for declared in in_ci {
        let component = declared.channel.component.clone();
        let name = declared.name.clone();
        let releases = declared
            .target
            .as_ref()
            .is_some_and(|table| table.profile.as_str() == GITHUB_RELEASE);
        let mut credentials = match declared.target {
            None => Vec::new(),
            Some(table) => {
                let found = targets.of(&table)?;
                let installation = Installation {
                    name: declared.name,
                    channel: declared.channel,
                    waits: declared.waits,
                    settings: table.settings,
                };
                found.target().credentials(&installation)?
            }
        };
        credentials.sort();
        credentials.dedup();
        let (job_token, credentials) = if releases {
            (credentials, Vec::new())
        } else {
            (Vec::new(), credentials)
        };
        installations.push(WorkflowInstallation {
            component,
            name,
            credentials,
            job_token,
        });
    }

    let mut job_token: Vec<CredentialName> = installations
        .iter()
        .flat_map(|i| i.job_token.iter().cloned())
        .collect();
    job_token.sort();
    job_token.dedup();
    let text = text(branch, &branches, action, &job_token);
    Ok(WrittenWorkflow {
        branches,
        installations,
        text,
    })
}

/// `component`'s installation `name` as an answer names it.
fn installation_named(component: &Option<ComponentName>, name: &InstallationName) -> String {
    match component {
        None => format!("installation {name}"),
        Some(component) => format!("installation {name} of {component}"),
    }
}

/// Refused where two of `in_ci`, ordered by component and then name, have
/// one name, naming each and the name.
fn one_of_each_name(in_ci: &[DeclaredInstallation]) -> SeamResult<()> {
    let mut names: Vec<&InstallationName> = in_ci.iter().map(|i| &i.name).collect();
    names.sort();
    let Some(shared) = names.windows(2).find(|w| w[0] == w[1]).map(|w| w[0]) else {
        return Ok(());
    };
    let each = in_ci
        .iter()
        .filter(|i| &i.name == shared)
        .map(|i| installation_named(&i.channel.component, &i.name))
        .collect::<Vec<_>>()
        .join(" and ");
    Err(SeamError::refused(
        &policy(),
        Why::Said,
        Some(format!(
            "the {each} are each applied in CI under the name {shared}, and the job reads the GitHub set of secrets named for its installation, of which a repository keeps one of a name: name them apart"
        )),
    ))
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

/// The workflow's bytes, line by line in a fixed order: the header naming
/// the governed branch; the triggers, a push of the branch and of each
/// branch a pattern names, their deletion where a pattern is declared,
/// and the cloud's dispatch with its six inputs; no permission for the
/// workflow; and the one job, its condition on a deletion where a pattern
/// is declared, its machine, the set of secrets named for the dispatch's
/// installation with no deployment of its own, its concurrency, its four
/// permissions, its variables, the store of the dispatch's installation
/// and its token, then each of `job_token` as the job's own token; and its
/// one step, timber's action, at the commit `action` names where it names
/// one and at `v1` otherwise, reading the drive from the repository's
/// variable. Where `action` names a commit, and where
/// `job_token` names a credential, the header says so.
fn text(
    branch: &Branch,
    patterns: &[BranchPattern],
    action: Option<&ActionCommit>,
    job_token: &[CredentialName],
) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut line = |text: &str| lines.push(text.to_string());
    line(&format!(
        "# Written by `timber init actions` from the policy at {branch}'s landed head:"
    ));
    line(&format!(
        "# a push of {branch} or of a branch that a channel pattern names, the"
    ));
    line("# deletion of such a branch, and the cloud's dispatch each run this one");
    line("# job, whose one step is timber's action");
    line("# (every-merge-and-each-deploy-runs-one-timber-workflow). The job");
    line("# names the store of the credentials of the dispatch's installation, and");
    line("# the token that opens it, as GitHub gives them to that installation");
    line("# (timber-gets-each-credential-through-secretspec); `timber init actions`");
    line("# names what each store holds, and with --force writes this file again.");
    if action.is_some() {
        line("# timber's release is stuck, so the step names timber's action at the");
        line("# commit the policy's [workflow] action names, by its full hash, in");
        line("# place of v1");
        line("# (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build).");
    }
    if !job_token.is_empty() {
        line("# Each credential of a GitHub release is the job's own token, which");
        line("# contents: write lets make the release in this repository.");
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
    line("      name: ${{ inputs.environment }}"); // boom: allow environment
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
    line("      OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}");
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
