## RENAMED Requirements

- FROM: `### Requirement: The gate runs the tools layer`
- TO: `### Requirement: The tools layer runs by hand`

## MODIFIED Requirements

### Requirement: The tools layer runs by hand

The repository SHALL have a `check-tools` layer: the tests of the
profiles that need moon, sluice, OpenSSH, npm or a registry the test
starts itself, each run by a moon task of its project tagged
`check-tools`, one task per check (core.25). Agents and people SHALL run
the layer by hand, with `moon run ':#check-tools'`, and no branch's gate
SHALL require it. A test that needs only git SHALL stay in
`check-fast`.

#### Scenario: A landing to a bolt

- **WHEN** a unit is submitted to a bolt
- **THEN** the gate runs only the tasks tagged `check-static` that the unit affects, and no task tagged `check-tools`, `check-ecr` or `check-kms`

#### Scenario: The fast layer alone

- **WHEN** `moon run ':#check-fast'` runs
- **THEN** no test that needs moon or sluice to run a scratch repository, npm, or a registry, runs, and nothing reaches AWS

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
