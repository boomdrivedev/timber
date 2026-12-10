# Proposal

## Why

timber's action installs the timber release that its own version names
on the runner its job runs on
(`timber-runs-in-a-ci-job-by-its-own-action`), and a GitHub-hosted
runner has no Nix. CI's binaries job builds each release's binaries with
`nix build .#default`, so the Linux binary of v0.11.3 is linked to a
glibc under `/nix/store` and does not run there. The claim
`a-timber-release-runs-on-a-runner-with-no-nix` asks that each release
carry a Linux binary for x86_64 and for arm64 that runs on such a runner.

Source: `a-timber-release-runs-on-a-runner-with-no-nix@333abd580bb6`.

## What Changes

- **The binaries are cargo's, as sluice's and boom's are.** CI's binaries
  job builds each release's binaries with cargo, by the Rust that
  `rust-toolchain.toml` names, on a runner with no Nix: Linux's static
  against musl, for `x86_64-unknown-linux-musl` and
  `aarch64-unknown-linux-musl`, and macOS's for `aarch64-apple-darwin`,
  linking only the system's libraries. It takes sluice's binaries job,
  the family's one form of it, and keeps timber's release commit.
- **The job installs no Nix.** It runs each binary on the runner that
  built it, which holds nothing in `/nix/store`, and fails unless
  `timber --version` names the release commit as its revision. On Linux
  it also fails where the binary asks for a program interpreter, so it
  needs no library on any runner.
- **The version job holds the flake's package to the release's
  version.** The binaries job, with no Nix, no longer evaluates the
  flake; the version job, which has Nix, evaluates `.#default.version`
  on the release commit it makes.
- The assets keep their names, `timber-<system>.tar.gz`, each holding
  `timber`, so timber's action finds them where it looks.
- `root:release` (`check-release.sh`) holds the workflow to these steps.

Out of scope, each waiting on a later change:

- timber's action, boomdrivedev/timber-action, installing the release on
  the runner: its change `timber-runs-an-environments-apply-as-a-github-action`
  waits on a release that this change's binaries job makes.
- A build of the static binaries on each pull request: as sluice's, the
  binaries are built only for a release; the first release after this
  change lands is their proof on GitHub.
- The flake's package and the build job, which still build timber with
  Nix for Nix hosts (the claim's "does not break it").

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-version`: the binaries job builds with cargo on a runner with
  no Nix, and each release carries Linux binaries for x86_64 and arm64
  that run where no Nix is; the version job, not the binaries job, holds
  the flake's package to the release's version.

## Impact

- Files: `.github/workflows/ci.yml` (the version and binaries jobs) and
  `check-release.sh` (the `root:release` task's reading of them).
- Releases: from the first release after this change lands, the
  `timber-x86_64-linux.tar.gz`, `timber-aarch64-linux.tar.gz` and
  `timber-aarch64-darwin.tar.gz` assets hold cargo's binaries, which
  need no Nix to run. Their `timber --version` says `built by rustc
  <version> (...) for <target>`.
- Hosts that install timber through the flake or Boomdrive's set are not
  changed.
