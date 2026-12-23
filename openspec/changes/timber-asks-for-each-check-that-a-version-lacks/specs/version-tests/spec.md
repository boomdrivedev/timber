# Spec Delta

## Purpose

`timber test`, which asks the landing for the checks that a channel
requires of a version and that the version lacks: of which version, for
which checks, what it answers, and when it refuses.

## ADDED Requirements

### Requirement: timber test asks for what a version lacks

`timber test <component>@<version> --for <channel>` SHALL ask the landing,
at the revision that the version's record names, for each check that the
channel requires at the branch's landed head and that has not passed, all
in one ask. What has passed SHALL be judged as a move judges it
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: One passed and one missing

- **WHEN** `stable` requires `cli:test-tools` and `cli:test-e2e` from `forge`, `forge` passed the first at the revision of `cli` `0.42.0`, and `timber test cli@0.42.0 --for stable` runs
- **THEN** the landing is asked once, at that revision, for `cli:test-e2e` alone

#### Scenario: A pass by a signer the policy does not name

- **WHEN** `box`, which the policy does not name for `cli:test-e2e`, passed it at the revision
- **THEN** the landing is asked for `cli:test-e2e`

#### Scenario: A failed check of a named version

- **WHEN** `forge` failed `cli:test-e2e` at the revision, and the version is named
- **THEN** the landing is asked for it, and the answer still gives it failed by `forge`

#### Scenario: Every check passed

- **WHEN** `forge` passed both checks at the revision
- **THEN** the landing is asked for nothing, and the command exits 0

### Requirement: The version is named with its component

The version SHALL be named as `<component>@<version>`, or alone where the
repository declares one component. Named alone where several are declared,
it SHALL be refused naming them. A version that the component's record
does not hold, and a channel that the policy does not list for the
component, SHALL each be absent, naming both. Nothing SHALL then be asked
for.

#### Scenario: One component

- **WHEN** the repository declares no component, and `timber test 0.42.0 --for stable` runs
- **THEN** the checks of the repository's own `0.42.0` are read

#### Scenario: Several components, none named

- **WHEN** the policy declares `cli` and `site`, and `timber test 0.42.0 --for stable` runs
- **THEN** it is refused naming `cli` and `site`, and the landing is asked for nothing

#### Scenario: A version never published

- **WHEN** `cli`'s record holds no `9.9.9`, and `timber test cli@9.9.9 --for stable` runs
- **THEN** it is absent naming `cli` and `9.9.9`

#### Scenario: An undeclared channel

- **WHEN** the policy lists no channel `edge` of `cli`, and `timber test cli@0.42.0 --for edge` runs
- **THEN** it is absent naming `edge` and `cli`

### Requirement: What is due is the newest version

`timber test --due --for <channel>` SHALL take the version whose checks
`timber status` shows for the channel: the newest that the channel it
follows ever moved to, or that the component published where it follows
none. It SHALL be absent, naming the channel followed or the component,
where there is none. `--component` SHALL name the component, and is needed
where several are declared.

#### Scenario: The newest on beta

- **WHEN** `stable` follows `beta`, whose chain moved to `0.41.0` and `0.42.0`, and `timber test --due --for stable` runs
- **THEN** the checks of `0.42.0` are read, and those of `0.41.0` are not

#### Scenario: beta is empty

- **WHEN** `stable` follows `beta`, whose chain is empty
- **THEN** it is absent naming `beta`, and the landing is asked for nothing

### Requirement: What is due asks for nothing after a failure

With `--due`, timber SHALL ask for nothing where the version has passed
every required check, or where any of them failed. Otherwise it SHALL ask
for each missing one. It SHALL exit 0 in each case, and its answer SHALL
name each check that failed.

#### Scenario: One failed and one missing

- **WHEN** `forge` failed `cli:test-tools` at the newest version's revision, `cli:test-e2e` is missing there, and `timber test --due --for stable` runs
- **THEN** the landing is asked for nothing, the answer names `cli:test-tools` failed by `forge`, and the command exits 0

#### Scenario: The next night

- **WHEN** `timber test --due --for stable` runs again after both checks passed
- **THEN** the landing is asked for nothing, and the command exits 0

### Requirement: timber holds no clock for the checks

No command of timber's but `timber test` SHALL ask the landing for a
check, and timber SHALL start `timber test` itself at no time, on no
publish and on no move
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: A publish, a follow and a status

- **WHEN** a version that lacks a required check is published, `timber follow` runs, and status is asked
- **THEN** the landing is asked to run nothing

### Requirement: A channel that requires no check asks for nothing

Where the channel requires no check, `timber test` SHALL say so, SHALL ask
the landing for no result and no check, and SHALL exit 0.

#### Scenario: beta

- **WHEN** `beta` requires provenance alone, and `timber test cli@0.42.0 --for beta` runs
- **THEN** it says that `beta` requires no check of a version, and exits 0

### Requirement: A copy as last fetched asks for nothing

Where the landing answers the results as last fetched, `timber test` SHALL
answer unreadable naming the landing with its words, and SHALL ask for
nothing, unless the channel's own move counted every required check. A
result that cannot be read SHALL never be taken as missing (58, 59).

#### Scenario: The remote does not answer

- **WHEN** the landing answers no result of `cli:test-e2e`, as last fetched, with the words `no route`
- **THEN** the command answers unreadable with `no route`, and the landing is asked for no check

### Requirement: A CI job asks for no check

In a CI job, `timber test` SHALL refuse where it would ask for a check,
naming each one and the revision and saying that it runs on a host. It
SHALL start nothing, and SHALL exit 1.

#### Scenario: A job of GitHub Actions

- **WHEN** `GITHUB_ACTIONS` is `true`, `cli:test-e2e` is missing, and `timber test cli@0.42.0 --for stable` runs
- **THEN** it is refused naming `cli:test-e2e`, no `sluice` is started, and it exits 1

### Requirement: A landing that cannot run a check refuses

Where the landing has no act that runs a check when asked, or refuses the
ask, `timber test` SHALL refuse, naming the landing and each check, with
the landing's own words where it gave any, and SHALL exit 1.

#### Scenario: A plain branch

- **WHEN** the landing is a plain branch, `cli:test-e2e` is missing, and `timber test cli@0.42.0 --for stable` runs
- **THEN** it is refused naming the landing `branch` and `cli:test-e2e`

#### Scenario: sluice refuses

- **WHEN** sluice refuses the ask because no task of the revision is `cli:test-e2e`
- **THEN** the refusal names `cli:test-e2e` and carries sluice's words

### Requirement: The answer gives each check and what the landing said

`timber test` SHALL print the version, the channel, the revision and each
required check in the policy's order: its standing, and, for one it asked
for, the landing's name and what it answered, with why one waits or
failed. What the landing answers SHALL change no standing. `--json` SHALL
carry the same, `asked` on each check asked for alone (57).

#### Scenario: Running and waiting

- **WHEN** sluice answers `cli:test-tools` running and `cli:test-e2e` waiting because no machine may run it
- **THEN** the text gives both missing, the first `asked of sluice, running`, the second `asked of sluice, waiting` with sluice's words, and the JSON carries both states and those words

#### Scenario: sluice knows a pass that does not count

- **WHEN** `cli:test-e2e` is missing because the signer that passed it expired, and sluice answers it passed
- **THEN** the check is still given as missing, beside sluice's `passed`

### Requirement: timber test records nothing

`timber test` SHALL append, publish and record nothing in the drive store,
SHALL write nothing in the bound store, and SHALL sign nothing. A refusal
of it SHALL not be recorded.

#### Scenario: An ask and a refusal

- **WHEN** one `timber test` asks for a check and another is refused
- **THEN** the drive store records no append and no refusal, the store records no write, and no signer signs
