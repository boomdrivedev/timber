# Proposal

## Why

A channel's policy can require checks that no merge ran, and a move that
lacks one is refused with the command that asks for it, `timber test`.
That command does not exist, so a person has to work out which checks are
missing and ask sluice for each by hand, and nothing asks for them on a
schedule. timber holds the policy, the versions and the channels, so
timber asks
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version@5ad909e50477`).

## What Changes

- `timber test <component>@<version> --for <channel>` reads the checks
  that the channel requires of the version, leaves out each one that has
  passed, and asks the landing for the rest. It prints how each stands,
  and what the landing answered for each it was asked for.
- `timber test --due --for <channel>` does so for the newest version of
  the channel that `<channel>` follows. It asks for nothing where that
  version has every check or failed one. An operator's own clock runs it,
  once a night say, and timber holds none
  (`an-apply-runs-wherever-the-operator-binds-it@e3342ec21808`).
- The landing seam gains one act, asking for named checks at a landed
  revision. sluice's landing asks by `sluice check`. A plain branch has no
  such act and refuses.
- In a CI job, and with a landing that cannot run a check when asked,
  `timber test` refuses and names the checks.
- `timber status` shows, beside each missing check, the command that asks
  for it. It says passed, failed or missing, and nothing of a check that
  runs or waits.

Out of scope, each with what it waits on:

- Keeping each signed result in timber's store, which `--due` does first
  under the accepted rule: the change
  `timber-keeps-in-its-store-each-signed-run-that-it-counts`.
- Showing in `timber status` that a check runs or waits: a read of
  sluice's that asks for nothing.
- Naming a check in a repository's policy, timber's own included: each
  repository's own change, once timber's store can keep a required check.

## Capabilities

### New Capabilities

- `version-tests`: `timber test`: which checks it asks for, of which
  version, what it answers and when it refuses.

### Modified Capabilities

- `seam-contracts`: the landing's act that asks for checks, and its
  refusal.
- `sluice-landing`: the ask made by `sluice check`, and its answer read.
- `branch-landing`: a plain branch refuses the ask.
- `seam-fakes`: the fake landing's scripted answer to an ask.
- `conformance-suite`: the landing's group holds the ask.
- `host-bindings`: what `timber test` binds, on a host and in a CI job.
- `version-checks`: a refused promote asks for no check.
- `channel-status`: the command beside a missing check.

## Impact

- `crates/timber-seams`: the landing trait, the ask's answer and one
  refusal.
- `crates/timber-core`: a new module that asks, and the part of status
  that picks the newest version, which both use.
- `crates/timber-fakes`, `crates/timber-conformance`: the new operation.
- `crates/timber`: the command `test`, its binding, both landings, and
  the text of status.
- `site/`: the guides on self-hosting and on landings.
- A host needs a sluice that has `sluice check`. With an older one
  `timber test` is unreadable, with sluice's words.
- No event, table or pinned schema of the drive store changes, and no
  dependency is added.
