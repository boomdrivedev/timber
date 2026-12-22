# Design

## Context

See proposal.md, Why. `timber init actions` writes the job's group as
`every-merge-and-each-deploy-runs-one-timber-workflow@928206ae2eb5`
wrote it, with no component. Design's ruling on batch 276 takes
`@7f26827cd36a`, proposed, which replaces `@928206ae2eb5`.

## Decisions

### 1. The group ends with the component

The group is
`timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}`: <!-- boom: allow environment -->

| run | group |
|---|---|
| a push of a branch | `timber-refs/heads/<branch>--` |
| the deletion of a branch | `timber-refs/heads/<branch>--` |
| an apply | `timber-<installation>-<channel>-<component>` |
| a follow | `timber-<after>-<channel>-<component>` |

A push and a dispatch name no component, so a push and a deletion of
one branch still share a group. Each component's follow of a channel
runs one at a time, and a follow of one component never takes the place
of another's. Two installations applied in CI of one name are still
refused, so the component adds nothing to an apply's group but its name.

What holds on GitHub is point 5 of `@7f26827cd36a`: no running publish
is cancelled; a deleted branch's close runs in its branch's group, after
the branch's last publish; GitHub keeps one waiting run for each group,
so a newer push of a branch takes the place of its waiting publish and
covers its commits, and a newer deploy of an installation takes the
place of its waiting apply, which ends cancelled.

Point 5 also says that a bolt's push holds the rights of a push of main.
That rests on `only-sluices-identity-moves-a-branch-on-its-remote@b3b0236e2e4e`,
which this design cites for those rights. The design writes no rule of
its own about them, and the workflow grants a bolt's push the same four
permissions as main's.

The written group departs from the accepted `@cd1675e7209f` until the
person accepts `@7f26827cd36a`. The core's comment, the core's
snapshots, the spec and the site's source say so.

### 2. A proof by hand runs the written workflow on GitHub

`crates/timber/tests/end_to_end/live/actions_workflow.rs` runs under the
task `cli:actions-workflow`, tagged `check-actions-workflow`, beside the
other proofs by hand. It needs a token that a person makes, so no gate
task runs it (`no-gate-check-needs-a-persons-sign-in`).

- **The setting.** `TIMBER_TOOLS_ACTIONS_WORKFLOW` in the host's
  `devenv.local.nix`, as `boomdrivedev/<name>#<token file>`: a
  repository of boomdrivedev that no channel depends on, and a file
  holding only a token that may write its contents and its workflows
  and run its actions. The test refuses to run, naming the setting, on
  a host that names none, and refuses a repository of another owner.
- **The push.** The test clones the repository with the token, and
  refuses a repository whose default branch already holds
  `.config/timber.toml` or `.github/workflows/timber.yml`. It commits an
  empty policy file on the default branch, runs the built binary's
  `timber init actions --branch <default branch>` there under a sealed
  home, commits the workflow, and pushes both commits to the default
  branch, which the workflow's `push` names.
- **The dispatch.** It dispatches `timber.yml` on the default branch
  with `drive`, `component` and the installation's name each
  `timber-proof`, and `channel` `stable`.
- **What it says.** For each run it prints the run's address, status and
  conclusion, each job with its runner and its steps, and what GitHub
  wrote of it: each check run's title, summary and annotations. For the
  push it says that GitHub took the blank name where the job reached a
  runner, since GitHub resolves a job's `environment` before a runner <!-- boom: allow environment -->
  takes the job, and that GitHub did not take it where the job reached
  no runner and GitHub's words name the key, printing those words. It
  passes with either answer. It fails where it has neither: a run that
  GitHub does not start or complete within its waits, or a job that
  reached no runner while GitHub's words name no such key. After the
  dispatch it says whether its job reached a runner, and whether the
  repository held the set of secrets `timber-proof` before the push and
  holds it after. Nothing in the tree says which answer GitHub gives.
- **What it leaves.** It pushes a commit that removes the two files.
  It removes the set of secrets `timber-proof` where the dispatch made
  it, and says so where the token may not.

The repository sets no `TIMBER_DRIVE` and no `TIMBER_CREDENTIALS`, so
the action's step has no drive on the push and no credential on either
run. Its outcome is not what the proof reads.

## Risks / Trade-offs

- [The proof pushes to the repository's default branch] → the setting
  names a repository that no channel depends on, and the test refuses
  one whose default branch holds timber's policy or workflow.
- [GitHub gives no answer within the waits] → the test fails naming the
  run it waited on, and a person runs it again.
