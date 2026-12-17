# Proposal

## Why

`ci.yml`'s `publish` job runs `github:boomdrivedev/timber/v0.16.1`, and
`sluice.yml`'s run job pushes each cache entry with the same release. So a
fix to timber's publish cannot publish itself: the landing that carries
`a-publish-runs-no-build-tool@425b9e23a77d` is published by `v0.16.1`,
which still reads moon's version on a runner with no moon, and timber's
release waits on its last release. timber's own publish runs the timber
of the commit it publishes instead, and timber's pool pushes with the
timber of the combination it checked.

## What Changes

- `ci.yml`'s `publish` job runs timber at the commit it publishes,
  `TIMBER: github:boomdrivedev/timber/${{ github.sha }}`, for both
  `timber publish "$GITHUB_SHA"` and `timber follow`, never at a release.
- `sluice.yml`'s run job pushes each build's cache entry with the timber
  of the combination its checks ran,
  `TIMBER: github:boomdrivedev/timber/${{ inputs.combination }}`. That is
  the tree that `publish` runs once it lands, so the push and the publish
  of one landing run one timber.
- `check-release.sh` (`root:release`) fails where either job runs timber
  at a release or at any other revision, naming the job and what it runs,
  in the place of its check that the two jobs name one tag.
  `check-release-cases.sh` (`root:release-cases`) plants a release in
  each job.
- The comments of both workflows say which timber each job runs and why,
  naming the claims they depart from.
- The decision is proposed to Boom as the claim
  `timbers-own-publish-runs-the-timber-it-landed`, naming the claims it
  departs from and why.

Out of scope:

- Every other repository's publish and push, which run timber's action
  at a release (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`,
  `timbers-action-pushes-a-checks-jobs-cache-entries`). Each moves its
  action to the version that carries `a-publish-runs-no-build-tool` by its
  own change, once ops have published that version through this change.
- Removing Nix from timber's own `publish` and run jobs. No release holds
  the commit's timber, so the job builds it from the commit's flake; a
  binary cache for those builds waits on a change of its own.
- `ci.yml`'s `build` and `fast` jobs, and `sluice-pr.yml`, which run no
  timber command.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: the pool's run job pushes with the timber of the
  combination it checked, and main's `publish` job runs the timber of the
  commit it publishes; neither runs a release.

## Impact

- `.github/workflows/ci.yml` (the `publish` job and the file's comment).
- `.github/workflows/sluice.yml` (the run job's own step, between the
  `# sluice:` lines that `sluice init actions --force` keeps).
- `check-release.sh`, `check-release-cases.sh`.
- Each `publish` and each pool run builds timber from its commit's flake,
  as it built `v0.16.1` from its flake: no binary cache holds either.
- No code of timber's crates, no dependency and no site page changes.
