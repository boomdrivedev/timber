# Spec Delta

## MODIFIED Requirements

### Requirement: A report counts only through a signer the policy lets claim one

A report SHALL count toward a verdict only where its signer is listed
in the policy with `report` among the kinds it may claim (116, rule
core.7), and, where that signer names installations, only where the
installation and the component that the report's body names are among
them (`a-report-signer-that-names-installations-counts-only-for-them`).
A report signed by any other signer SHALL be kept attached and never
counted.

#### Scenario: A host the policy does not let report

- **WHEN** the host `desk`, whose `kinds` lack `report`, signs a report of `srv`
- **THEN** the report stays attached, and no policy counts it

#### Scenario: A report of an installation its signer does not name

- **WHEN** `job` names `staging` alone, and signs a report of `production`
- **THEN** the report stays attached beside its index, `production`'s newest report is read without it, and `timber verify` lists it as made by `job` and not counted

#### Scenario: The same installation of another component

- **WHEN** `job` names `web.staging` alone, and signs a report of `staging` of `api`
- **THEN** the report does not count

### Requirement: No newest report is absent or unreadable, never a guess

Where no report of the installation counts, its newest report SHALL be
absent naming the installation, saying so where the policy lets no
signer claim a report of it. Reports that cannot be read SHALL make it
unreadable naming what could not be read (58).

#### Scenario: No report yet

- **WHEN** the drive store holds no counted report of `srv`
- **THEN** its newest report is absent naming `srv`

#### Scenario: No signer counts for the installation

- **WHEN** the policy's one report signer names `staging` alone, and `production`'s newest report is read
- **THEN** it is absent naming `production`, saying the policy lets no signer claim a report of it

## ADDED Requirements

### Requirement: Each reader counts an installation's reports through its own signers

Status, apply, the policy's move and a soak SHALL each count the reports
of one installation through one set of signers: the report signers that
name it, and the report signers that name none. A signer that names only
other installations SHALL not be asked of those reports.

#### Scenario: Staging by the job, production by the Mac

- **WHEN** `job` names `staging`, `mac` names `production`, and each has signed a later report of the other's installation
- **THEN** status and apply read `staging`'s newest report from `job`'s and `production`'s from `mac`'s

#### Scenario: A channel after an installation nobody may report

- **WHEN** `eu` comes after `us`, and the one report signer names `eu` alone
- **THEN** `timber follow` holds `eu`'s channel, saying the policy lets no signer claim a report of `us`

#### Scenario: A soak started by a counted report

- **WHEN** `stable` requires a soak of `staging` by `job`, which names `staging`, and `mac`, which names `production`, signed an earlier report of `staging`
- **THEN** the soak starts at `job`'s report
