# Proposal

## Why

The job's concurrency group that `timber init actions` writes names no
component. A follow of an `after` channel runs in the group
`timber-<after>-<channel>`, so two components' follows of one channel
share a group. GitHub keeps one waiting run for each group, and a newer
run takes its place, so one component's follow can take the place of
another component's waiting follow, and that component's follow is not
run.

Design's ruling on batch 276 ends the group with the component, as
`every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a`,
proposed, writes it. That version replaces `@928206ae2eb5`. The written
group departs from the accepted `@cd1675e7209f` until the person accepts
`@7f26827cd36a`.

No run of the written workflow on GitHub has shown that GitHub takes the
job's blank `environment` name on a push. A proof by hand runs it. <!-- boom: allow environment -->

Sources: `every-merge-and-each-deploy-runs-one-timber-workflow@7f26827cd36a`,
proposed; `only-sluices-identity-moves-a-branch-on-its-remote@b3b0236e2e4e`;
`no-gate-check-needs-a-persons-sign-in@cc29446f3bf2`.

## What Changes

- **The group ends with the component.** The job's group is
  `timber-${{ inputs.environment || inputs.after || (github.event_name == 'delete' && format('refs/heads/{0}', github.event.ref)) || github.ref }}-${{ inputs.channel }}-${{ inputs.component }}`. <!-- boom: allow environment -->
  Each component's follow of a channel runs one at a time, and a follow
  of one component never takes the place of another's.
- **A proof by hand runs the written workflow on GitHub.** The test
  tagged `check-actions-workflow` writes the workflow with
  `timber init actions` in a repository of boomdrivedev that the
  operator names and that no channel depends on. It pushes the
  workflow, dispatches it, and says what GitHub did with each run, and
  whether GitHub took the blank name on the push.
- **The core's comment, the core's snapshots and the site** cite
  `@7f26827cd36a`, proposed, for the group.

## Capabilities

### Modified Capabilities

- `actions-workflow`: the job's concurrency group names the component,
  and a proof by hand runs the written workflow on GitHub.

## Out of scope

- Whether GitHub takes the blank name. The proof says it when a person
  runs it. That proof gates any repository that takes `timber.yml`, not
  this change.
- The person's accept of `@7f26827cd36a`. Design brings it to the
  person.
