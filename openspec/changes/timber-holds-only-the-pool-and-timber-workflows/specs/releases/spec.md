## RENAMED Requirements

- FROM: `### Requirement: timber is one component of timber's policy`
- TO: `### Requirement: timber and its site are the components of timber's policy`

- FROM: `### Requirement: Main's publish job publishes and follows each landing`
- TO: `### Requirement: timber.yml publishes and follows each landing`

- FROM: `### Requirement: Main's publish job is one step of timber's action`
- TO: `### Requirement: timber.yml's job is one step of timber's action`

- FROM: `### Requirement: Main's publish job installs nothing by hand`
- TO: `### Requirement: timber.yml's job installs nothing by hand`

## MODIFIED Requirements

### Requirement: timber and its site are the components of timber's policy

`.config/timber.toml` SHALL declare two components. `timber`, with the
prefix `v`, SHALL have the outputs `timber-x86_64-linux.tar.gz` and
`timber-aarch64-linux.tar.gz`, each packed as `file` and made by
`cli:dist-<system>`. `site`, with the prefix `site-v`, SHALL have the
output `site.tar.gz`, packed as `file` and made by `site:release`
(`a-site-is-a-component-that-timber-publishes-and-applies@745e48ce99fd`).
Each component's paths SHALL hold the inputs of its outputs' tasks, and
`[version]` SHALL give `breaking_always_bump_major = false`.
`root:release` SHALL fail where an output's task is no task of its
project, or where an input of a task is not among its component's paths.

#### Scenario: The tree as it lands

- **WHEN** `root:release` reads `.config/timber.toml` and the tasks of `cli` and `site`
- **THEN** it passes: each output's task is a task of its project, each of its inputs is among its component's paths, and `[version]` gives `breaking_always_bump_major = false`

#### Scenario: timber reads its own policy

- **WHEN** the policy file profile's test `timbers_own_policy_reads` reads the tree's `.config/timber.toml`
- **THEN** nothing of it is unreadable, and it declares `timber` with its two outputs and their tasks, `site` with `site.tar.gz` and `site:release`, the installations `github` of `timber` and `live` of `site`, `beta` and `stable` as given, and `[workflow] action`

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

- **WHEN** `[build.outputs."site.tar.gz"]` names `task = "site:build"`
- **THEN** `root:release` fails, naming `site.tar.gz`, `site:build` and `site:release`

### Requirement: Main's gate requires the archives, built on the pool

`main` SHALL require `#check-static` on `macos-arm64`, each
`cli:dist-<system>` on its own system, `linux-x64` or `linux-arm64`,
and `site:release` on `linux-x64`, which only the pool `forge` has
runners for. deneb's signer SHALL claim `macos-arm64` alone, so no
archive is built on deneb. A bolt's gate SHALL require none of the
archives' tasks
(`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`).

#### Scenario: The policy

- **WHEN** `root:release` reads `.config/sluice.toml`
- **THEN** `main` requires each output's task, `site:release` among them, on a system that `[pools.forge]` has a runner for and that `[signers.sessions]` does not claim, and `bolt/*` requires none of them

#### Scenario: A dist task deneb could take

- **WHEN** `[signers.sessions]` claims every system
- **THEN** `root:release` fails, naming `sessions` and `linux-x64`

#### Scenario: A bolt's gate that builds the archives

- **WHEN** `[branches."bolt/*"]` requires `cli:dist-x86_64-linux`
- **THEN** `root:release` fails, naming `bolt/*` and `cli:dist-x86_64-linux`

### Requirement: A version is accepted on the pool's verdicts of the archives

`.config/timber.toml`'s `[acceptance]` SHALL require main's provenance
of every artifact and a verdict of each output's task,
`cli:dist-<system>` and `site:release`, by the signer `forge`, the
workflow identity of `.github/workflows/sluice.yml` on `main` as
`.config/sluice.toml`'s `[signers.forge]` names it, which claims only
those verdicts. The signer `main` SHALL be the workflow identity of
`.github/workflows/timber.yml` on `main`, which claims provenance and
promotions and no verdict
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

### Requirement: timber.yml's job is one step of timber's action

The job's one step SHALL be `boomdrivedev/timber-action` with the inputs
`registry` and `drive`, at a released tag, `v<major>` or
`v<major>.<minor>.<patch>`, or at a commit by its full 40-hex hash, the
form a stuck release's fix build takes
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
`root:release` SHALL refuse each other step, naming it
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).

#### Scenario: A publish by a released action

- **WHEN** the step names `boomdrivedev/timber-action@v1` in place of the full commit hash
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

## ADDED Requirements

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

### Requirement: Main's gate builds the flake on deneb

`main` SHALL require `nix:build` on `macos-arm64`, which deneb's signer
claims and the pool `forge` has no runner for, so deneb builds the
flake's `default` package and holds its binary to the commit; no
workflow builds it.

#### Scenario: The flake in main's gate

- **WHEN** `root:release` reads `.config/sluice.toml`
- **THEN** `main` requires `nix:build`, names it no system of its own beside `macos-arm64`, and `[pools.forge]` has no runner for `macos-arm64`

#### Scenario: No build of the flake

- **WHEN** `main` requires no `nix:build`
- **THEN** `root:release` fails, naming `main` and `nix:build`
