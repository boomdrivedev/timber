# Proposal

## Why

Every merge into main or into a bolt, each deploy that the cloud asks
for, and the deletion of a bolt's branch run one workflow, `timber.yml`,
whose one job runs one step, timber's action, and timber writes that
file from the policy (`every-merge-and-each-deploy-runs-one-timber-workflow`).
timber has no command that writes it. Each repository keeps a workflow by
hand, so its triggers, its credentials and its runner drift from the
policy, and no two repositories run the same job.

Sources: `every-merge-and-each-deploy-runs-one-timber-workflow@cd1675e7209f`;
`timber-binds-the-registry-of-the-checkouts-drive@172500e05fa2`;
`timber-runs-in-a-ci-job-by-its-own-action@0c68e560ce61`;
`timber-signs-in-a-ci-job-by-its-workflow-identity@35cbbb36cbfa`;
`a-github-release-target-runs-gh-with-a-token-read-at-use@da70db01bf2f`.

## What Changes

- **`timber init actions` writes `.github/workflows/timber.yml`** from
  the policy at the governed branch's landed head: one job of one step,
  `boomdrivedev/timber-action@v1`.
- **The triggers come from the policy.** The workflow runs on a push of
  `main` and of each branch that a channel pattern names, on the deletion
  of such a branch, and on the cloud's dispatch, whose inputs are
  `drive`, `component`, the installation's name, `channel`, `after` and
  `machine`.
- **The job runs on the dispatch's machine**, and on `ubuntu-latest`
  where the dispatch names none, as on a push or a deletion.
- **One at a time, none cancelled.** Each branch publishes one merge at a
  time, each installation applies one at a time, and no run is
  cancelled.
- **The step passes each credential that the installations applied in
  CI name**, each line given only to the dispatch of an installation that
  names it, its value the repository's secret `TIMBER_<NAME>`, or the
  value that the repository's own step put in the job's variable of that
  name.
- **The same policy writes the same file.** Run again on the same policy,
  the command leaves the file as it is and says so.
- **One hand-kept step survives a rewrite.** The job leaves room, between
  two `# timber:` lines before timber's action, for one step of the
  repository's own, such as boomdrive's 1Password step that loads the
  cache's token for its apply. `--force` writes timber's file again and
  carries that step over. This departs from
  `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action` and
  `every-merge-and-each-deploy-runs-one-timber-workflow`, which the person
  allowed on 2026-12-16 until an elaboration on credentials in CI.
- **A channel pattern names its branches.** The policy file reads a
  channel table whose name ends in `/*`, such as `[channels."alpha/*"]`,
  as a channel pattern, with `branches = "bolt/*"`, the branches whose
  merges move it. The channels answer carries each pattern apart from the
  channels in force, and no command moves or lists a pattern as a
  channel.
- **A target answers the credentials its installation names**, read from
  its own settings alone.
- **The site** says how `timber init actions` writes the workflow, what
  each part does, and how a repository gives it its secrets and its own
  step.
- **Boom** takes a decision for how timber writes the workflow.

## Capabilities

### New Capabilities

- `actions-workflow`: the workflow `timber init actions` writes,
  `.github/workflows/timber.yml`: its triggers, its dispatch's inputs,
  its runner, its concurrency, its one step and the credentials it
  passes, the room for the repository's own step, and how a file already
  there is read against it.

### Modified Capabilities

- `command-line`: the command `timber init actions`, its arguments, its
  binding, what it writes and its exits.
- `policy-file`: a channel pattern and the branches it names, kept apart
  from the channels in force.
- `seam-contracts`: the channels answer carries the channel patterns
  apart, and a target answers the credentials its installation's settings
  name.

## Impact

- `crates/timber-seams/src/policy.rs` and `src/target.rs`: the channel
  pattern's type, the channels answer's `patterns`, and the target's
  `credentials`.
- `crates/timber/src/profiles/policy/file/`: a channel pattern read and
  refused outside its form, with cases in `wrong/` and their snapshots.
- Each target profile in `crates/timber/src/profiles/target/` and
  `timber-fakes`' target: their `credentials`.
- `crates/timber-core/src/actions.rs`: the workflow, made from the
  policy's answers and the targets' credentials.
- `crates/timber/src/commands/init.rs` and the command line in
  `crates/timber/src/lib.rs`; the bindings' `For::Init`.
- The `timber` crate takes `yaml-rust2`, already in `Cargo.lock`, as a
  dependency of its own.
- `site/src/content/docs/guides/self-hosting.mdx`.
- No schema, no event and no store changes.

## Out of scope

- **A bolt's run of the workflow.** The workflow runs on a push and on
  the deletion of each branch that a channel pattern names, but timber's
  action still refuses a push of any branch but main, timber publishes no
  bolt's version, and no channel is made from a pattern or closed at a
  deletion. Those wait on the change for
  `each-bolt-moves-an-alpha-channel-of-its-own` and timber-action's for
  the same decision. Until then a repository whose policy declares a
  channel pattern sees its bolts' runs refused.
- **`timber policy`, `timber status` and the page** show no channel
  pattern. The change that makes channels from a pattern shows them.
- **A stuck release's fix build.** The policy names no action's commit
  for a workflow yet
  (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build`), so
  the workflow names `boomdrivedev/timber-action@v1`. A later change reads
  that entry and writes the commit.
- **timber's own repository** keeps its `ci.yml` publish job. It moves to
  the written `timber.yml` once timber-action publishes on a push of a
  bolt and closes a bolt's channel at its deletion.
- **Credentials in CI beyond one step.** How a job reads a credential
  from a vault is the elaboration on credentials in CI that the person
  named on 2026-12-16; until it decides, the room holds one step.
