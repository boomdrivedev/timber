# releases Specification

## Purpose
How a landing of `main` becomes a release of timber: the repository keeps
the pool's workflows and `timber.yml` alone, main's gate builds each
archive on timber's Actions pool (off since 28 December 2026), the pool pushes
each build's cache entry to timber's store, timber's policy names the
components and what accepts a version, `timber.yml`'s job publishes and
follows each landing, and timber's GitHub release follows `beta`.

## Requirements

### Requirement: timber and its site are the components of timber's policy

`.config/timber.toml` SHALL declare `timber`, prefix `v`, whose outputs
`timber-<system>.tar.gz` `cli:dist-<system>` makes and whose
`timber-starts-wasm.tar.gz` `starts:dist-wasm` makes, and `site`, prefix
`site-v`, whose `timber-site.tar.gz` `site:release` makes, each packed as
`file`, each component's paths holding its tasks' inputs, and
`breaking_always_bump_major = false`. `root:release` SHALL fail where a
task is missing or reads outside its component's paths.

#### Scenario: The tree as it lands

- **WHEN** `root:release` reads `.config/timber.toml` and the tasks of `cli`, `starts` and `site`
- **THEN** it passes: each output's task is a task of its project, each of its inputs is among its component's paths, and `[version]` gives `breaking_always_bump_major = false`

#### Scenario: timber reads its own policy

- **WHEN** the policy file profile's test `timbers_own_policy_reads` reads the tree's `.config/timber.toml`
- **THEN** nothing of it is unreadable, and it declares `timber` with its four outputs and their tasks, `site` with `timber-site.tar.gz` and `site:release`, the installations `github` of `timber` and `live` of `site`, `beta` and `stable` as given, and no `[workflow] action`, since `timber.yml` names timber's action at `v1`

#### Scenario: A policy that leaves out the rule's module

- **WHEN** `.config/timber.toml` names `timber-starts-wasm.tar.gz` in no list of `timber`'s outputs or of the GitHub release's files
- **THEN** `root:release` fails, naming the component, the installation `github` and that output

#### Scenario: A task that moon lacks

- **WHEN** `[build.outputs."timber-x86_64-linux.tar.gz"]` names `task = "cli:dist-x86-linux"`
- **THEN** `root:release` fails, naming the output and the task ("a task moon lacks" in `check-release-cases.sh`)

#### Scenario: An input outside the component

- **WHEN** a dist task reads `schema/**` and the component's paths leave it out
- **THEN** `root:release` fails, naming the task and `schema/**`

#### Scenario: The given bump of the major version

- **WHEN** `[version]` names no `breaking_always_bump_major`
- **THEN** `root:release` fails, naming `[version]` and `breaking_always_bump_major`

#### Scenario: A site output another task makes

- **WHEN** `[build.outputs."timber-site.tar.gz"]` names `task = "site:build"`
- **THEN** `root:release` fails, naming `timber-site.tar.gz`, `site:build` and `site:release`

### Requirement: Each archive is built on its own system

`cli:dist-<system>`, for `x86_64-linux`, `aarch64-linux` and
`aarch64-darwin`, SHALL build `timber` and `docker-credential-timber`
with `cargo zigbuild --release --locked` for its system's target in a
target folder of its own, and pack them alone into
`timber-<system>.tar.gz`. Each SHALL refuse another system, naming both,
packing nothing. Each SHALL fail unless both print one tree line and, on
Linux, ask for no program interpreter, or, on macOS, link no library
outside `/usr/lib` and `/System`.

#### Scenario: Another system

- **WHEN** `sh crates/timber/dist.sh x86_64-linux` runs on an Apple-silicon Mac
- **THEN** it exits non-zero, naming `x86_64-linux` and `aarch64-darwin`, and packs nothing

#### Scenario: A Linux archive

- **WHEN** `cli:dist-x86_64-linux` runs on an `x86_64` Linux runner that proto alone set up from `.prototools`
- **THEN** `timber-x86_64-linux.tar.gz` holds `timber` and `docker-credential-timber` alone, neither asking for a program interpreter, `timber --version` beginning `timber tree ` and the tree id of the checkout's files, and `docker-credential-timber version` beginning `docker-credential-timber tree ` and the same tree id

#### Scenario: The macOS archive

- **WHEN** `cli:dist-aarch64-darwin` runs on an Apple-silicon Mac
- **THEN** `timber-aarch64-darwin.tar.gz` holds `timber` and `docker-credential-timber` alone, whose `otool -L` names only libraries under `/usr/lib` and `/System`, `timber --version` beginning `timber tree ` and the tree id of the checkout's files, and `docker-credential-timber version` beginning `docker-credential-timber tree ` and the same tree id

#### Scenario: Two commits of the same files

- **WHEN** `cli:dist-<system>` builds one checkout at a commit, and builds it again from nothing at a later commit of the same files
- **THEN** each of the two programs is the same in both archives, byte for byte

#### Scenario: A macOS binary that links a library of Nix

- **WHEN** the `timber` or the `docker-credential-timber` that `cli:dist-aarch64-darwin` built links a library under `/nix/store`
- **THEN** it exits non-zero, naming the binary and the library, and packs nothing

### Requirement: Main's gate requires the archives, built on the pool

`main` and `bolt/*` SHALL each require `#check-static` on `macos-arm64`.
`main` alone SHALL require each output's task,
each on a system that only the pool `forge` has runners for, and `bolt/*`
SHALL name the same systems. deneb's signer SHALL claim `macos-arm64`
alone, so no archive is built on deneb. A bolt's gate departs from
`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`.

#### Scenario: The policy

- **WHEN** the tasks are on, and `root:release` reads `.config/sluice.toml`
- **THEN** `main` requires each output's task, `site:release` among them, `bolt/*` requires none of them, and both name the same system for each, one that `[pools.forge]` has a runner for and that `[signers.sessions]` does not claim

#### Scenario: A dist task deneb could take

- **WHEN** `[signers.sessions]` claims every system
- **THEN** `root:release` fails, naming `sessions` and `linux-x64`

#### Scenario: The macOS archive on deneb's system

- **WHEN** `[branches.main.systems_for]` runs `cli:dist-aarch64-darwin` on `macos-arm64`
- **THEN** `root:release` fails, naming `cli:dist-aarch64-darwin`, `macos-arm64` and `pool-macos-arm64`

#### Scenario: Main's gate that builds no macOS archive

- **WHEN** the tasks are on, and `[branches.main]` does not require `cli:dist-aarch64-darwin`
- **THEN** `root:release` fails, naming `main`, `cli:dist-aarch64-darwin` and `timber-aarch64-darwin.tar.gz`

#### Scenario: A bolt's archive on another system than main's

- **WHEN** `[branches."bolt/*".systems_for]` runs `cli:dist-x86_64-linux` on `macos-arm64`
- **THEN** `root:release` fails, naming `bolt/*`, `cli:dist-x86_64-linux`, `macos-arm64` and `linux-x64`

### Requirement: Main's gate leaves the pool's builds out until GitHub's jobs run

Each output's task is off in `main`'s gate since
28 December 2026: GitHub's jobs can't fetch moon's plugins at their old
address. Until a Sluice that gives the new address runs in those jobs,
`main` SHALL hold them as comments, `root:release` SHALL ask `main` for
none, and their systems, pool and signer SHALL stay declared. They come
back all together.

#### Scenario: The tasks are off

- **WHEN** the tasks are comments in `[branches.main]`, and `root:release` reads `.config/sluice.toml`
- **THEN** it fails on no task that `main` does not require, and still fails on one whose system is another

### Requirement: A version is accepted on the pool's verdicts of the archives

`[acceptance]` SHALL require main's provenance of every artifact and a
verdict of each output's task by `forge`, `sluice.yml`'s identity on
`main` as sluice's `[signers.forge]` names it, which claims those
verdicts alone. The signer `main` SHALL be `timber.yml`'s identity on
`main`, which claims provenance and promotions alone
(`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The acceptance

- **WHEN** `root:release` reads both policies
- **THEN** `[acceptance]` requires main's provenance and a verdict of each output's task by `forge`, whose workflow and branch are those of sluice's `[signers.forge]`, and `main` is `timber.yml`'s identity on `main`

#### Scenario: Another workflow as the verdicts' signer

- **WHEN** timber's `[signers.forge]` names `.github/workflows/timber.yml`
- **THEN** `root:release` fails, naming `forge` and both workflows

#### Scenario: An acceptance that asks no provenance

- **WHEN** timber's `[acceptance]` requires no provenance by `main`
- **THEN** `root:release` fails, saying that it requires no provenance by main

#### Scenario: main as the deleted workflow's identity

- **WHEN** timber's `[signers.main]` names `.github/workflows/ci.yml@refs/heads/main`
- **THEN** `root:release` fails, naming `main` and `.github/workflows/timber.yml@refs/heads/main`

### Requirement: timber.yml publishes and follows each landing

On each push to `main`, `timber.yml`'s one job, `timber`, SHALL run
timber's action, which publishes the pushed commit and then follows each
version the publish names, and on the cloud's dispatch applies an
installation (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).
The job SHALL be granted `id-token: write`, SHALL run no step of a build
or of its tests, and its runs SHALL go one at a time in their group, none
in progress cancelled.

#### Scenario: The workflow

- **WHEN** `root:release` reads `.github/workflows/timber.yml`
- **THEN** it runs on a push of `main`, holds the one job `timber`, whose one step is `boomdrivedev/timber-action` at a released tag or a full commit hash with `registry` and `drive`, and whose permissions grant `id-token: write`
- **AND** its concurrency names `cancel-in-progress: false`

#### Scenario: A test job given the identity

- **WHEN** `timber.yml` holds a second job, `build`, granted `id-token: write`
- **THEN** `root:release` fails, naming `build` as a job beside `timber`

### Requirement: timber's GitHub release follows beta

`.config/timber.toml` SHALL declare the installation `github` of
`timber`: it follows `beta`, GitHub Actions applies it, and its target
is `github_release`, with the credential `TIMBER_RELEASES` and the four
archives as its assets. So each version that `beta` takes has its
GitHub release: the tag of the landed commit, with the archives that
main's gate built. `stable` SHALL stay as timber gives it.

#### Scenario: The installation

- **WHEN** `root:release` reads `.config/timber.toml`
- **THEN** `github` names `channel = "beta"`, `runs = { ci = "github-actions" }`, and `target.github_release` with `credential = "TIMBER_RELEASES"` and each output as an asset

#### Scenario: A release that follows beta

- **WHEN** `github` names `channel = "beta"`, as the policy file's test `timbers_own_policy_reads` holds it
- **THEN** `root:release` names nothing of `github`'s channel

#### Scenario: A release that follows stable

- **WHEN** `github` names `channel = "stable"`
- **THEN** `root:release` fails, naming `github`, `stable` and `beta`

#### Scenario: An archive left off the release

- **WHEN** `target.github_release` names `files = ["timber-x86_64-linux.tar.gz"]`
- **THEN** `root:release` fails, naming `timber-aarch64-linux.tar.gz`

### Requirement: The pool's checks job pushes each archive's cache entry by timber's action

Among the repository's own steps, the pool's checks job SHALL run
`boomdrivedev/timber-action/push` at any ref. Its `checkout` SHALL be
the output `checkout` of the job's step of `boomdrivedev/sluice-action`.
The step pushes each archive's cache entry from the checkout the checks
ran in (`timbers-action-pushes-a-checks-jobs-cache-entries@d03bba119e99`).
A step that runs timber by hand is no such push
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).

#### Scenario: The checks job's own steps

- **WHEN** `root:release` reads `.github/workflows/sluice.yml`
- **THEN** its checks job's own steps run `boomdrivedev/timber-action/push` with `checkout: ${{ steps.sluice.outputs.checkout }}`, where `sluice` is the id of the job's step of `boomdrivedev/sluice-action`

#### Scenario: A push at another ref

- **WHEN** the push names `boomdrivedev/timber-action/push` at a full commit hash in place of `v1`
- **THEN** `root:release` passes, and reads no timber version of the push or of the publish

#### Scenario: A push with no checkout

- **WHEN** the push names no `checkout`
- **THEN** `root:release` fails, naming the push and the sluice step's `${{ steps.sluice.outputs.checkout }}`

#### Scenario: A checkout that is not the sluice step's

- **WHEN** the push's `checkout` is `${{ github.workspace }}`
- **THEN** `root:release` fails, naming that checkout and the sluice step's `${{ steps.sluice.outputs.checkout }}`

#### Scenario: No push

- **WHEN** the checks job's own steps hold no step of `boomdrivedev/timber-action/push`
- **THEN** `root:release` fails, naming `boomdrivedev/timber-action/push`

#### Scenario: A push that runs timber by hand

- **WHEN** the checks job's own step runs `nix run "$TIMBER" -- push --left` in the sluice step's checkout
- **THEN** `root:release` fails, naming `boomdrivedev/timber-action/push`

#### Scenario: A cache entry the publish's timber cannot render

- **WHEN** the push ran timber 0.18.0 through `timber-action/push@v1`, the `publish` job runs timber v0.16.1, and the publish renders no cache entry of `timber-x86_64-linux.tar.gz`'s build from the store
- **THEN** the publish refuses the version whole, naming the output and its build, and claims, packs and names nothing (`a-version-with-one-refused-artifact-is-refused-whole@9f2e272be4b5`; the conformance case "an entry missing from the store")

### Requirement: The archives link with the tree's zig

`cli:dist-<system>` SHALL compile the C code of timber's crates and link
the binary with the zig and cargo-zigbuild that `.prototools` pins, on
a host and on a pool set up by proto alike, and SHALL fail, naming both
releases, where the zig or the cargo-zigbuild it runs is another
release. The devenv shell SHALL give no C compiler of its own for the
archives
(`the-linux-archives-build-with-zig-from-the-trees-pins@abbffdfad5ef`).

#### Scenario: A zig other than the pin

- **WHEN** the zig that `dist.sh` runs answers a release other than the one `.prototools` pins
- **THEN** it exits non-zero, naming both releases, and builds nothing

### Requirement: timber.yml's job is one step of timber's action

The job's one step SHALL be `boomdrivedev/timber-action` with the inputs
`registry` and `drive`, at a released tag, `v<major>` or
`v<major>.<minor>.<patch>`, or at a commit by its full 40-hex hash, the
form a stuck release's fix build takes
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
`root:release` SHALL refuse each other step, naming it
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).

#### Scenario: A publish by a fix build's commit

- **WHEN** the step names `boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5` in place of `v1`
- **THEN** `root:release` passes, and reads nothing of the timber the action installs

#### Scenario: A short hash

- **WHEN** the step names `boomdrivedev/timber-action@ac1f566`
- **THEN** `root:release` fails, naming `ac1f566` as neither a released tag nor a full commit hash

#### Scenario: No drive

- **WHEN** the step gives no input `drive`
- **THEN** `root:release` fails, naming `boomdrivedev/timber-action` and `drive`

### Requirement: timber.yml's job installs nothing by hand

No step of `timber.yml`'s job SHALL run `curl`, `sha256sum` or `tar`, or
install Nix: timber's action installs timber and checks its digest, and
the job installs no Nix
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).
`root:release` SHALL name each one it finds.

#### Scenario: A hand-written install

- **WHEN** the job checks out the repository, installs timber with `curl`, `sha256sum` and `tar`, and runs `timber publish` and `timber follow` in steps of its own
- **THEN** `root:release` fails, naming `curl`, `sha256sum` and `tar`, the step `Install timber`, and `boomdrivedev/timber-action`

#### Scenario: A publish that installs Nix

- **WHEN** a step of `cachix/install-nix-action@v31` comes before the step of timber's action
- **THEN** `root:release` fails, naming `install-nix-action` as an install of Nix, and the step `cachix/install-nix-action@v31` beside timber's action

### Requirement: The repository's workflows are the pool's and timber's

`.github/workflows/` SHALL hold exactly `sluice.yml`, `sluice-pr.yml` and
`timber.yml`: sluice's pool and timber's one workflow
(`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).
`root:release` SHALL fail with one line for each other file there,
naming it, and one for each of the three that is missing.

#### Scenario: The three workflows

- **WHEN** `root:release` lists `.github/workflows/`
- **THEN** it finds `sluice.yml`, `sluice-pr.yml` and `timber.yml` and no other file

#### Scenario: A fourth workflow

- **WHEN** `.github/workflows/` holds `ci.yml` beside the three
- **THEN** `root:release` fails with the line `release: .github/workflows/ci.yml: is no workflow of the pool's or timber's, and the repository keeps sluice.yml, sluice-pr.yml and timber.yml alone`

#### Scenario: A missing workflow

- **WHEN** `.github/workflows/` holds no `timber.yml`
- **THEN** `root:release` fails, naming `.github/workflows/timber.yml` as missing
