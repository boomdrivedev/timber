# tools-layer Specification

## Purpose
The gate's layer for tests that run against real tools rather than the
fakes, and the pinned tools that layer runs, so a profile proven against
the real thing is proven on every landing.

## Requirements

### Requirement: The gate runs the tools layer

The repository SHALL have a `check-tools` layer, the binary tier: each
crate's `end_to_end` program, behind its `tools` feature, run but for
its `live` module by a moon task of its project tagged `check-tools`
(core.25). Main's gate SHALL require the layer beside `check-fast` for
each candidate it lands, and a bolt's gate SHALL require `check-fast`
alone
(a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier).

#### Scenario: A landing to a bolt

- **WHEN** a unit is submitted to a bolt
- **THEN** the gate runs every task tagged `check-fast`, and no task tagged `check-tools`, `check-ecr` or `check-kms`

#### Scenario: A landing to main

- **WHEN** a candidate is submitted to `main`
- **THEN** the gate runs every task tagged `check-fast` and every task tagged `check-tools`, and no task tagged `check-ecr` or `check-kms`

#### Scenario: The fast layer alone

- **WHEN** `moon run ':#check-fast'` runs
- **THEN** no test of an `end_to_end` program runs, no test that needs moon or sluice to run a scratch repository, npm, or a registry, runs, and nothing reaches AWS

#### Scenario: The registry store in the layer

- **WHEN** `moon run ':#check-tools'` runs
- **THEN** the registry store's tests run against a zot and a reference distribution each started for the test, and nothing reaches ECR or KMS

#### Scenario: npm in the layer

- **WHEN** `moon run ':#check-tools'` runs
- **THEN** the npm projection's pack scenarios and its `npm install` against a served layout, a first install with no lockfile among them, run with the npm the tree pins, under a home and an npm configuration of the test's own, and no registry but the served layout is asked for a family package

#### Scenario: The ECR check outside the gate

- **WHEN** `moon run ':#check-ecr'` runs on a host whose `devenv.local.nix` names an ECR repository, with a live session for it
- **THEN** the registry store's group runs against that ECR repository, in a task of its own

#### Scenario: The KMS check outside the gate

- **WHEN** `moon run ':#check-kms'` runs on a host whose `devenv.local.nix` names a KMS key and a second key, with a live session for their account
- **THEN** the key service signer's group runs against those keys, in a task of its own

#### Scenario: The KMS check on a host that names no key

- **WHEN** `moon run ':#check-kms'` runs on a host whose `devenv.local.nix` names no KMS key
- **THEN** it fails, naming the setting to set, and passes nothing it did not run

### Requirement: The tools are the tree's pins

moon, sluice, OpenSSH, zot, the reference distribution, ECR's credential
helper, and Node.js with its npm SHALL be the versions the tree pins, on
every host that runs the layer: moon by `.prototools`, sluice and zot
each by its release binary's version and per-system hash in
`devenv.nix`, and the others by `devenv.lock` (core.26). The ECR
repository the ECR check pushes to, and the KMS keys the KMS check signs
with, SHALL be the host's, named in its `devenv.local.nix`.

#### Scenario: sluice in the shell

- **WHEN** `devenv shell -- sluice --version` runs on a host whose system sluice releases a binary for
- **THEN** it prints the version `devenv.nix` pins

#### Scenario: zot in the shell

- **WHEN** the registry store's tests start a zot
- **THEN** they run the binary `devenv.nix` names by its store path, never one found on `PATH`

#### Scenario: npm in the shell

- **WHEN** `devenv shell -- npm --version` runs
- **THEN** it prints the version of the npm `devenv.lock`'s Node.js carries

#### Scenario: The KMS keys are the host's

- **WHEN** the KMS check runs
- **THEN** it signs with the key `env.TIMBER_TOOLS_KMS_KEY` names and uses the key `env.TIMBER_TOOLS_KMS_STRANGER` names as the stranger, both from the host's `devenv.local.nix`, and with no other key

### Requirement: A check that needs a person's sign-in runs outside the gate

A check that needs a credential a person signs in for, as the runs
against ECR, against GitHub's registry and against a KMS key do, SHALL
run outside the gate, under a tag of its own, by hand with a live
session or by a job that holds an identity of its own (core.38).

#### Scenario: The gate runs no check that needs a sign-in

- **WHEN** the gate runs for a landing to `main`
- **THEN** no task that needs a credential a person signs in for runs, and each such task runs only when its own tag, `check-ecr`, `check-ghcr` or `check-kms`, is asked

### Requirement: The GHCR check's repository and credential are the host's

The repository of GitHub's registry the GHCR check pushes to SHALL be
the host's, named as `env.TIMBER_TOOLS_GHCR` in its `devenv.local.nix`,
and its credential SHALL be the one the host's Docker configuration
gives for `ghcr.io`, reached at use. No file of the tree SHALL name
either (64, core.21).

#### Scenario: The GHCR check's repository

- **WHEN** the GHCR check runs
- **THEN** it writes under the repository `env.TIMBER_TOOLS_GHCR` names and nowhere else, with the credential the host's Docker configuration gives for `ghcr.io`, and no file the tree tracks names either
