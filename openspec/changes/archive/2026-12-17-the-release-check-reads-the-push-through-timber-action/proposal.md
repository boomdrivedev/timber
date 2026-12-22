# Proposal

## Why

timber's main moved on 2026-12-17 to 88c6fcd. Its pool's run job now
pushes each build's cache entry by `boomdrivedev/timber-action/push@v1`,
whose `checkout` is the sluice step's output `checkout`. That replaces
the inline `nix run "$TIMBER" -- push --left` step
(`timbers-action-pushes-a-checks-jobs-cache-entries@d03bba119e99`).
`root:release` still requires the inline step. So ci run 50087497499
failed its fast job, ci's publish is skipped at each push to main, and
timber cannot release.

The spec `releases` also says that the push runs timber at the tag that
`ci.yml`'s `publish` job runs. No accepted claim carries that sentence.
It came from design decision 5 of the decision
`timbers-main-gate-builds-its-linux-archives-and-ci-publishes-each-landing`,
which was withdrawn in entry 6142. Today the two differ: timber-action
v1 (v1.0.1) installs timber 0.18.0, and the publish job runs v0.16.1.

## What Changes

- The design's ruling, given through boomdrive-ops on 2026-12-17: "(b).
  The one-timber sentence stands on a withdrawn decision, and no
  accepted claim carries it. What keeps a mismatch safe is the accepted
  a-version-with-one-refused-artifact-is-refused-whole@9f2e272be4b5".
- The requirement "The pool's run job pushes each archive's cache
  entry" and its scenarios "The run job's own steps" and "Two timbers"
  are removed. The requirement "The pool's run job pushes each
  archive's cache entry by timber's action" takes its place. The push
  is a step of `boomdrivedev/timber-action/push` at any ref, whose
  `checkout` is the output `checkout` of the job's step of
  `boomdrivedev/sluice-action`. A step that runs timber by hand is no
  such push.
- A scenario holds what keeps two timbers safe. A publish that renders
  no cache entry of an archive's build refuses the version whole,
  naming the archive and its build, and claims, packs and names
  nothing.
- `root:release` (`check-release.sh`) reads the run job's steps for
  that push. It reads no timber version, of the push or of the publish.
- `root:release-cases` (`check-release-cases.sh`) drops "Two timbers".
  It adds a push at another ref, which passes. It adds four breaks,
  each of which fails: a push with no `checkout`, a `checkout` that is
  not the sluice step's, no push, and a push that runs timber by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the pool's push is held by its action's form, and the
  push and the publish may run two timber releases.

## Impact

- `check-release.sh`, `check-release-cases.sh` and the spec `releases`.
- Nothing in `.github/workflows/` changes. The pin commit's shape
  stands.
- Out of scope: which timber `ci.yml`'s publish runs. The first publish
  on main shows whether 0.16.1 reads the entries that 0.18.0 pushed.
  Where it refuses, a later landing moves the publish to 0.18.0.
- Out of scope: sluice's own `check-release.sh`, which timber's is a
  copy of. It still requires the inline push and one timber, as sluice's
  pool still pushes inline at v0.16.0. When sluice's pool moves to
  `timber-action/push`, sluice's check takes this change.
