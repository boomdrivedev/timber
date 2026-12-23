# Proposal

## Why

A channel's policy can require claims of a version's artifacts, but not a
slow check that ran after the publish: an artifact's provenance carries
the verdicts of its landing alone, so a pass made later stands nowhere
that a move reads. `stable` can wait for heavy testing without any merge
waiting for it only once a move counts such a pass
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version@5ad909e50477`,
`stable-moves-once-every-requirement-of-its-policy-holds@a0f046358c24`,
`mains-ci-job-runs-timber-follow-after-its-publish@c23f6d08b408`).

## What Changes

- A channel's `require`, and that of an installation that makes a
  channel, takes an entry of the kind `check`: the task that the check is,
  such as `cli:test-tools`, and the signers that count for it. It is asked
  of the version once and of no file of it. An entry that names a tag is
  refused as the file is read.
- A version meets a required check once such a signer passed it at the
  version's own revision, before or after the publish, and none of them
  failed it there.
- The landing seam answers the signed results recorded at a revision.
  sluice's landing reads them on the refs where it reads a merge's
  results today.
- A person's move, the policy's move and each deploy judge the checks by
  one code. A move names the results that it counted, and a deploy keeps
  counting them whatever is recorded later.
- `timber promote` refuses a version that lacks a required check, names
  each one, and gives the command that asks for the missing ones,
  `timber test <component>@<version> --for <channel>`.
- `timber follow` waits on a required check, on a publish and on reports
  as on requirements, and records no refusal for it. An auto channel that
  waits for checks alone so moves by itself, to the newest version that
  has them all.
- `timber status` shows each required check of the newest version that a
  channel can take, as passed, failed or missing, in its text and its
  JSON.
- A publish of a policy that names a check answers that policy refused.
  It names the channel, its component and the check, says that timber's
  store cannot keep a required check yet, and says to take the entry out
  until a timber that can. Its versions are published as before.

Out of scope, each with the change that it waits on:

- Keeping a check in the policy that timber's store declares, and keeping
  each signed result that a move counts in that store:
  `timber-keeps-in-its-store-each-signed-run-that-it-counts`. An export
  and a CI job that reads timber's store alone wait on it too.
- The command `timber test`, its `--due`, and a missing check shown as
  running or as waiting: the unit that builds `timber test`. This change
  names the command and does not add it.
- Running a check at a landed revision and signing its result: sluice's
  own unit.
- The time at which main's workflow runs `timber follow`, and what starts
  it: the unit that starts it once a result arrives.
- Naming a check in a repository's policy, timber's own included: each
  repository's change after the store's unit. No policy names one here.

## Capabilities

### New Capabilities

- `version-checks`: what meets a check that a channel requires of a
  version, where it is read, and how a move that lacks one is answered.

### Modified Capabilities

- `policy-file`: a `require` entry of the kind `check`, and where it may
  be written.
- `seam-contracts`: the landing's results at a revision, a claim asked of
  the version once, and the refusal and the wait that name checks.
- `sluice-landing`: the signed results recorded at a revision.
- `branch-landing`: a plain branch holds no results at a revision.
- `seam-fakes`: the fake landing's results at a revision.
- `conformance-suite`: the landing's group and the core's groups hold the
  new behaviour.
- `move-checks`: a version is counted or refused on its checks too.
- `policy-moves`: a channel waits on a check, and moves once each has
  passed.
- `channel-status`: each channel's required checks.
- `publishing`: a policy naming a check stops no component.
- `drive-store`: timber's store for a drive refuses a policy that names a
  check.

## Impact

- `crates/timber-seams`: the claim's kinds, the required claim, the
  landing trait, the refusals and the wait.
- `crates/timber-core`: a new module that judges the checks, and the
  check of a move, the promotion, the policy's moves, the apply and the
  status that ask it.
- `crates/timber-fakes`, `crates/timber-conformance`,
  `crates/timber-verify`: the new operation, scenarios and kind.
- `crates/timber`: the policy file, both landings, the drive store's
  record of a policy, and the text of promote, follow, status and policy.
- `site/`: the guides on self-hosting, landings, signers and ledgers.
- No event, table or pinned schema of the drive store changes, and no
  dependency is added.
