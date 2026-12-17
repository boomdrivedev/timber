# Design

## Context

See proposal.md, Why. The workflow's shape is the accepted decision's
(`every-merge-and-each-deploy-runs-one-timber-workflow`, its narrative
`how-every-merge-runs-one-timber-workflow`): one file, one job, one step,
`boomdrivedev/timber-action@v1`. This change writes it. Today:

- timber has no `init` command. `sluice init actions` writes sluice's
  workflows (`sluice-runs-in-a-workflow-by-its-own-action`), and its
  run job leaves a room between two `# sluice:` lines for the
  repository's own steps, read against what sluice writes by its text
  and by its parse as YAML, and carried over by `--force` (sluice's spec
  `repository-steps`, its code `crates/sluice/src/own_steps.rs`).
- timber-action takes `credentials` as lines `<name>=<value>`, each
  becoming a file that timber's `[credentials]` names for the one run.
  It skips a blank line, and refuses a line with no value, naming its
  credential. GitHub gives a secret the job cannot read as an empty
  string, so a line for every credential on every run would be refused
  on each run that is not that credential's installation's.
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
  file written, the dispatch's input name among them. A line that holds
  it passes when the same line holds `boom: allow` and the word.

## Goals / Non-Goals

**Goals:**

- One command writes the workflow from the policy at a landed head, the
  same bytes for the same policy, and reads a file already there against
  them without losing the repository's one own step.
- Every credential an installation applied in CI names reaches timber's
  action on that installation's dispatch alone, and no workflow holds a
  credential.
- A channel pattern can be declared, so the workflow's triggers come
  from the policy.

**Non-Goals:**

- No channel is made from a pattern, moved, closed or shown; no
  publish, follow or apply reads a pattern (proposal.md, Out of scope).
- The action's handling of a bolt's push, a deletion, `channel` and
  `machine` is timber-action's.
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
branches, credentials, text }`, `text` the file's bytes. A refused,
unreadable or absent answer of any of these is the answer, and nothing
after it is asked.

`timber init actions` (`crates/timber/src/commands/init.rs`, a
subcommand `Init` holding `Actions`) renders that answer: it reads the
file at `.github/workflows/timber.yml`, reads it against `text`
(decision 8), and writes or leaves it. The binding is a new `For::Init`:
the landing and the policy as `For::Policy` binds them, every target
profile as `For::Apply` builds them, and the adapters' maker, with the
store `Unopened` and no signer bound to sign. Building a target opens no
credential (host-bindings' "The file names the credentials a target's
tool reads"), so the command reads none.

timber reads the policy at a landed revision, never from a checkout
(`the-policy-is-read-from-a-landed-revision`). `sluice init actions`
reads sluice's policy file in the working copy; that is sluice's own
reading of its own file, and this change keeps timber's invariant. A
repository lands its policy before it writes its workflow.

- Not taken: the command reads the checkout's policy file, as sluice's
  does. It breaks timber's invariant, and the workflow would name
  installations the governed branch does not hold.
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
# (every-merge-and-each-deploy-runs-one-timber-workflow). Between its two
# `# timber:` lines the job keeps one step of your own, such as one that
# sets the job's variable TIMBER_<NAME> for a credential; name an action
# there at its full commit. `timber init actions --force` writes this
# file again and keeps that step.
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
    environment: ${{ inputs.environment }} # boom: allow environment
    concurrency:
      group: timber-${{ inputs.component }}-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }} # boom: allow environment
      cancel-in-progress: false
    permissions:
      contents: write
      id-token: write
      packages: write
    steps:
      # timber: your own step, before timber's action
      # timber: end of your own step
      - uses: boomdrivedev/timber-action@v1
        with:
          drive: ${{ vars.TIMBER_DRIVE }}
          credentials: |
            ${{ (inputs.environment == 'cache-darwin') && format('cachix-boomdrive={0}', env.TIMBER_CACHIX_BOOMDRIVE || secrets.TIMBER_CACHIX_BOOMDRIVE) || '' }} # boom: allow environment
```

The `# boom: allow environment` comments above are this document's, for
Boom's hook; the file timber writes holds none. The header names the
governed branch in place of `main` where `--branch` names another, and
`main` is that branch in `push`. With no pattern, `push` names the
branch alone, `on` names no `delete`, and the job no `if`. With no
credential, the step names no `credentials`. The text is built in Rust,
line by line, in a fixed order, never from a template file: a line that
holds the dispatch's input name carries `// boom: allow environment` in
the source, so the hook passes it and the file written holds no marker.

The step names no `registry`, and reads no `TIMBER_REGISTRY` variable:
a job learns its registry when it signs in
(`timber-binds-the-registry-of-the-checkouts-drive`,
`every-merge-and-each-deploy-runs-one-timber-workflow@cd1675e7209f`).
`drive` comes from the repository's variable `TIMBER_DRIVE`, so the file
names no host's registry or drive (actions-workflow, "The same policy
writes the same file"). The dispatch names its drive too, and the action
takes the two only where they name the same. The workflows that
repositories already pin keep what they pass.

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

### 4. The dispatch, the runner and the GitHub environment <!-- boom: allow environment -->

The inputs are the cloud's dispatch's, `drive`, `component`, the
installation's name, `channel`, `after` and `machine`, and no other,
since GitHub refuses a dispatch that sends an input the workflow does
not declare. `runs-on` takes `machine`, else `ubuntu-latest`
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`,
point 3). The job's GitHub environment is the installation's name, so a <!-- boom: allow environment -->
dispatch's job reads that installation's secrets alone, and a push's
names none (`timber-runs-in-a-ci-job-by-its-own-action`, point 4).

### 5. Concurrency

The group is the accepted example's, with the component and a deletion
added: a push and a deletion of one branch share
`timber--refs/heads/<branch>-`; an apply is
`timber-<component>-<installation>-<channel>`; an `after`'s follow is
`timber-<component>-<after>-`. A name shared by an installation and an
`after` channel of one component only makes the two wait on each other.
`cancel-in-progress: false` cancels no run in progress. GitHub keeps one
run waiting in a group, and a newer one replaces it: the replaced
publish's merge is published with the next head's, as timber's own
`ci.yml` says of its publish job. No GitHub setting queues more than one.

### 6. Credentials

The credentials are those of each installation whose `runs` names
`ci = "github-actions"`: the cloud starts this job for those alone, and
a host's apply reads its own `[credentials]`. Each comes from the
target's new `credentials(installation)` on the `Target` trait
(seam-contracts' "A target answers the credentials its installation
names"): the GitHub release, Dash0 and Nix cache targets answer their
table's `credential` where it names one, read as their other operations
read the table; an adapter answers the values of its installation's
`credentials` map, read by the definition's reader; the clan push
answers none; the fake answers what a test sets.

Each credential is one line, in order by name:

```text
${{ (<condition>) && format('<name>={0}', env.TIMBER_<NAME> || secrets.TIMBER_<NAME>) || '' }}
```

`<condition>` names each installation that names the credential,
joined by `||`: its name compared with the dispatch's installation
input, and, where the policy declares two or more components, its
component compared with `inputs.component` too. Each name is written as
an expression string, a `'` doubled; a component or installation name
holding a control character is refused. On any other run the line is
blank, and the action skips it. `<NAME>` is the name in capitals with
each `-` as `_`. The `TIMBER_` before it keeps every secret's name from
starting with a digit or `GITHUB_`, which GitHub refuses. The job's
variable comes first, so a step of the repository's own before timber's
can give the value (decision 7); else the secret. A secret that is not
set gives `<name>=` on that installation's dispatch, and the action
refuses it naming the credential.

- Not taken: a line for every credential on every run. The action
  refuses each empty value, so every push and every other
  installation's dispatch would fail.
- Not taken: every installation's credentials. A host's apply never
  runs here, and its credential would be a secret no job reads.
- Not taken: the job's `env:` mapping each secret. Every step of the
  job, the repository's own among them, would hold every secret.
- Not taken: the init command reading `credential` and `credentials`
  from the target tables itself. A target's settings are its own to
  read, and a profile that names its credential another way would be
  missed.

### 7. The repository's one own step: a room, not a step timber writes

The brief gave the builder the choice: the command writes a 1Password
step for an installation that names a 1Password credential, or keeps a
hand-kept step. This change keeps it: two lines open and close a room
before timber's action, as sluice's run job does, and the repository
writes at most one step there. boomdrive's step, for its cache's token:

```yaml
      # timber: your own step, before timber's action
      - uses: 1password/load-secrets-action@<40-hex commit> # v2
        with:
          export-env: true
        env:
          OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}
          TIMBER_CACHIX_BOOMDRIVE: op://<vault>/<item>/<field>
      # timber: end of your own step
```

`export-env` sets the job's variable `TIMBER_CACHIX_BOOMDRIVE`, which
the credential's line takes before the secret.

timber names no vault: a policy form for a vault's reference, and a
pinned vault action in timber's file, are the elaboration on
credentials in CI that the person named. The room holds one step, the
one the person allowed, and its action is named at a full commit, since
the step runs in a job that may ask the forge's identity token.

This departs, for that one step, from
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action` and from
`every-merge-and-each-deploy-runs-one-timber-workflow` ("whose one job
runs one step"), which the person allowed on 2026-12-16 until an
elaboration on credentials in CI. The same step departs from
`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`
(every job runs family tools' actions alone) and from point 8 of
`timber-runs-in-a-ci-job-by-its-own-action` ("it runs no step but the
action's"); the departure is one, and the person's allowance is for that
step. A workflow whose room is empty departs from none.

- Not taken: the command writes the 1Password step. It needs a policy
  form naming a vault's item and a pinned vault action in timber, which
  the elaboration on credentials in CI decides.
- Not taken: any number of steps, as sluice's room takes. The person
  allowed one step.

### 8. Reading a file against what timber writes

`crates/timber/src/commands/init/own_step.rs` reads a file against
`text` in sluice's two ways (`repository-steps`): by its text, the
room's lines taken out and the rest compared line for line, naming the
first line that differs, what it holds and what timber writes there;
and by its parse with `yaml-rust2`, the room's entries taken out of
`jobs.timber.steps`, the two parses equal, so nothing in the room
reaches beyond the steps. Then the room holds one entry at most, and a
`uses` in it is `./…` or ends `@` and 40 hexadecimal digits. Its answer
is: as timber writes it, with or without the own step; differs, at a
line; or left for a line of the room, naming it. `--force` writes `text`
with the room's lines carried between its two lines, unless the room is
left for a line.

The form is sluice's; the code is timber's own. sluice's
`own_steps` lives in sluice's binary crate, which timber cannot take
without taking all of sluice, and sluice knows nothing of timber
(`timber-reads-sluice-and-moon-and-neither-knows-timber`). A crate of
sluice's that holds the reading would let timber take it at a named
revision, as timber takes sluice's setup list. That is sluice's change
to make; until then timber's reading keeps sluice's lines' form and its
two readings.

`yaml-rust2` 0.11.1 is in `Cargo.lock` through `config`; the `timber`
crate takes it as a workspace dependency of its own, at that version,
dual-licensed MIT or Apache-2.0, which `deny.toml` allows.

### 9. Boom

A decision is proposed to Boom for decisions 1 to 8:
`timber-init-actions-writes-timber-yml-from-the-landed-policy`, citing
the four sources and the claims it departs from, with this change's
design as its provenance and the person's allowance of 2026-12-16 as
the brief gives it.

## Risks / Trade-offs

- [The room's step runs in a job granted `id-token: write`, so it can
  ask the forge's identity token and sign as timber's workflow] → the
  room takes one step, its action named at a full commit; the job's
  token signs only what timber's checks count for the run's branch; the
  elaboration on credentials in CI replaces the step.
- [GitHub replaces a run waiting in a group with a newer one] → named in
  decision 5; the next head's publish publishes the replaced merge with
  its own, as timber's own publish job does today.
- [A repository that declares a channel pattern runs the workflow on its
  bolts' pushes, which timber-action refuses] → the pattern is the
  repository's opt-in; the runs pass once timber-action publishes a
  bolt's push (proposal.md, Out of scope).
- [A dispatch's job holds `contents: write`, which only a publish
  needs] → the accepted decision's own Bad; unchanged.
- [A secret not set fails that installation's apply] → the action's
  refusal names the credential, and the site names each secret the
  workflow reads.

## Migration Plan

Nothing moves on its own. A repository lands its policy, runs
`timber init actions`, sets the variable `TIMBER_DRIVE` and a secret `TIMBER_<NAME>` for each credential, in the
GitHub environment of the installation that names it, and removes any <!-- boom: allow environment -->
`release.yml` or publish job of its own by hand. A rollback is the file
removed.
