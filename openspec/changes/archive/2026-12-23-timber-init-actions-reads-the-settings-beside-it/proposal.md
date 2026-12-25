# Proposal

## Why

`timber init actions` makes a repository's workflow from the policy at
the branch's landed head. So a new repository lands its policy in one
merge, and only then can write and land its workflow in a second. The
command reads the policy in its own checkout instead, and both land in
one merge (`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

## What Changes

- `timber init actions` makes `.github/workflows/timber.yml` from the
  `.config/timber.toml` in the checkout it runs in, committed or not. It
  runs in a repository with no commit, and asks the landing nothing.
- `--branch` names the branch whose pushes the workflow runs on, by
  default `main`. It no longer says where the policy is read.
- **BREAKING** The answer says that the workflow is made from the policy
  in the checkout, and names no revision, in words or with `--json`.
- **BREAKING** The workflow's first line says that it is written from the
  policy beside it. A workflow written before differs at that line, and
  `--force` writes it again.
- The site's guide tells a new repository to write its policy, run the
  command and land both files together.

Every other command reads the policy at a landed revision, as it does
today.

Out of scope:

- `timber check`, the other command that the claim lets read a tree's
  policy. It waits on the change that builds the command.
- The policy at the judging revision, and the settings that an apply
  reads there. They wait on changes of their own.
- `timber init actions --drive <id>`, which
  `every-merge-and-each-deploy-runs-one-timber-workflow@95969dc919b8`
  names. It waits on a change of its own.
- timber's own `.github/workflows/timber.yml`, which holds lines written
  by hand. It is written again once its action reads each installation's
  store, as its header says.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: `timber init actions` reads the checkout's policy.
- `actions-workflow`: the workflow is made from the policy beside it, and
  its header says so.
- `policy-file`: the profile reads the working tree's file for timber's
  workflow alone.
- `landed-policy`: the one answer that is not read at a landed revision.
- `seam-contracts`: the policy answers what it declares for timber's
  workflow, in one answer that takes no revision.
- `seam-fakes`: the fake policy answers what a test sets for the workflow.
- `conformance-suite`: the policy's group holds that answer.

## Impact

- `timber-seams`: the policy seam's operation for the workflow.
- `timber-fakes` and `timber-conformance`: the fake and the policy's group.
- `timber-core`: `actions`, which takes no history and answers no revision.
- `timber`: the policy file profile, `init actions` and its help.
- `site`: the guide to self-hosting.
- No dependency, bindings file, stored event or other command changes.
