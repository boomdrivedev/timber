# Spec Delta

## MODIFIED Requirements

### Requirement: Signers are named with their verifier and their reach

Each `[signers.<name>]` table SHALL name one signer: exactly one key
other than `kinds`, `checks` and `installations` whose string value is
the text the signer's profile verifies by, `kinds` the claim kinds it
may make, `checks` the checks it may claim a verdict of, by the
landing's names (82, 116), and `installations` the installations its
reports count for. A signer is bound by no output and no ecosystem.

#### Scenario: A host key listed

- **WHEN** the file holds `[signers.laptop]` with `ssh = "ssh-ed25519 AAAA… host@laptop"` and `kinds = ["provenance"]`
- **THEN** a policy requiring provenance from `laptop` names a signer whose id is `laptop`, verified by `ssh-ed25519 AAAA… host@laptop`, who may claim provenance and no check

#### Scenario: A signer with two verifiers

- **WHEN** a `[signers.<name>]` table holds two keys besides `kinds`, `checks` and `installations`
- **THEN** the answer is unreadable, naming the file, the revision and the table

#### Scenario: A workflow identity listed

- **WHEN** the file holds `[signers.main]` with `workflow = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"` and `kinds = ["provenance", "promotion"]`
- **THEN** `beta`'s promoters name a signer whose id is `main`, verified by that identity, who may claim provenance and a promotion and no check

### Requirement: report is a kind a signer may claim

A `[signers.<name>]` table's `kinds` SHALL take `report`, letting that
signer claim reports of any installation the file declares (116), or,
where the table names `installations`, of those alone. No signer SHALL
be let claim a report by any rule of the profile's own: a file whose
`[signers]` lists no signer with `report` lets none (C.10, 116).

#### Scenario: The deployer may report

- **WHEN** `[signers.deployer]` names `kinds = ["provenance", "report"]`
- **THEN** a policy requiring a report names `deployer` as a signer that may claim one

#### Scenario: The one host and no report

- **WHEN** `[signers.laptop]` names `kinds = ["provenance"]` alone, and no other signer is named
- **THEN** `laptop` may claim provenance alone, and no promotion and no report

### Requirement: The policy for an after channel requires a report of each installation

The policy for a channel an `after` makes SHALL require, after any
claim its line adds, one report of each installation it comes after, in
the order `after` names them. Each SHALL be by the signers `[signers]`
lets claim a report of that installation (83, 116, C.10). Where none
may, that requirement SHALL name no signer, and every version SHALL be
refused naming the first such, so the channel never moves on a report
nobody may make.

#### Scenario: eu's policy

- **WHEN** `[signers.deployer]` may claim promotion and report, and `eu` names `after = ["us"]`
- **THEN** the policy for `eu` requires a report of `us` by `deployer`, and names `deployer` as its promoter

#### Scenario: Nobody may report

- **WHEN** `eu` names `after = ["us"]` and no signer's kinds hold `report`
- **THEN** the policy for `eu` requires a report of `us` by no signer, and each check of a version under it refuses the version naming that report

#### Scenario: Two installations, each with a reporter of its own

- **WHEN** `eu` names `after = ["us", "ca"]`, `[signers.job]` and `[signers.mac]` may claim a report, `job` names `installations = ["us"]` and `mac` names `installations = ["ca"]`
- **THEN** the policy for `eu` requires a report of `us` by `job` alone and a report of `ca` by `mac` alone

### Requirement: An after installation's soak time makes each of its reports a soak

An installation naming `after` MAY name `soak_time`, in a soak time's
form, and the channel it makes SHALL require, in place of a report of
each installation it comes after, a soak of each for that time, by the
signers `[signers]` lets claim a report of it
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).
`soak_time` on an installation naming no `after` SHALL be unreadable
naming the table and the key.

#### Scenario: eu soaks on us

- **WHEN** `[signers.deployer]` may claim a report, and `[installations.eu]` names `after = ["us"]` and `soak_time = "1h"`
- **THEN** the policy for `eu` requires a soak of `us` for `1h` by `deployer`

#### Scenario: A soak time with no after

- **WHEN** `[installations.site]` names `channel = "stable"` and `soak_time = "1h"`
- **THEN** the channels are unreadable naming `[installations.site]` and `soak_time`

## ADDED Requirements

### Requirement: A report signer may name the installations its reports count for

A `[signers.<name>]` table whose `kinds` hold `report` MAY name
`installations`, a list of installations the file declares, each written
`<name>` where the file declares no component and `<component>.<name>`
where it declares components
(`a-report-signer-that-names-installations-counts-only-for-them`). The
list SHALL narrow the signer's reports alone, and its other kinds SHALL
keep their reach. A signer with no list SHALL count for every
installation.

#### Scenario: The staging job

- **WHEN** the file declares the component `control-plane` with the installations `staging` and `production`, and `[signers.timber]` names a workflow, `kinds = ["provenance", "promotion", "report"]` and `installations = ["control-plane.staging"]`
- **THEN** `timber` may claim a report of `staging` and none of `production`, and may claim a provenance and a promotion as with no list

#### Scenario: A list on each form of signer

- **WHEN** four signers, listed by an SSH key, a workflow identity, a KMS key and a member's passkey, each name `kinds = ["report"]` and `installations = ["srv"]`, and the file declares `[installations.srv]` and no component
- **THEN** each is answered with its verifier as written and `srv` as the one installation its reports count for

#### Scenario: A policy of before

- **WHEN** `[signers.deployer]` names `kinds = ["report"]` and no `installations`
- **THEN** `deployer` may claim a report of every installation the file declares, and the policy is answered with no list

### Requirement: A signer's list of installations out of form is unreadable

The policy file SHALL be unreadable in every answer, naming the file,
the revision, the signer's table and `installations`, where a signer's
`installations` is no list of text, is empty, is on a signer whose
`kinds` lack `report`, or holds an entry that names no installation the
file declares, naming that entry too (58).

#### Scenario: An installation the policy does not declare

- **WHEN** `[signers.mac]` names `kinds = ["report"]` and `installations = ["prod"]`, and the file declares `[installations.production]` alone
- **THEN** the policy for acceptance, the channels and the installations are each unreadable, naming `[signers.mac]`, `installations` and `prod`

#### Scenario: An entry without its component

- **WHEN** the file declares the component `control-plane` with the installation `staging`, and a signer names `installations = ["staging"]`
- **THEN** the file is unreadable naming `staging`, and saying an entry is written `<component>.<name>`

#### Scenario: An empty list

- **WHEN** `[signers.mac]` names `kinds = ["report"]` and `installations = []`
- **THEN** the file is unreadable naming `[signers.mac]` and `installations`

#### Scenario: A list on a signer that may not report

- **WHEN** `[signers.ci]` names `kinds = ["provenance"]` and `installations = ["srv"]`
- **THEN** the file is unreadable naming `[signers.ci]` and `installations`, and saying the list narrows reports alone

### Requirement: A soak names only signers that count for its installation

Where a soak in a `require` names a signer whose `installations` lack the
soak's installation, the channel's policy SHALL be unreadable naming the
table, the signer and the installation
(`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`).

#### Scenario: A soak of staging by production's signer

- **WHEN** `[signers.mac]` names `kinds = ["report"]` and `installations = ["production"]`, and `[channels.stable]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["mac"] }`
- **THEN** the policy for `stable` is unreadable naming `[channels.stable]`, `mac` and `staging`

#### Scenario: A soak of staging by staging's signer

- **WHEN** `[signers.job]` names `kinds = ["report"]` and `installations = ["staging"]`, and `[channels.stable]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["job"] }`
- **THEN** the policy for `stable` requires a soak of `staging` for `48h` by `job`
