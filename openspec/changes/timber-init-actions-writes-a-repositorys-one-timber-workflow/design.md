# Design

## Context

See proposal.md, Why. The workflow's shape is the accepted decision's
(`every-merge-and-each-deploy-runs-one-timber-workflow@cd1675e7209f`,
its narrative `how-every-merge-runs-one-timber-workflow`): one file, one
job, one step, `boomdrivedev/timber-action@v1`, whose credentials are
the one secret `TIMBER_CREDENTIALS` of the dispatch's installation, and
whose job asks GitHub for no deployment record. Its concurrency group
is that of the version proposed after it, `@928206ae2eb5` (decision 5).
This change writes it. Today:

- timber has no `init` command. `sluice init actions` writes sluice's
  workflows (`sluice-runs-in-a-workflow-by-its-own-action`). Its run job
  runs the repository's own tasks, so it leaves a room between two
  `# sluice:` lines for the repository's own steps, read against what
  sluice writes by its text and by its parse as YAML, and carried over
  by `--force` (sluice's spec `repository-steps`).
- timber-action takes `credentials` as lines `<name>=<value>`, each
  becoming a file that timber's `[credentials]` names for the one run,
  and skips a blank input.
- The policy file reads no channel pattern. A table
  `[channels."alpha/*"]` is read today as a channel named `alpha/*`,
  auto where it writes no `policy`, which main's follow would move. The
  givens' fragment says the held givens `alpha/*` and `lts/*` come with
  pattern channels.
- An installation's target table is the target's own to read
  (`DeclaredInstallation.target`, "the target's own settings, which the
  target alone reads", seam-contracts' "A target reads its own settings
  alone"). Each profile names its credential its own way: the GitHub
  release, Dash0 and Nix cache targets by `credential`, an adapter by its
  installation's `credentials` map, the clan push by none.
- An installation's `runs` takes one key, `ci`, `kind` or `schedule`;
  `ci` names `github-actions` alone (`CI_SERVICES`).
- Boom's write hook refuses the old word for an installation in any
  file written, the dispatch's input name and GitHub's job key among
  them. A line that holds it passes when the same line holds
  `boom: allow` and the word.

## Goals / Non-Goals

**Goals:**

- One command writes the workflow from the policy at a landed head, the
  same bytes for the same policy, and reads a file already there against
  them.
- Every credential an installation applied in CI names reaches timber's
  action on that installation's dispatch alone, through its one secret,
  and no workflow names a credential.
- The command names, for each installation applied in CI, the
  credentials its secret holds, so the operator knows what to set.
- A channel pattern can be declared, so the workflow's triggers come
  from the policy.

**Non-Goals:**

- No channel is made from a pattern, moved, closed or shown; no
  publish, follow or apply reads a pattern (proposal.md, Out of scope).
- The command makes no GitHub environment and sets no secret <!-- boom: allow environment -->
  (proposal.md, Out of scope).
- The action's handling of a bolt's push, a deletion, `channel`,
  `machine`, `credentials` and each apply's record on GitHub is
  timber-action's.
- No conformance group changes: the patterns and the credentials answers
  are held by the seams' own tests and each profile's.

## Decisions

### 1. The core makes the workflow; the command reads and writes the file

`timber_core::actions` (`crates/timber-core/src/actions.rs`) takes
`ActionsAsk { branch }`, reads the branch's landed head as
`timber policy` does (`history.head`, `Landed::check`), asks the policy
seam for the channels answer and the installations, and asks each
installation whose `applied_by` is `Ci("github-actions")` its target's
credentials, the target found as apply finds it: made from the
repository's definition where the table carries one, else the bound
profile by its name. It answers `ActionsWorkflow { branch, revision,
branches, installations, text }`: `installations` each installation
applied in CI with its credentials (decision 6), and `text` the file's
bytes. A refused, unreadable or absent answer of any of these is the
answer, and nothing after it is asked.

`timber init actions` (`crates/timber/src/commands/init.rs`, a
subcommand `Init` holding `Actions`) renders that answer: it reads the
file at `.github/workflows/timber.yml`, reads it against `text`
(decision 8), writes or leaves it, and names each installation's
credentials. The binding is `For::Init`: the landing and the policy as
`For::Policy` binds them, every target profile as `For::Apply` builds
them, and the adapters' maker, with the store `Unopened` and no signer
bound to sign. Building a target opens no credential (host-bindings'
"The file names the credentials a target's tool reads"), so the command
reads none.

timber reads the policy at a landed revision, never from a checkout
(`the-policy-is-read-from-a-landed-revision`). `sluice init actions`
reads sluice's policy file in the working copy; that is sluice's own
reading of its own file, and this change keeps timber's invariant. A
repository lands its policy before it writes its workflow.

- Not taken: the command reads the checkout's policy file, as sluice's
  does. It breaks timber's invariant, and the workflow would follow
  patterns the governed branch does not hold.
- Not taken: the YAML made in the command. Every surface renders the
  one core's answer (`every-surface-renders-the-one-cores-answer`), and
  the core's tests over the fakes hold the workflow for every policy.

### 2. The file

For a policy declaring the one component `flake`, the pattern `alpha/*`
naming `bolt/*`, and the installation `cache-darwin` run by
`ci = "github-actions"` whose Nix cache table names
`credential = "cachix-boomdrive"`:

```yaml
# Written by `timber init actions` from the policy at main's landed head:
# a push of main or of a branch that a channel pattern names, the
# deletion of such a branch, and the cloud's dispatch each run this one
# job, whose one step is timber's action
# (every-merge-and-each-deploy-runs-one-timber-workflow). The step reads
# each credential from the secret TIMBER_CREDENTIALS that GitHub gives
# the dispatch's installation, as `timber init actions` names them, and
# `timber init actions --force` writes this file again.
name: timber
on:
  push:
    branches: [main, 'bolt/**']
  delete:
  workflow_dispatch:
    inputs:
      drive: {required: true}
      component: {}
      environment: {} # boom: allow environment
      channel: {}
      after: {}
      machine: {}
permissions: {}
jobs:
  timber:
    if: github.event_name != 'delete' || (github.event.ref_type == 'branch' && (startsWith(github.event.ref, 'bolt/')))
    runs-on: ${{ inputs.machine || 'ubuntu-latest' }}
    environment: # boom: allow environment
      name: ${{ inputs.environment }} # boom: allow environment
      deployment: false
    concurrency:
      group: timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }} # boom: allow environment
      cancel-in-progress: false
    permissions:
      contents: write
      deployments: write
      id-token: write
      packages: write
    steps:
      - uses: boomdrivedev/timber-action@v1
        with:
          drive: ${{ vars.TIMBER_DRIVE }}
          credentials: ${{ secrets.TIMBER_CREDENTIALS }}
```

The `# boom: allow environment` comments above are this document's, for
Boom's hook; the file timber writes holds none. The header names the
governed branch in place of `main` where `--branch` names another, and
`main` is that branch in `push`. With no pattern, `push` names the
branch alone, `on` names no `delete`, and the job no `if`. Nothing else
of the file depends on the policy: the installations and their
credentials are named by the command's answer, never in the file. The
text is built in Rust, line by line, in a fixed order, never from a
template file: a line that holds the dispatch's input name or GitHub's
job key carries `// boom: allow environment` in the source, so the hook
passes it and the file written holds no marker.

The step names no `registry`, and reads no `TIMBER_REGISTRY` variable:
a job learns its registry when it signs in
(`timber-binds-the-registry-of-the-checkouts-drive`). `drive` comes from
the repository's variable `TIMBER_DRIVE`, so the file names no host's
registry or drive (actions-workflow, "The same policy writes the same
file"). The dispatch names its drive too, and the action takes the two
only where they name the same.

`actionlint` 1.7.12, the shell's, passes the file, the job's
`deployment: false` among it.

### 3. A channel pattern is read, and kept apart from the channels

The workflow runs on a push of each branch a channel pattern names, so
the policy must declare one. The file's form is the accepted decision's
(`each-bolt-moves-an-alpha-channel-of-its-own`, point 1):

```toml
[channels."alpha/*"]
branches = "bolt/*"
prereleases = true
```

A channel table whose name ends in `/*` is a pattern; its `branches` is
one `<prefix>/*`. The profile reads `branches` alone of it, and answers
it in `PolicyChannels.patterns` (`ChannelPattern { component, name,
branches }`, `branches` a `BranchPattern` text type with `prefix()`),
never among `in_force` or `held`. `branches` joins `CHANNEL_KEYS`, so a
pattern's table is told from a component's in `tables()`, and a
`branches` on any other channel's table is refused. `patterns` is
written always and read with `#[serde(default)]`.

`'<prefix>/**'` in `push` and `startsWith(github.event.ref,
'<prefix>/')` in the job's `if` name the same branches: every branch
under the prefix, at any depth, as the accepted example's `'bolt/**'`
does.

- Not taken: write `main` alone until pattern channels are built, the
  seam answering patterns that the file never declares. The command
  would have a path that no policy reaches.
- Not taken: read `branches` and leave the table among the channels in
  force. main's follow would move a channel named `alpha/*`.
- Not taken: take the bolt branches from sluice's `[branches."bolt/*"]`.
  The decision names the channel pattern, and timber reads sluice's
  landings, never its policy (`timber-reads-sluice-and-moon-and-neither-knows-timber`).

### 4. The dispatch, the runner and the installation's secrets

The inputs are the cloud's dispatch's, `drive`, `component`, the
installation's name, `channel`, `after` and `machine`, and no other,
since GitHub refuses a dispatch that sends an input the workflow does
not declare. `runs-on` takes `machine`, else `ubuntu-latest`
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`,
point 3); the accepted decision's example names `ubuntu-latest` alone,
and `machine` is the later claim's input.

The job names the GitHub environment of the dispatch's installation by <!-- boom: allow environment -->
its name, with `deployment: false`
(`every-merge-and-each-deploy-runs-one-timber-workflow`, point 6;
`timbers-action-records-each-deploy-on-github`). The job then reads
that installation's secrets and variables alone, and a push's or a
deletion's, which names no installation, reads none. GitHub records no
deployment of the job's: timber's action records each apply by the
version's tag, for which the job holds `deployments: write`.

### 5. Concurrency

The group is that of
`every-merge-and-each-deploy-runs-one-timber-workflow@928206ae2eb5`, a
proposed version, in which a deletion runs in its own branch's group: a
push and a deletion of one branch share `timber-refs/heads/<branch>-`; an
apply is `timber-<installation>-<channel>`; a follow of an `after`
channel is `timber-<after>-<channel>`. The group names no component: the
command refuses two installations applied in CI of one name (decision
6), so each installation's apply has a group of its own. Where an
installation and an `after` channel, or two components' `after`
channels, share a name and a channel, their runs share a group.

What holds on GitHub is that version's point 5. `cancel-in-progress:
false` cancels no running publish, and a deleted branch's close runs in
its branch's group, after the branch's last publish. GitHub keeps one
waiting run for each group, and no setting queues more: a newer push of
a branch takes the place of its waiting publish, and its publish covers
the replaced one's commits, since a publish derives its version from the
branch's history; a newer deploy of an installation takes the place of
its waiting apply, and the replaced run ends cancelled.

The written group departs from the accepted `@cd1675e7209f`, whose point
5 says that none is cancelled, until the person accepts `@928206ae2eb5`.
Under the accepted version's group a deletion, which GitHub runs from
the default branch, shared main's group, and GitHub replaces a waiting
run in any group, so that none is cancelled cannot hold. Design brings
the accept to the person after the first cycle.

### 6. Credentials: one secret, named by the command

The step passes `credentials: ${{ secrets.TIMBER_CREDENTIALS }}` on every
run (`every-merge-and-each-deploy-runs-one-timber-workflow`, point 6).
On a dispatch it is the secret of the installation the dispatch names,
a line `<name>=<value>` for each credential that installation names; on
a push or a deletion no installation's secrets are read, the input is
blank, and the action skips it. The file names no credential, no
installation and no value, so the same patterns write the same bytes
whatever the installations name.

The command names what each secret holds. The installations are those
whose `runs` names `ci = "github-actions"`: the cloud starts this job
for those alone, and a host's apply reads its own `[credentials]`. Each
one's credentials come from the target's `credentials(installation)` on
the `Target` trait (seam-contracts' "A target answers the credentials
its installation names"): the GitHub release, Dash0 and Nix cache
targets answer their table's `credential` where it names one, read as
their other operations read the table; an adapter answers the values of
its installation's `credentials` map, read by the definition's reader;
the clan push answers none; the fake answers what a test sets. The
answer is `WorkflowInstallation { component, name, credentials }`, by
component and then name, each credential once in order by name, none
where the installation names no target:

```console
$ timber init actions
wrote .github/workflows/timber.yml: from the policy at main's landed head, 3f2a9c1…
  cache-darwin: its TIMBER_CREDENTIALS holds a line for cachix-boomdrive
```

The job names its set of secrets by the installation's name alone, and
GitHub keeps one of a name in a repository. Two installations applied in
CI of one name, of two components, would read one secret, so the core
refuses them, naming each and the name, before the file is made.

- Not taken: a line in the file for each credential, given on the
  dispatch of each installation that names it and read from
  `env.TIMBER_<NAME> || secrets.TIMBER_<NAME>`. It departs from the
  accepted decision's one secret, its file changes with each credential
  an installation names, and it gives a step before timber's a way to
  pass a value.
- Not taken: a workflow that names nothing of the credentials, and a
  command that names none. The operator would learn each credential an
  installation lacks only from its first apply's refusal.
- Not taken: every installation's credentials. A host's apply never
  runs here, and its credential would be a secret no job reads.
- Not taken: the command writes a 1Password step for an installation
  that names a 1Password credential. It needs a policy form for a
  vault's reference and a pinned vault action in timber's file, and the
  one secret takes its place.

### 7. A step of the repository's own: the person's open choice

Whether the job keeps a room for one step of the repository's own is
the person's to choose, and waits on their answer: they asked how
credentials reach the job before choosing. Decision 6 is how they reach
it, and it stands either way: the step reads every credential from one
input, the secret `TIMBER_CREDENTIALS` of the dispatch's installation,
and the file names no credential.

- **No room.** The job's steps are timber's action alone, as the
  accepted decision writes them ("Its one job runs one step"), and as
  `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action` and
  point 8 of `timber-runs-in-a-ci-job-by-its-own-action` ("it runs no
  step but the action's") say. A step of the repository's own makes the
  file differ at that step's first line (decision 8). A step before
  timber's action can hand it no credential, since the action reads no
  job variable, and the job's `id-token: write` and
  `deployments: write` would be that step's too. boomdrive's cache token
  moves into `cache-darwin`'s `TIMBER_CREDENTIALS` as
  `cachix-boomdrive=<token>`.
- **The room.** Between two `# timber:` lines before timber's action,
  one step of the repository's own, which timber never writes, its
  action named at a full commit, read against timber's file by text and
  by parse as YAML and carried over by `--force`, as sluice's room is
  (sluice's spec `repository-steps`). The person allowed it on
  2026-12-16, such as boomdrive's 1Password step that loads its cache's
  token, until an elaboration on credentials in CI. boomdrive's step
  stays as it is. It departs from the three claims above, each of which
  a new version would amend.

sluice's run job keeps its room because it runs the repository's own
tasks, a checkout and the tree's toolchain among them; timber's job runs
the action alone, which installs timber and each setup the policy names
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`). With
the room, the two tools' writers share its form; with none, they share
the form of a header and of a file left naming its line.

Until the person answers, the branch builds no room: the file timber
writes holds none, a file is read by its bytes (decision 8), and the
specs' scenarios "No step but timber's action" and "A file with a step
of its own" hold it. Nothing more is built on either option. The room,
if chosen, needs its two lines in the core's text, a reading by text and
by parse in the command, and those two scenarios changed.

### 8. Reading a file against what timber writes

`crates/timber/src/commands/init/reading.rs` reads a file against
`text` by its bytes: equal, it is as timber writes it; else it differs
at its first line that differs, numbered from 1, naming what the file
holds there and what timber writes there, nothing past either's end.
`--force` writes `text` in its place. A file that differs only by a step
of the repository's own differs at that step's first line. This is the
reading with no room (decision 7); with the room, a file is read as
sluice reads its own, by text with the room's lines taken out and by
parse as YAML.

- Not taken, with no room: sluice's reading by text and by parse as
  YAML. It exists to take a room's lines out before comparing; with no
  room the bytes decide, with no YAML reader.

### 9. Boom

The change proposes no claim to Boom. Each choice above is timber's
alone, made for this command, and lives in this design; Boom holds an
invariant, or a decision for the whole system or a context
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
The OpenSpec configuration's rule that a change proposes each of its
decisions to Boom gives way to that claim, which the person accepted
after it.

## Risks / Trade-offs

- [GitHub keeps one waiting run in a group, and a newer one takes its
  place] → named in decision 5: a newer publish covers the replaced
  one's commits, and a replaced apply ends cancelled, the newer deploy
  applying the installation.
- [The group names no component, so two components' follows of one
  `after` channel and channel share a group] → the two wait on each
  other, and a newer one takes the place of a waiting one, as
  `@928206ae2eb5` writes the group.
- [A repository that declares a channel pattern runs the workflow on its
  bolts' pushes, which timber-action refuses] → the pattern is the
  repository's opt-in; the runs pass once timber-action publishes a
  bolt's push (proposal.md, Out of scope).
- [A dispatch's job holds `contents: write`, which only a publish
  needs] → the accepted decision's own Bad; unchanged.
- [A push's job reads a repository's or an organization's secret named
  `TIMBER_CREDENTIALS`, since it names no installation] → the site says
  to keep the secret in each installation's set alone.
- [An installation's set of secrets with a custom deployment protection
  rule fails a job with `deployment: false`] → the accepted decision's
  own Bad, said on the site.
- [An installation's secret not set, or lacking a credential] → the
  command names each credential the secret holds, and the site says how
  to set it.
- [A repository that keeps a step of its own in `timber.yml`, as
  boomdrive's 1Password step] → with no room (decision 7), the command
  leaves the file naming the step's line, and `--force` writes timber's
  file once the step's credential is in the installation's secret; with
  the room, the step stays between its lines.

## Migration Plan

Nothing moves on its own. A repository lands its policy, runs
`timber init actions`, sets the variable `TIMBER_DRIVE`, makes a GitHub <!-- boom: allow environment -->
environment named for each installation that the command names and sets <!-- boom: allow environment -->
in it the secret `TIMBER_CREDENTIALS`, a line `<name>=<value>` for each
credential the command names for it, and removes any `release.yml` or
publish job of its own by hand. With no room (decision 7), boomdrive
moves its cache's token from its 1Password step into `cache-darwin`'s
secret before it runs `timber init actions --force`; with the room, its
step moves between the room's lines. A rollback is the file removed.
