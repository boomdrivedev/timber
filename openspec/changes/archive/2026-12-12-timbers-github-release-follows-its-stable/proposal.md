# Proposal

## Why

timber makes no release of its own now: its tree names no version, and
its CI makes no version, tag or release. Nothing yet publishes timber
through timber's publish. The accepted decision
`timbers-own-github-release-follows-its-stable@2c147a9fe544` has
timber's GitHub release follow timber's `stable` through the
`github_release` target. That release takes the tag of the landed
commit that `stable` holds, with the Linux binaries that the gate built
for that commit. The binaries name their revision and their build,
never their version
(`timbers-binary-names-its-revision-and-its-build@0961172594e9`). This
change declares timber to its own publish, has main's gate build the
binaries, and publishes each landing of `main`. It follows the form of
sluice's change `sluice-is-versioned-by-timbers-publish`, which is the
family's pattern for a tool that releases binaries.

## What Changes

- **timber declares itself to its own publish.** `.config/timber.toml`
  declares one component, `timber`, with the prefix `v`. Its outputs are
  `timber-x86_64-linux.tar.gz` and `timber-aarch64-linux.tar.gz`, each
  packed as `file`. Its paths are what a version of timber is made from.
  Its `[version]` keeps the bump that `cliff.toml`'s `[bump]` gave:
  `breaking_always_bump_major = false`.
- **Main's gate builds the two Linux archives.** The new tasks
  `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` run
  `crates/timber/dist.sh`. It builds `timber` with cargo for the musl
  target of its system, static, so that it runs on a GitHub-hosted
  runner with no Nix (`a-timber-release-runs-on-a-runner-with-no-nix`).
  It packs the binary as the task's output. `rust-toolchain.toml` adds
  the two musl targets, and `devenv.nix` gives their C compiler on
  Linux.
- **timber gets an Actions pool.** `.config/sluice.toml` names the
  systems, the pool `forge` on GitHub's Linux runners, and its signer.
  `main` requires `#check-static` on deneb and each archive's task on
  its own system on the pool. A bolt's gate still requires
  `#check-static` alone
  (`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`).
  The workflows `sluice.yml` and `sluice-pr.yml` are the ones that
  `sluice init actions` writes. The run job's own step pushes each
  build's cache entry to timber's store with `timber push --left`.
- **Main's CI publishes and follows each landing.** `ci.yml` gains the
  job `landing`, which reads the `Sluice-Tested` trailer, and the job
  `publish`. That job runs `timber publish` on the pushed commit and
  then `timber follow` with the version it named. It is the only job
  granted the workflow's identity
  (`mains-ci-job-runs-timber-follow-after-its-publish`). The publish
  takes each archive from the cache entry that the pool's verdict names,
  and builds nothing
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing`).
- **The GitHub release follows `stable`.** The installation `github` of
  `timber` follows `stable` and is applied by GitHub Actions. Its target
  is `github_release`, with the credential `timber-releases` and the two
  archives as its assets.
- **`root:release` holds this wiring.** `check-release.sh` reads both
  policies, `cli`'s tasks and the two workflows, and fails on each break
  of the new spec `releases`. `root:release-cases` plants each break.
  Both scripts are copied from sluice's.
- The `versioning` spec says that no workflow line tags or releases.
  timber's publish, in the `publish` job, tags each version, and the
  installation `github` makes each GitHub release. `README.md`,
  `CLAUDE.md`, `.moon/workspace.yml` and `.config/sluice.toml` say what
  main's gate builds and how a landing is published.

Out of scope, each waiting on a later change:

- `stable`'s policy. `stable` stays as timber gives it: bound to `beta`
  and moved by a person's promotion. Its policy, `auto` on the verdict
  of timber's slower suite
  (`beta-takes-each-landing-and-stable-waits-where-others-take-it`),
  waits on timber's change that spells a gate with `require`, `policy`
  and `approvers`
  (`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
  bolt `timber-gates-a-channel-by-require-policy-and-approvers`).
- The job that applies the installation `github`. timber's setup writes
  it, with `boomdrivedev/timber-action`
  (`timber-runs-in-a-ci-job-by-its-own-action`), and neither is built:
  timber-action's own open change brings the action. Until both stand,
  and `stable` moves, no new GitHub release of timber is made. The
  releases up to `v0.16.1` stay.
- A macOS archive. The claims ask for the Linux binaries. A Mac takes
  timber through the flake.

## Capabilities

### New Capabilities

- `releases`: how a landing of `main` becomes a release of timber. Main's
  gate builds each Linux archive on timber's Actions pool, and the pool
  pushes each build's cache entry. timber's policy names the component
  and what accepts a version. CI's `publish` job publishes and follows
  each landing. The GitHub release follows `stable`.

### Modified Capabilities

- `the-gate`: main's gate requires the archives' tasks beside
  `#check-static`, and a bolt's gate still requires `#check-static`
  alone. The archives' tasks each build in a target folder of their own.
- `versioning`: no workflow line makes a version, a tag or a release.
  timber's publish, in the `publish` job, tags each version, and the
  installation `github` makes the GitHub release.

## Impact

- Code: new `.config/timber.toml`, `crates/timber/dist.sh`,
  `check-release.sh`, `check-release-cases.sh`,
  `.github/workflows/sluice.yml` and `.github/workflows/sluice-pr.yml`;
  changed `.config/sluice.toml`, `.github/workflows/ci.yml`,
  `crates/timber/moon.yml`, `moon.yml`, `rust-toolchain.toml`,
  `check-toolchain.sh`, `devenv.nix`, `.gitignore`,
  `.moon/workspace.yml`, `README.md` and `CLAUDE.md`. No crate's code
  changes. One test of the policy file profile reads timber's own
  `.config/timber.toml`.
- Gate: every landing on `main` waits for both archives, built on the
  pool's Linux runners. A bolt's gate is unchanged.
- Before the bolt lands on `main`, ops must register
  `boomdrivedev/timber` with its drive and set the repository's
  variables `TIMBER_DRIVE` and `TIMBER_REGISTRY`. ops must also set the
  GitHub App's settings that `sluice init actions` names, and sluice's
  pool must run live. Without these, no landing on `main` passes its
  gate (design.md, Migration Plan).
- Other repositories: none changes. timber-action and the site's
  self-hosting guide download `timber-<system>.tar.gz`, the names that
  the archives keep.
