//! GitHub Actions, the CI service that runs an installation whose policy
//! says `runs = { ci = "github-actions" }`
//! (each-tool-takes-github-where-it-already-makes-a-choice), and the one
//! workflow it runs timber by, `.github/workflows/timber.yml`,
//! that every merge into the governed branch or into a branch a channel
//! pattern names, the deletion of such a branch, and each deploy the
//! cloud asks for run: one job whose one step is timber's action, and no
//! other step (every-merge-and-each-deploy-runs-one-timber-workflow,
//! timber-runs-in-a-ci-job-by-its-own-action,
//! a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action). All that
//! timber knows of that file is here, and `timber init actions` and `timber
//! check` read it here (the-core-names-no-outside-system).
//!
//! Where the policy names something else than GitHub Actions for its publish,
//! no push and no deletion runs it: the cloud's dispatch alone is left, for the
//! installations that GitHub Actions applies
//! (a-publish-names-what-runs-it-as-an-apply-does).
//!
//! The text is made from the governed branch, and from what starts a publish,
//! the channel patterns, the commit of timber's action, the names in `sign_in` and the
//! credentials of each GitHub release, and whether GitHub is told of a
//! deploy, that the policy in the checkout names, committed or not, so the
//! policy and the workflow land in one merge (the-policy-is-read-from-a-landed-revision,
//! each-bolt-moves-an-alpha-channel-of-its-own): the step names that
//! commit by its full hash while timber's release is stuck, and `v1`
//! where the policy names none
//! (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build). The job's
//! variables are the address of the dispatch's installation's place and each
//! sign-in that `[secrets]` names, as GitHub gives them to that
//! installation, and each credential of a GitHub release and that which
//! tells GitHub of a deploy as the job's own token, so the file names no
//! other credential, no provider's variable, no installation and no value; it names no registry, since a job learns
//! its registry when it signs in
//! (timber-binds-the-registry-of-the-checkouts-drive), and no revision,
//! host, drive or timber version, so the same policy writes the same
//! bytes.
//!
//! Beside the text, the answer names each installation applied in CI with
//! the credentials that its target and the tools told of its deploys name,
//! as the core gives them ([`installations_in_ci`]). It asks the policy, the
//! targets and the tools, never the landing, and writes nothing: the command writes the file
//! (every-surface-renders-the-one-cores-answer).

#[cfg(test)]
mod tests;

use timber_core::{installations_in_ci, InstallationRun, Targets};
use timber_seams::{
    printable, sign_in_variable, ActionCommit, AppliedBy, Branch, BranchPattern, CiWords,
    CredentialName, SeamResult, Seams, Secrets, StartedBy, Tools, WorkflowPolicy,
};

/// Where the workflow is written, under the checkout's root.
pub const WORKFLOW: &str = ".github/workflows/timber.yml";

/// The CI service whose installations' applies the workflow runs, as the
/// policy names it: the cloud dispatches the workflow's job for them alone.
pub const GITHUB_ACTIONS: &str = "github-actions";

/// The job's own token, by timber's name: the credential of a release whose
/// table names none, and what tells GitHub of a deploy, where GitHub Actions
/// runs it
/// (a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys).
pub const JOB_TOKEN: &str = "TIMBER_GITHUB_TOKEN";

/// GitHub Actions, and what the core's refusals say of it, since the core
/// names no forge (the-core-names-no-outside-system,
/// each-tool-takes-github-where-it-already-makes-a-choice): where a person
/// runs the setup and which address is kept
/// (a-repository-names-once-where-its-deploys-keys-are), and what two
/// installations of one joined name would share
/// (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
pub const WORDS: CiWords = CiWords {
    service: GITHUB_ACTIONS,
    setup_on: "a machine that is signed in to GitHub",
    keeps_none: "GitHub keeps none for it",
    shares: "one on GitHub",
};

/// timber's action, the job's one step
/// (timber-runs-in-a-ci-job-by-its-own-action), at its major version
/// where the policy names no commit of it.
pub const ACTION: &str = "boomdrivedev/timber-action@v1";

/// timber's action, which the step names at a commit the policy names.
pub const ACTION_REPOSITORY: &str = "boomdrivedev/timber-action";

/// Whether a job of GitHub Actions runs what `applied_by` runs.
pub fn runs(applied_by: Option<&AppliedBy>) -> bool {
    matches!(applied_by, Some(AppliedBy::Ci(ci)) if ci == GITHUB_ACTIONS)
}

/// What starts a publish where GitHub Actions does not, as the header names
/// it; none where it does, or where the policy names nothing, since the
/// workflow of a repository that names nothing publishes at each merge.
fn elsewhere(publish: Option<&StartedBy>) -> Option<String> {
    match publish? {
        StartedBy::Ci(service) if service == GITHUB_ACTIONS => None,
        StartedBy::Ci(service) => Some(service.clone()),
        StartedBy::Kind(kind) => Some(format!("the kind {}", printable(kind))),
        StartedBy::Schedule(scheduler) => Some(format!("the scheduler {}", printable(scheduler))),
    }
}

/// The workflow and what of the policy it is made from: the branch patterns
/// its push and deletion triggers name, none where GitHub Actions starts no
/// publish, each once in order by prefix; each
/// installation that GitHub Actions runs, by component and then name, with
/// the credentials its place holds; and `text`, the file's bytes, made from
/// the governed branch, the patterns, the commit of timber's action, the
/// names in `sign_in` and the credentials that are the job's token alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenWorkflow {
    pub branches: Vec<BranchPattern>,
    pub installations: Vec<InstallationRun>,
    pub text: String,
}

/// The workflow made from what the policy in the checkout declares for
/// it (the-policy-is-read-from-a-landed-revision), `branch` the governed
/// branch, whose pushes it runs on: the policy's one answer, asked once and
/// before any target, and then what [`written_from`] makes of it. An answer
/// of the policy that is refused, unreadable or absent is the answer, and
/// nothing after it is asked.
pub fn workflow(seams: &Seams, branch: &Branch) -> SeamResult<WrittenWorkflow> {
    written_from(
        branch,
        seams.policy.workflow()?,
        Targets::bound_in(seams),
        seams.tools.as_ref(),
    )
}

/// The workflow that `policy` makes, read from anywhere: `branch`, which a
/// push of runs it, what starts a publish, the channel patterns, the declared installations, whose
/// targets are found among `targets`, the tools told of their deploys, which
/// `tools` answers of, the commit of timber's action it names, and its
/// `[secrets]`, of which the file holds the names in `sign_in` alone.
/// [`workflow`] makes it of the policy in the checkout, and `timber check` of
/// the same policy, to hold the checkout's file to it. An installation that
/// GitHub Actions does not run is left out before any is judged, and so is a
/// pattern of branches that are no bolts, which make no version. Two that it
/// runs and that join into one name are refused as [`installations_in_ci`]
/// refuses them: the job names its set of secrets by the joined name, and
/// GitHub keeps one of a name in a repository.
pub fn written_from(
    branch: &Branch,
    policy: WorkflowPolicy,
    targets: Targets<'_>,
    tools: &dyn Tools,
) -> SeamResult<WrittenWorkflow> {
    let WorkflowPolicy {
        patterns,
        installations: mut declared,
        tools: told,
        action,
        secrets,
        publish,
    } = policy;
    let elsewhere = elsewhere(publish.as_ref());
    let mut branches: Vec<BranchPattern> = patterns
        .into_iter()
        .map(|pattern| pattern.branches)
        .filter(|branches| elsewhere.is_none() && branches.of_bolts())
        .collect();
    branches.sort_by(|a, b| a.prefix().cmp(b.prefix()));
    branches.dedup_by(|a, b| a.prefix() == b.prefix());

    declared.retain(|installation| runs(installation.applied_by.as_ref()));
    let installations = installations_in_ci(declared, &told, targets, tools, &WORDS)?;

    let token = JobToken::of(&installations);
    let sign_in = secrets.as_ref().map_or(&[][..], Secrets::sign_in);
    let publish = match &elsewhere {
        None => Publishes::Here(branch, &branches),
        Some(starts) => Publishes::Elsewhere(starts),
    };
    let text = text(&publish, action.as_ref(), sign_in, &token);
    Ok(WrittenWorkflow {
        branches,
        installations,
        text,
    })
}

/// Each name that the job gives its own token by, once in order, and what it
/// is for, as the workflow's header says it.
struct JobToken {
    names: Vec<CredentialName>,
    /// The credential of an installation's target, a GitHub release's.
    releases: bool,
    /// Telling GitHub of a deploy.
    tells: bool,
}

impl JobToken {
    fn of(installations: &[InstallationRun]) -> JobToken {
        let both = |i: &InstallationRun| [i.job_token.clone(), i.tools_token.clone()].concat();
        let mut names: Vec<CredentialName> = installations.iter().flat_map(both).collect();
        names.sort();
        names.dedup();
        JobToken {
            names,
            releases: installations.iter().any(|i| !i.job_token.is_empty()),
            tells: installations.iter().any(|i| !i.tools_token.is_empty()),
        }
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

/// Where the repository's publish starts: here, at a push of the governed
/// branch or of one that a pattern names; or elsewhere, by what is named.
enum Publishes<'a> {
    Here(&'a Branch, &'a [BranchPattern]),
    Elsewhere(&'a str),
}

/// The workflow's bytes, line by line in a fixed order: the header saying
/// that it is written from the policy beside it, and naming the governed
/// branch, or what starts a publish elsewhere; the triggers, a push of the
/// branch and of each
/// branch a pattern names, their deletion where a pattern is declared,
/// neither of them where a publish starts elsewhere,
/// and the cloud's dispatch with its inputs; no permission for the
/// workflow; and the one job, its condition on a deletion where a pattern
/// is declared, its machine, the set of secrets named for the dispatch's
/// component and installation, `repository` where it names no component,
/// with no deployment of its own, its concurrency, its four permissions,
/// its variables, the address that `timber init` kept for the dispatch's
/// installation and each of `sign_in`, in its order, as GitHub gives them
/// to the job, then each name of `token` as the job's own token; and its one step,
/// timber's action, at the commit `action` names where it names one and at
/// `v1` otherwise, reading the drive from the repository's variable. Where
/// `action` names a commit, and where `sign_in` names one, the header says so,
/// as it says each thing that `token` is for.
fn text(
    publish: &Publishes<'_>,
    action: Option<&ActionCommit>,
    sign_in: &[String],
    token: &JobToken,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut line = |text: &str| lines.push(text.to_string());
    line("# Written by `timber init actions` from the policy beside it:");
    match publish {
        Publishes::Here(branch, _) => {
            line(&format!(
                "# a push of {branch} or of a branch that a channel pattern names, the"
            ));
            line("# deletion of such a branch, and the cloud's dispatch each run this one");
            line("# job, whose one step is timber's action");
        }
        Publishes::Elsewhere(starts) => {
            line("# the cloud's dispatch alone runs this one job, whose one step is");
            line("# timber's action. No push runs it, since the policy's [publish] names");
            line(&format!("# {starts}"));
            line("# (a-publish-names-what-runs-it-as-an-apply-does)");
        }
    }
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
    if token.releases {
        line("# Each credential of a GitHub release is the job's own token, which");
        line("# contents: write lets make the release in this repository.");
    }
    if token.tells {
        line(&format!(
            "# {JOB_TOKEN} is the job's own token, which deployments: write"
        ));
        line("# lets show each deploy in this repository.");
    }
    line("name: timber");
    line("on:");
    let patterns = match publish {
        Publishes::Here(branch, patterns) => {
            line("  push:");
            let pushed: Vec<String> = std::iter::once(branch_entry(branch))
                .chain(
                    patterns
                        .iter()
                        .map(|p| expression_string(&format!("{}/**", p.prefix()))),
                )
                .collect();
            line(&format!("    branches: [{}]", pushed.join(", ")));
            *patterns
        }
        Publishes::Elsewhere(_) => &[],
    };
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
    // The start that the job's apply runs under, which the cloud wrote
    // (each-run-of-an-apply-records-its-begin-and-its-end-under-its-start).
    line("      start: {}");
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
    // No run of an apply goes on after its start lapsed
    // (one-apply-of-an-installation-runs-at-a-time).
    line("    timeout-minutes: 60");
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
    for name in &token.names {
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
