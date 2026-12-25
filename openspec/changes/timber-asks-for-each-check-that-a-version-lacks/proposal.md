# Proposal

## Why

A channel's policy can require checks that no merge ran. A move that lacks
one is refused with a command that does not exist, `timber test`, so a
person has to work out which checks are missing and ask the merge tool for
each by hand. The policy has no place for the times that the checks are
asked for. timber holds the policy, the versions and the channels, so
timber asks
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version@a7466648ff91`).

## What Changes

- `timber qualify <version> --for <channel>` compares the version with the
  checks that the channel requires. It shows each one as passed, failed or
  missing, and asks the project's merge tool to run the missing ones.
  `--component <name>` names the component where the repository has more
  than one.
- `timber qualify --due --for <channel>` does so for the newest version of
  the channel that this one promotes from. It asks for nothing where that
  version has every check or failed one. An operator can run it on a
  schedule of their own, since timber holds no clock.
- A channel's table takes two new keys beside `require`: `check_schedule`,
  the times that its checks are asked for, in five-field cron, and
  `timezone`, UTC where none is named. timber refuses the file, and says
  why, where the times are no five-field cron, where the zone has no such
  name, and where the channel promotes from no other. The keys start
  nothing by themselves.
- In a CI job, and with a merge tool that cannot run a check when asked,
  `timber qualify` refuses and names the checks.
- `timber promote`, where it refuses a version that lacks a check, gives
  `timber qualify` in place of `timber test`. `timber status` gives the
  same command beside each missing check.
- `timber status` counts the results that a channel's newest move names
  only where that move itself counts. Today a forged move can make it show
  a check as passed where an apply refuses it.
- The messages, the help and the docs speak of a project's checks and
  channels. They assume neither that a check is slow nor what a channel is
  called.

Parts of the accepted designs that this change leaves out:

- Carrying each ended result into timber's store, which `--due` does first
  under the rule: the change
  `timber-keeps-in-its-store-each-signed-run-that-it-counts`.
- Showing in `timber status` that a check runs or waits: a piece of its
  own, once sluice can say it without starting anything.
- Acting on `check_schedule`, and the record of the policy in timber's
  store that carries it and `timezone`
  (`the-cloud-starts-the-timber-job-when-a-channels-soak-is-due@1ec3e1ee5de9`).
  That record's format takes its next number, and this change alters none.
- The key `promotes_from` in place of `bound_to`
  (`every-tools-policy-spells-a-gate-with-require-policy-and-approvers@e471d67704b1`).
  The file reads `bound_to` today, and so do this change's examples.

## Capabilities

### New Capabilities

- `version-qualification`: `timber qualify`: which checks it asks for, of
  which version, what it answers and when it refuses.

### Modified Capabilities

- `policy-file`: the keys `check_schedule` and `timezone`, and the three
  forms that are refused.
- `seam-contracts`: the landing's act that asks for checks, and its
  refusal.
- `sluice-landing`: the ask made by `sluice check`, and its answer read.
- `branch-landing`: a plain branch refuses the ask.
- `seam-fakes`: the fake landing's scripted answer to an ask.
- `conformance-suite`: the landing's group holds the ask.
- `host-bindings`: what `timber qualify` binds, on a host and in a CI job.
- `version-checks`: a refused promote gives `timber qualify`, and asks for
  no check.
- `channel-status`: the command beside a missing check, and a move's
  results counted only where the move counts.

## Impact

- `crates/timber-verify`: the policy file's keys and their reading, the
  check of a move split so that status can call its part, and one
  dependency, `weir-cadence`, at the revision that the lock holds already.
- `crates/timber-seams`: the landing trait, the ask's answer, one refusal,
  and the command that a refusal gives.
- `crates/timber-core`: a new module, `qualify`, and the parts of status
  that both use.
- `crates/timber-fakes`, `crates/timber-conformance`: the new operation.
- `crates/timber-command`: the command, its binding, both landings, and
  the text of status.
- `site/` and `plugins/claude-code`: the guides and the setup skill.
- A host needs a sluice that has `sluice check`. With an older one
  `timber qualify` is unreadable, with sluice's words.
- No event, table or pinned schema of timber's store changes.
- A timber older than this one refuses a policy file that names either new
  key, as it refuses any key that it does not know.
