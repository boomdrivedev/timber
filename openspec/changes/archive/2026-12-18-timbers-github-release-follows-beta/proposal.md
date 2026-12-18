# Proposal

## Why

timber's GitHub release follows `stable`. No member can yet sign a move
of timber's `stable`, so the installation never applies, and timber has
no GitHub release of any version that its publish named. The person,
2026-12-18: "Why don't we just fucking publish a release for each beta?
I don't get why it has to go to stable". Each beta version of timber
gets its GitHub release.

## What Changes

- In `.config/timber.toml`, the installation `github` of `timber`
  follows `beta` in place of `stable`, and its comment says why. Its
  runs, its target, its credential and its assets stay as they are.
- `stable` stays as timber gives it, bound to `beta` and moved by a
  person's promotion. The file names no policy of its own for it.
- `root:release` requires `channel = "beta"` on `github`, and its case
  of a release on the other channel names `stable`.
- The policy file's test `timbers_own_policy_reads` holds `github` on
  `beta`.
- `README.md` and the `releases` spec say that timber's GitHub release
  follows `beta`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: timber's GitHub release follows `beta`.

## Impact

- `.config/timber.toml`, `check-release.sh`, `check-release-cases.sh`,
  `crates/timber/src/profiles/policy/file/tests.rs`, `README.md`, and
  the `releases` spec.
- No code changes. The `github_release` target releases the tag of the
  version that the channel holds, whichever channel it follows.
- The change departs from the accepted
  `timbers-own-github-release-follows-its-stable@839a27c286cc`, as
  design decision 1 says.
- Out of scope: a policy of `stable`'s own, which waits on a change
  that gives timber's `stable` its signers.
- Out of scope: Boom's narratives that show timber's release on
  `stable`, which are design's to change in Boom.
