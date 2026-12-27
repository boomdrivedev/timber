# Proposal

## Why

A team's own computer, such as one Mac Studio, can build a version's
outputs and sign their results through the merge queue, and timber refuses
each of those results. sluice signs a computer's result with an SSH key in
the signing name `sluice-run`, and timber's host key signer reads a
signature in its own name, `timber-claim`, alone. So a signer that
`.config/timber.toml` lists with `ssh` and `kinds = ["verdict"]` counts for
nothing, although the file reads. Step 8 of the milestone needs it.

## What Changes

- A result signed by a key that the policy lists with `ssh`,
  `kinds = ["verdict"]` and the result's check in `checks` counts, as a
  workflow signer's does: for a claim that `[acceptance]` requires, for a
  check that a channel requires, and for the files that a publish takes.
- The two signing names stay apart. A result of the merge queue's counts
  only in sluice's name, and every claim of timber's only in timber's. No
  signature is tried in both, so a signature for one is worth nothing for
  the other, whatever `kinds` its key is listed with.
- A result that `[acceptance]` requires counts only where the policy under
  which the landing was judged counts it too, in every check of a move: a new
  move's, an apply's, a follower's and `timber verify`'s.
- What a result says is read from the merge queue's signed statement alone:
  the check, the build, the outcome and whether it was replayed.
- A carried result counts only in a provenance that counts, for every check,
  and an earlier pass only through a replay that a listed signer signed. A
  layout holds a version by the same rule.
- Only a result that counts chooses the build that a publish takes. Where no
  pass of an output's task counts, the publish refuses and says why. A policy
  that lists no signer of results publishes as before, but its provenance
  carries no earlier pass.
- A refusal over a result that is there and does not count names the signer
  that is missing and why, and gives the line of the policy that would name
  it: the key, the kind, the check, or the requirement's `signers`. The name
  a result is recorded under is told as that, never as who signed it. A key
  comes with its fingerprint to compare, and never in place of a listed one. A
  publish that lacks a cache entry, and a refusal of a channel's required
  check, say the same.
- The guides say how a computer's key is listed for results.

Out of scope:

- Listing the Mac Studio's key in timber's own `.config/timber.toml`, and
  taking a check from the pool to it. That is a landing of the policy of its
  own, after a released timber holds this change.
- A signer that names the machines of a pool in the account's ledger,
  `machines` and `pool`
  (`the-accounts-ledger-vouches-for-each-machine-of-a-pool`, points 1 to 5).
  This change is point 6's signer that lists its key. The other waits for
  the change that gives the policy its `[roots.<name>]` `domain`.
- Any change of sluice's: what it signs, and the name it signs in, stay.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-key-signer`: a signature is told in the one signing name that what
  is asked of it takes, and the profile gives the listing that would name a
  key.
- `seam-contracts`: verify is asked of a claim of timber's or of a merge
  queue's result, and a signer may give the listing that would name a
  signature's maker.
- `seam-fakes`: the fake signer records which of the two it was asked, and
  gives the listing a test scripts.
- `attestation-verification`: a verdict that a provenance carries is told
  as the merge queue's result, and every attached claim as timber's.
- `move-checks`: a computer's result counts as a workflow's does, only where
  the judging policy counts it too, and a refusal names the missing signer
  and its line.
- `version-checks`: a refusal of a required check names the same.
- `publishing`: only a result that counts chooses the build that a publish
  takes, and a publish refused for a cache entry names the pass that did not
  count and its line. A provenance carries an earlier pass only by a listed
  signer's replay.
- `sluice-landing`: an earlier pass is answered for the same check alone, and
  carries the replays that it answers.
- `consumer-layouts`: a layout holds a version by a result only as a check of
  a move counts it.

## Impact

- `crates/timber-seams`: the signer seam's `verify` takes what it is asked
  of, so each profile, fake and test signer changes with it.
- `crates/timber-verify`: the host key's verify half, the telling of a
  claim, the signers' entries, the check of a move and of a required check.
- `crates/timber-core`: verify, and a publish's cache entries.
- `crates/timber-fakes`, `crates/timber-conformance`,
  `crates/timber-command`: the signer profiles and the tests.
- `site/`: the signers' guide and the self-hosting guide.
- The policy file's form, the claims timber signs and what a drive's store
  records do not change.
