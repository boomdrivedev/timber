# Design

## Context

See proposal.md for why. What shapes the approach:

- `crates/timber-core/src/actions.rs` does four things: it picks the
  installations that `github-actions` runs and refuses two of one joined
  name; it asks each target for its credentials; it parts them into keys and
  the job's own token; and it writes the text. Only the last is about a
  workflow.
- `in_github_actions`, `takes_the_job_token` and `credentials_of` there also
  serve `apply.rs`, `reading.rs`, `setup.rs` and `place.rs`.
- Two callers want the text. `timber init actions` starts from the policy
  seam. `timber check` starts from the parts of a policy file it has read,
  with targets bound over nothing and no `Seams`.
- The policy's reader takes one CI service, `github-actions`
  (`CI_SERVICES` in `crates/timber-verify/src/policy/mod.rs`), so every
  installation with `AppliedBy::Ci` is one that GitHub runs.
- `timber-command` holds every profile. The core cannot import one.

## Goals / Non-Goals

**Goals:**

- One place in `timber-command` holds all that timber knows of the workflow.
- The part of the core that stays has no constant of GitHub's under another
  name or in another file of the core.
- The same bytes, proved by texts recorded before the code moves.

**Non-Goals:**

- A seam for workflows, or a second CI service.
- Other words, JSON or exits from any command.

## Decisions

### 1. The profile is a module of functions and no seam

`crates/timber-command/src/profiles/workflow/github/mod.rs`, with its tests
in `tests.rs` beside it, holds:

```rust
pub const WORKFLOW: &str = ".github/workflows/timber.yml";
pub const GITHUB_ACTIONS: &str = "github-actions";
pub const ACTION: &str = "boomdrivedev/timber-action@v1";
pub const ACTION_REPOSITORY: &str = "boomdrivedev/timber-action";

/// Whether a job of GitHub Actions runs what `applied_by` runs.
pub fn runs(applied_by: Option<&AppliedBy>) -> bool;

pub struct WrittenWorkflow {
    pub branches: Vec<BranchPattern>,
    pub installations: Vec<InstallationRun>,
    pub text: String,
}

/// From the policy in the checkout, asked once.
pub fn workflow(seams: &Seams, branch: &Branch) -> SeamResult<WrittenWorkflow>;

/// From a policy's parts, as `timber check` has them.
pub fn written_from(
    branch: &Branch,
    patterns: Vec<ChannelPattern>,
    declared: Vec<DeclaredInstallation>,
    targets: Targets<'_>,
    action: Option<&ActionCommit>,
    secrets: Option<&Secrets>,
) -> SeamResult<WrittenWorkflow>;
```

`text`, `branch_entry` and `expression_string` move with them, unchanged.
`written_from` asks the core for the installations and keeps those that
`runs` says are GitHub's. `workflow` asks `Policy::workflow` alone, so a
policy that cannot be read is still the answer before any target is asked.

The commands call the module by name, since `timber init actions` and `runs =
{ ci = "github-actions" }` are the choice of GitHub. `profiles/setup` is the
precedent: systems that one command reaches, behind no seam.

- Not taken: a `Workflow` seam bound in `Seams`. It would have one profile and
  one caller, `timber check` binds no `Seams`, and nothing in the policy could
  choose another.
- Not taken: the profile in `commands/init/`. `timber check` needs it too, and
  code outside a profile names no forge.

### 2. The core gives runs, in `actions.rs`

```rust
pub struct InstallationRun {
    pub component: Option<ComponentName>,
    pub name: InstallationName,
    pub applied_by: AppliedBy,
    pub credentials: Vec<CredentialName>,
    pub job_token: Vec<CredentialName>,
}

pub fn installations_in_ci(
    declared: Vec<DeclaredInstallation>,
    targets: Targets<'_>,
) -> SeamResult<Vec<InstallationRun>>;
```

It keeps the installations whose `applied_by` is `AppliedBy::Ci`, sorts them,
refuses two of one joined name before any target is asked, and asks each
target its credentials. `actions`, `ActionsAsk`, `ActionsWorkflow`,
`WrittenWorkflow`, `written_from`, `text` and the constants leave the core.
`Credentials`, `credentials_of` and `installation_named` stay.

`InstallationRun` names what runs each installation, which the command's JSON
does not print today. `init.rs` keeps its own `WorkflowInstallation` of
`component`, `name`, `credentials` and `job_token`, made from an
`InstallationRun`, so `--json` prints the same keys.

- Not taken: the profile hands the service's name to the core. The core has no
  use for the name, and the answer would not say what runs each installation.

### 3. The target says who gives its credentials

`Target` gains one operation:

```rust
/// Whether `runs`, what runs an installation, gives the credentials that
/// the target answers for it, so that none is a key of its place.
fn run_gives_credentials(&self, runs: &AppliedBy) -> SeamResult<bool>;
```

It has no default body, so a stand-in that wraps a target cannot forget to
hand it through. `Adapter` answers yes where its definition's name is
`adapter::github_release::NAME` and `workflow::github::runs` says yes. That is
the rule of today, which goes by the profile's name, so a definition of a
repository's or a host's own under that name is still given the job's token.
`Dash0` and `ClanPush` answer no.

The core asks it in the three places that called `takes_the_job_token`:
`credentials_of`, `reading.rs`'s `target` and step 7 of `apply`. Each asks only
once the target has named a credential and only where something runs the
installation, so a target with none is asked nothing more.

- Not taken: `takes_the_job_token` moved to `place.rs` or to `timber-seams`.
  Neither is a profile, and the seams' code names no tool either.
- Not taken: a key in an adapter's TOML definition. It is a new form for every
  author of a definition, for a fact that one target has.

### 4. `place.rs` and `setup.rs` name no service

`place.rs` chooses its words by `AppliedBy::Ci`, through a `pub(crate) fn
in_ci` in `actions.rs`. `SetupInstallation::in_github_actions` goes, and
`commands/init/setup.rs` asks `workflow::github::runs(applied_by)` in its
place, since it tells GitHub from another CI service (`Read::Other`). No
answer changes: the policy's reader takes no other service.

### 5. The bytes are recorded before the code moves

Five snapshots hold whole texts today. None holds a channel pattern, whose
lines are `delete:`, the job's `if` and the longer `branches`. So the first
task records a sixth from today's code, a policy with every part at once.
Then the six snapshot files move to
`crates/timber-command/src/profiles/workflow/github/snapshots/` by `git mv`
with no edit of their contents, and insta compares each with the profile's
text. insta names a file by its module and its test, so the files' names
change and their contents do not.

### 6. A test in the core holds the file

A test of `crates/timber-core/tests/core/actions.rs` reads
`src/actions.rs` with `include_str!` and refuses `github` in any case. It is
one file, since the rest of the core still says the word in refusals and
comments (proposal.md, out of scope).

## Risks / Trade-offs

- [A fake bound as `github_release` no longer means a job's token by its name]
  → each test of the core that relies on it says so with the fake's setter,
  and the tests that a release takes the job's token fail until it does.
- [Tests that list a target's calls see one more] → the filters that leave out
  `TargetOp::Credentials` and `TargetOp::Outputs` leave out the new one too.
- [A snapshot accepted again during the move would hide a changed byte] → the
  check of that task shows each snapshot as a rename with no content changed.
