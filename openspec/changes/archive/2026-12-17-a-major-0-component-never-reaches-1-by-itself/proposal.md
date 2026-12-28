# Proposal

## Why

timber's version rule took a component's bump from git-cliff, with the
policy's `[version]` keys as git-cliff's settings and git-cliff's
given settings where the table left them out. git-cliff's given
`breaking_always_bump_major = true` makes a breaking change bump the
major version at 0.x, so the rule moved a 0.x component to 1.0.0 by
itself.

boomdrive-ops found it on 2026-12-18. sluice's `.config/timber.toml`
has no `[version]` table, unlike timber's, which names
`features_always_bump_minor = true` and `breaking_always_bump_major =
false`. So at the pool bolt's landing, a261738, sluice's breaking
commits took git-cliff's given bump, and timber published sluice 1.0.0
and then 1.0.1.

The accepted
`a-breaking-change-bumps-the-minor-version-while-the-major-is-0@994d8597522f`
says: "While a component's major version is 0, a feature bumps its
minor version, and so does a breaking change." Its body makes a move to
1.0.0 a person's act, made on purpose.

## What Changes

- While a component's last release has the major version 0, the
  version rule bumps the minor version for a feature or a breaking
  change, and the patch version for a fix alone, whatever `[version]`
  says or leaves out. From 0.0.x too, a breaking change bumps the minor
  version. No commit makes 1.0.0.
- From 1.0.0, git-cliff's conventional bump applies, as before.
- The version rule has no bump setting.
- The policy file profile refuses declarations whose `[version]` gives
  `breaking_always_bump_major = true` or `features_always_bump_minor =
  false`, naming the key and the claim. `breaking_always_bump_major =
  false` and `features_always_bump_minor = true`, which every family
  policy that names them gives, still read.
- timber's `.config/timber.toml` keeps its `[version]` table, and its
  comment says why. `root:release` keeps requiring
  `breaking_always_bump_major = false` there, and its words for a table
  that leaves it out no longer call it "true as given".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `component-versions`: while the major version is 0, a feature or a
  breaking change bumps the minor version, and no commit makes 1.0.0.
- `policy-file`: a `[version]` key that would bump a 0.x component
  otherwise is refused, naming the claim.

## Impact

- `crates/timber-core/src/version.rs`, `crates/timber-seams/src/declarations.rs`
  and `crates/timber/src/profiles/policy/file/declarations.rs`, with
  their tests, and two cases of the policy file's `wrong/` table.
- `.config/timber.toml`'s comment, and the words of `check-release.sh`
  and `check-release-cases.sh`.
- Out of scope: a person's move of a component to 1.0.0. No claim
  designs it yet, and it waits on a change that Boom's design gives.
- Out of scope: sluice's 1.0.0 and 1.0.1, which stay published
  (`a-published-version-stays-where-it-was-published`). sluice is now
  at 1.x, where git-cliff's bump applies.
