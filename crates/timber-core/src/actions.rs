//! `timber init actions`: the one workflow, `.github/workflows/timber.yml`,
//! that every merge into the governed branch or into a branch a channel
//! pattern names, the deletion of such a branch, and each deploy the
//! cloud asks for run: one job whose one step is timber's action
//! (every-merge-and-each-deploy-runs-one-timber-workflow,
//! timber-runs-in-a-ci-job-by-its-own-action). It is made from the policy
//! at the governed branch's landed head alone
//! (the-policy-is-read-from-a-landed-revision): its triggers from the
//! channel patterns (each-bolt-moves-an-alpha-channel-of-its-own), and the
//! credentials its step passes from the targets of the installations
//! applied in CI, each asked of its target, which reads its own settings
//! and opens no credential (timber-keeps-no-credential). The step names no
//! registry, since a job learns its registry when it signs in
//! (timber-binds-the-registry-of-the-checkouts-drive). The file names no
//! revision, host, registry, drive or timber version, so the same policy
//! writes the same bytes.
//!
//! It asks the landing, the policy and the targets' credentials, and
//! writes nothing: the command writes the file the answer carries, and
//! every surface renders this one answer
//! (every-surface-renders-the-one-cores-answer).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use timber_seams::{
    AppliedBy, Branch, BranchPattern, ComponentName, CredentialName, Installation,
    InstallationName, Revision, Seam, SeamError, SeamResult, Seams, Source, Why,
};

use crate::apply::target_of;
use crate::{declared, policy_channels_at, History, Landed, BOUND};

/// Where the workflow is written, under the checkout's root.
pub const WORKFLOW: &str = ".github/workflows/timber.yml";

/// The CI service whose installations' applies this workflow runs: the
/// cloud dispatches this job for them alone.
pub const GITHUB_ACTIONS: &str = "github-actions";

/// The line that opens the room for one step of the repository's own,
/// at the steps' indentation, before timber's action.
pub const ROOM_OPEN: &str = "      # timber: your own step, before timber's action";

/// The line that closes the room for the repository's own step.
pub const ROOM_CLOSE: &str = "      # timber: end of your own step";

/// timber's action, the job's one step of timber's
/// (timber-runs-in-a-ci-job-by-its-own-action).
pub const ACTION: &str = "boomdrivedev/timber-action@v1";

/// What the workflow is asked: the branch whose landed head holds the
/// policy it is made from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsAsk {
    pub branch: Branch,
}

/// One credential the workflow's step passes: its name, the secret and
/// the job's variable its value is read from, `TIMBER_<NAME>`, and each
/// installation applied in CI that names it, by component and then name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowCredential {
    pub name: CredentialName,
    pub secret: String,
    pub installations: Vec<(Option<ComponentName>, InstallationName)>,
}

/// The workflow made from the policy at `revision`, the branch's landed
/// head: the branch patterns its push and deletion triggers name, each
/// once in order by prefix; the credentials its step passes, each once in
/// order by name; and `text`, the file's bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsWorkflow {
    pub branch: Branch,
    pub revision: Revision,
    pub branches: Vec<BranchPattern>,
    pub credentials: Vec<WorkflowCredential>,
    pub text: String,
}

fn policy() -> Source {
    Source::new(Seam::Policy, BOUND)
}

/// The workflow made from the policy at `ask.branch`'s head, in this
/// order: the head, once the landing says the branch landed it, refused
/// naming the branch and the revision before the policy is asked where it
/// has not (the-policy-is-read-from-a-landed-revision); the channels
/// answer, its patterns; the installations; the components declared; and,
/// for each installation whose apply runs in `github-actions` and that
/// names a target, the credentials its target answers, the target found
/// as an apply finds it. A refused, unreadable or absent answer of any of
/// these is the answer, and nothing after it is asked. A credential whose
/// name is not letters, digits, `-` and `_`, two whose names give one
/// secret, or a component or installation name holding a control
/// character is refused naming each.
pub fn actions(seams: &Seams, history: &History, ask: &ActionsAsk) -> SeamResult<ActionsWorkflow> {
    let head = history.head(&ask.branch)?;
    let landed = Landed::check(seams.landing.as_ref(), &ask.branch, &head)?;
    let channels = policy_channels_at(seams.policy.as_ref(), &landed)?;
    let installations = seams.policy.installations(landed.revision())?;
    let components = declared(seams, &landed)?.components.len();

    let mut branches: Vec<BranchPattern> = channels
        .patterns
        .into_iter()
        .map(|pattern| pattern.branches)
        .collect();
    branches.sort_by(|a, b| a.prefix().cmp(b.prefix()));
    branches.dedup_by(|a, b| a.prefix() == b.prefix());

    let mut named: BTreeMap<CredentialName, Vec<(Option<ComponentName>, InstallationName)>> =
        BTreeMap::new();
    for declared in installations {
        let in_ci = declared.applied_by == Some(AppliedBy::Ci(GITHUB_ACTIONS.into()));
        let (true, Some(table)) = (in_ci, declared.target) else {
            continue;
        };
        let found = target_of(seams, &table)?;
        let installation = Installation {
            name: declared.name,
            channel: declared.channel,
            waits: declared.waits,
            settings: table.settings,
        };
        for name in found.target().credentials(&installation)? {
            named.entry(name).or_default().push((
                installation.channel.component.clone(),
                installation.name.clone(),
            ));
        }
    }

    let credentials = credentials(named)?;
    let text = text(&ask.branch, &branches, &credentials, components > 1);
    Ok(ActionsWorkflow {
        branch: ask.branch.clone(),
        revision: head,
        branches,
        credentials,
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

/// Each installation that names a credential, as an answer names them.
fn installations_named(installations: &[(Option<ComponentName>, InstallationName)]) -> String {
    installations
        .iter()
        .map(|(component, name)| installation_named(component, name))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// The secret and the job's variable a credential's value is read from:
/// `TIMBER_` and its name in capitals, each `-` as `_`.
fn secret_of(name: &CredentialName) -> String {
    format!(
        "TIMBER_{}",
        name.as_str().to_ascii_uppercase().replace('-', "_")
    )
}

/// Each credential named, with its secret and the installations that name
/// it, each once, by component and then name; refused where a name holds
/// a character other than ASCII letters, digits, `-` and `_`, where a
/// component or an installation name holds a control character, or where
/// two names give one secret, naming each.
fn credentials(
    named: BTreeMap<CredentialName, Vec<(Option<ComponentName>, InstallationName)>>,
) -> SeamResult<Vec<WorkflowCredential>> {
    let refused = |words: String| SeamError::refused(&policy(), Why::Said, Some(words));
    let mut made: Vec<WorkflowCredential> = Vec::new();
    for (name, mut installations) in named {
        installations.sort();
        installations.dedup();
        let control = installations.iter().find(|(component, installation)| {
            component
                .as_ref()
                .is_some_and(|c| c.as_str().chars().any(char::is_control))
                || installation.as_str().chars().any(char::is_control)
        });
        if let Some((component, installation)) = control {
            return Err(refused(format!(
                "{} names the credential {name}, and a name holding a control character cannot be written in the workflow",
                installation_named(component, installation).escape_debug()
            )));
        }
        let form = !name.as_str().is_empty()
            && name
                .as_str()
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !form {
            return Err(refused(format!(
                "{} names the credential {:?}, and the workflow passes only a credential named by letters, digits, - and _, which its secret TIMBER_<NAME> is read from",
                installations_named(&installations),
                name.as_str()
            )));
        }
        made.push(WorkflowCredential {
            secret: secret_of(&name),
            name,
            installations,
        });
    }
    let mut by_secret: BTreeMap<&str, Vec<&WorkflowCredential>> = BTreeMap::new();
    for credential in &made {
        by_secret
            .entry(credential.secret.as_str())
            .or_default()
            .push(credential);
    }
    if let Some((secret, sharing)) = by_secret.into_iter().find(|(_, c)| c.len() > 1) {
        let each = sharing
            .iter()
            .map(|c| {
                format!(
                    "{}, named by {}",
                    c.name,
                    installations_named(&c.installations)
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        return Err(refused(format!(
            "the credentials {each} would each be read from the secret {secret}, and a repository holds one secret of a name: name them so their secrets differ"
        )));
    }
    Ok(made)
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

/// One credential's line of the step's `credentials`: its name and its
/// value, the job's variable where a step before timber's set it, else
/// the repository's secret, on a dispatch of an installation that names
/// it, of its component where `components`; blank on every other run,
/// which the action skips.
fn credential_line(credential: &WorkflowCredential, components: bool) -> String {
    let condition = credential
        .installations
        .iter()
        .map(|(component, installation)| {
            let installation = format!(
                "inputs.environment == {}", // boom: allow environment
                expression_string(installation.as_str())
            );
            match component {
                Some(component) if components => format!(
                    "(inputs.component == {} && {installation})",
                    expression_string(component.as_str())
                ),
                _ => installation,
            }
        })
        .collect::<Vec<_>>()
        .join(" || ");
    let secret = &credential.secret;
    format!(
        "            ${{{{ ({condition}) && format('{}={{0}}', env.{secret} || secrets.{secret}) || '' }}}}",
        credential.name
    )
}

/// The workflow's bytes, line by line in a fixed order: the header naming
/// the governed branch; the triggers, a push of the branch and of each
/// branch a pattern names, their deletion where a pattern is declared,
/// and the cloud's dispatch with its six inputs; no permission for the
/// workflow; and the one job, its condition on a deletion where a pattern
/// is declared, its machine, the set of secrets named for the dispatch's
/// installation, its concurrency, its three permissions, the room for the
/// repository's own step, and timber's action, passing each credential
/// where any is named.
fn text(
    branch: &Branch,
    patterns: &[BranchPattern],
    credentials: &[WorkflowCredential],
    components: bool,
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
    line("# (every-merge-and-each-deploy-runs-one-timber-workflow). Between its two");
    line("# `# timber:` lines the job keeps one step of your own, such as one that");
    line("# sets the job's variable TIMBER_<NAME> for a credential; name an action");
    line("# there at its full commit. `timber init actions --force` writes this");
    line("# file again and keeps that step.");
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
    line("    environment: ${{ inputs.environment }}"); // boom: allow environment
    line("    concurrency:");
    line("      group: timber-${{ inputs.component }}-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}"); // boom: allow environment
    line("      cancel-in-progress: false");
    line("    permissions:");
    line("      contents: write");
    line("      id-token: write");
    line("      packages: write");
    line("    steps:");
    line(ROOM_OPEN);
    line(ROOM_CLOSE);
    line(&format!("      - uses: {ACTION}"));
    line("        with:");
    line("          drive: ${{ vars.TIMBER_DRIVE }}");
    if !credentials.is_empty() {
        line("          credentials: |");
        for credential in credentials {
            line(&credential_line(credential, components));
        }
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}
