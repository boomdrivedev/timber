# release-version Specification

## Purpose
How timber itself is released, so that a build of a release's tag reports
that release's version from timber's own tree, with nothing handed to the
build (agentplot/blueprints principle 14; record 0031; rule core.74).

## Requirements

### Requirement: Main's tree names no release

On main, every file that carries timber's version SHALL give `0.0.0`:
`Cargo.toml`'s `[workspace.package]`, which each crate takes,
`Cargo.lock`'s entries for timber's own crates, the Claude Code plugin's
manifest `plugins/claude-code/.claude-plugin/plugin.json`, and the herdr
plugin's manifest `plugins/herdr/herdr-plugin.toml`.

#### Scenario: Main's files

- **WHEN** `root:versions` reads main's tree
- **THEN** the workspace's version, each of timber's five crates in `Cargo.lock`, and each plugin's manifest give `0.0.0`, and the check passes

#### Scenario: A manifest at another version

- **WHEN** `root:versions`'s agreement reads a scratch copy of main's files whose herdr plugin's manifest gives `0.1.0`
- **THEN** it reports the copy, naming `plugins/herdr/herdr-plugin.toml` and the `0.1.0` it gives

### Requirement: set-version.sh writes a release's version into every file that carries timber's

`sh set-version.sh <x.y.z> [<root>]` SHALL write the version into every
file that carries timber's version under the root, the folder it is in
by default, and change no other line. It SHALL refuse a version that is
not `x.y.z`, and a file in which it finds no version, naming the file
and exiting non-zero. `sh set-version.sh --files` SHALL list the files
it writes, one per line.

#### Scenario: A release's version

- **WHEN** `sh set-version.sh 98.76.54 <copy>` runs on a scratch copy of main's files
- **THEN** each file gives `98.76.54`, and each file's difference from main's is exactly the lines that give the version

#### Scenario: Not a version

- **WHEN** `sh set-version.sh 0.56 <copy>` runs
- **THEN** it exits non-zero saying `0.56` is not a version `major.minor.patch`, and no file of the copy changes

#### Scenario: A file with no version

- **WHEN** `sh set-version.sh 98.76.54 <copy>` runs where the copy's Claude Code plugin manifest gives no `version`
- **THEN** it exits non-zero naming `plugins/claude-code/.claude-plugin/plugin.json`

#### Scenario: The files it writes

- **WHEN** `sh set-version.sh --files` runs
- **THEN** it prints `Cargo.toml`, `Cargo.lock`, `plugins/claude-code/.claude-plugin/plugin.json` and `plugins/herdr/herdr-plugin.toml`, one per line, and writes nothing

### Requirement: release-commit.sh makes one release commit wherever it runs

`sh release-commit.sh <x.y.z>` SHALL run `set-version.sh` on the commit
checked out and commit the files it writes, by path, as
`chore(release): v<x.y.z>`, with that commit as its one parent, by
`github-actions[bot]` as author and committer, both dated as the parent
was committed. It SHALL refuse a tree whose tracked files differ from
the commit checked out, committing nothing.

#### Scenario: Two clones of one commit

- **WHEN** `sh release-commit.sh 98.76.54` runs in two clones of one scratch commit
- **THEN** both make a commit with the same id, whose subject is `chore(release): v98.76.54`, whose one parent is the scratch commit, whose author and committer are `github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>` dated at the parent's commit time, and which changes exactly the files `set-version.sh --files` lists

#### Scenario: A tree that differs from its commit

- **WHEN** `sh release-commit.sh 98.76.54` runs in a clone where a tracked file has been changed
- **THEN** it exits non-zero saying the tree differs from its commit, and HEAD has not moved

#### Scenario: Not a version

- **WHEN** `sh release-commit.sh 0.56` runs in a clean clone
- **THEN** it exits non-zero, no file changes and HEAD has not moved

### Requirement: A release's tag names its release commit

CI SHALL release a version by tagging the release commit
`release-commit.sh` makes on the pushed commit. The version job SHALL
make it and hand on its id; the release job SHALL make it again, refuse
unless its id is the one handed on, tag it, push the tag and no other
ref, and publish the GitHub release with `--verify-tag`. Nothing SHALL
be committed to main, no branch pushed and no tag moved.

#### Scenario: The version and release jobs

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the version job runs `sh release-commit.sh` and hands on the commit's id; the release job runs `sh release-commit.sh "${TAG#v}"`, compares its commit with that id, runs `git tag "$TAG"`, pushes `refs/tags/$TAG` alone with no `+` and no `--force`, and runs `gh release create "$TAG" --verify-tag` with no `--target`

### Requirement: The release's binaries are built from the release commit with nothing given

CI's binaries job SHALL make the release commit with
`release-commit.sh`, refuse unless its id is the version job's, and
build it with `cargo build --release --locked -p timber` for the job's
target, by the Rust that `rust-toolchain.toml` names, given no variable
and no version. It SHALL fail unless the binary's `timber --version`
names that commit as its revision and names no version
(`timbers-binary-names-its-revision-and-its-build`).

#### Scenario: The binaries job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job runs `sh release-commit.sh "${TAG#v}"`, compares its commit with the version job's, runs `rustup toolchain install` and `cargo build --release --locked -p timber --target "$TARGET"`, names no `TIMBER_REVISION`, and fails unless `timber --version` begins `timber revision <that commit>, built by `

#### Scenario: The macOS binary

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job builds `aarch64-apple-darwin` on `macos-latest` as `aarch64-darwin` by the same cargo build, and packs `timber-aarch64-darwin.tar.gz`

### Requirement: A build takes its version from its tree alone

timber's flake SHALL version its package by `Cargo.toml`'s
`[workspace.package]` version and nothing else, and no part of the
release SHALL hand a build a version by a variable, an argument or an
impure read.

#### Scenario: Nothing hands a build a version

- **WHEN** `root:release` reads `flake.nix` and `.github/workflows/ci.yml`
- **THEN** neither names `TIMBER_VERSION`, `flake.nix` calls no `getEnv`, and the workflow passes `--impure` to no `nix build`

#### Scenario: The flake's package names the tree's version

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the build job fails unless `nix eval --raw .#default.version` gives `0.0.0`, and the version job fails unless, on the release commit it makes, it gives `${tag#v}`

### Requirement: CI reckons the next release from the newest tag by version

A release's tag names a commit off main's history. So CI's version job
SHALL run `next-version.sh`, which reckons the next version with
git-cliff's `--unreleased` and `--bumped-version`, whose range starts at
the newest tag. It SHALL give no version where that version has a tag.
The release's notes SHALL be git-cliff's `--unreleased` notes. The
conventional check SHALL check the commits since the newest `v*` tag by
version.

#### Scenario: The version, notes and conventional steps

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the version job runs `sh next-version.sh`, the release job's
  notes run `git-cliff --unreleased`, and the conventional job's range
  starts at the first of `git tag --list 'v*' --sort=-v:refname`, with
  no `git describe`

#### Scenario: No commit that bumps the version

- **WHEN** `next-version.sh` runs where the commits since the newest
  tag are chores alone
- **THEN** it prints nothing ("no bump" in `check-next-version.sh`)

### Requirement: Two pushes never reckon one tag

The runs of CI for pushes to main SHALL go one at a time, in the order
of the pushes. They SHALL go in one concurrency group of the workflow.
A push's run
SHALL NOT cancel the run that goes. No job SHALL name a group of its
own. The version job SHALL find the next version from the tags that the
repository holds when the job starts. A pull request's run SHALL wait
for no other run.

#### Scenario: The group of the runs

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the workflow's group is `release` for a push and the run's
  own for a pull request, with `cancel-in-progress: false`
- **AND** no job names a group

#### Scenario: A second push after the release of the first

- **WHEN** `next-version.sh` runs for a second push, with a fix since
  `v0.1.0`, after the release of the first push pushed `v0.1.1`
- **THEN** it prints `v0.1.2` ("two pushes" in
  `check-next-version.sh`)

#### Scenario: A run that a later release holds

- **WHEN** `next-version.sh` runs for the first push, after the release
  of the second push, which holds the commit of the first push, pushed
  `v0.1.2`
- **THEN** it prints nothing ("a late run" in `check-next-version.sh`)

### Requirement: Main's binary names the commit built and no version

CI's build job SHALL build main's package with `nix build .#default`
and fail unless the binary's `timber --version` names the commit built
as its revision and names no version
(`timbers-binary-names-its-revision-and-its-build`,
`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

#### Scenario: The build job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the build job runs `nix build .#default` and fails unless `timber --version` begins `timber revision $(git rev-parse HEAD), built by `, and neither it nor the binaries job matches a version before `revision`

### Requirement: Each release carries Linux binaries that need no Nix

Each timber release SHALL carry `timber-x86_64-linux.tar.gz` and
`timber-aarch64-linux.tar.gz`, each holding a `timber` linked static
against musl, which runs on a GitHub-hosted runner with no Nix and needs
no library under `/nix/store`
(`a-timber-release-runs-on-a-runner-with-no-nix`). CI's binaries job
SHALL install no Nix, and SHALL fail unless each binary runs on the
runner that built it and, on Linux, asks for no program interpreter.

#### Scenario: The Linux binaries' targets

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job builds `x86_64-unknown-linux-musl` on `ubuntu-latest` as `x86_64-linux` and `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm` as `aarch64-linux`, installs `musl-tools` on Linux, and packs `timber-${{ matrix.system }}.tar.gz` from `target/$TARGET/release`

#### Scenario: No Nix in the binaries job

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job uses no `install-nix-action` and runs no `nix build`, `nix eval` or `nix shell`, so its run of each binary is on a runner with nothing in `/nix/store`

#### Scenario: A Linux binary that asks for an interpreter

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the binaries job, on Linux, writes `readelf -lW` of the binary it built to a file, and fails where the file names a program interpreter

#### Scenario: The release waits on every binary

- **WHEN** `root:release` reads `.github/workflows/ci.yml`
- **THEN** the release job needs the binaries job, and publishes the `timber-*.tar.gz` assets it made
