## MODIFIED Requirements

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
