# version-qualification Specification

## Purpose
`timber qualify`, which compares a version with the checks that a channel
requires and asks the landing for the missing ones: of which version, for
which checks, what it answers, and when it refuses.

## Requirements

### Requirement: timber qualify asks for what a version lacks

`timber qualify <version> --for <channel>` SHALL ask the landing, at the
revision that the version's record names, for each check that the channel
requires at the branch's landed head and that is missing, all in one ask.
How each check stands SHALL be judged as a move judges it
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: One passed and one missing

- **WHEN** `live` requires `shop:load-test` and `shop:accessibility` from `ci`, `ci` passed the first at the revision of `2.4.0`, and `timber qualify 2.4.0 --for live` runs
- **THEN** the landing is asked once, at that revision, for `shop:accessibility` alone

#### Scenario: A pass by a signer the policy does not name

- **WHEN** `box`, which the policy does not name for `shop:accessibility`, passed it at the revision
- **THEN** the landing is asked for `shop:accessibility`

#### Scenario: Every check passed

- **WHEN** `ci` passed both checks at the revision
- **THEN** the landing is asked for nothing, and the command exits 0

### Requirement: A failed check is not asked for

`timber qualify` SHALL never ask for a check that failed at the version's
revision, since no later pass there counts. Its answer SHALL name the
check failed, by whom, and say that the version cannot meet it. For a
named version it SHALL still ask for each missing one.

#### Scenario: One failed and one missing

- **WHEN** `ci` failed `shop:load-test` at the revision of `2.4.0`, `shop:accessibility` is missing there, and `timber qualify 2.4.0 --for live` runs
- **THEN** the landing is asked for `shop:accessibility` alone, and the answer gives `shop:load-test` failed by `ci`

#### Scenario: Failed alone

- **WHEN** the one check not passed failed
- **THEN** the landing is asked for nothing, and the command exits 0

### Requirement: --component names the component

`--component <name>` SHALL name the component whose version is meant, and
SHALL be needed only where the repository declares more than one. Where
several are declared and none is named, the command SHALL be refused
naming them. A version that the component's record does not hold, and a
channel that the policy does not list for the component, SHALL each be
absent, naming both. Nothing SHALL then be asked for.

#### Scenario: One component

- **WHEN** the repository declares no component, or `shop` alone, and `timber qualify 2.4.0 --for live` runs
- **THEN** the checks of that one component's `2.4.0` are read

#### Scenario: Several components, none named

- **WHEN** the policy declares `shop` and `site`, and `timber qualify 2.4.0 --for live` runs
- **THEN** it is refused naming `shop` and `site`, and the landing is asked for nothing

#### Scenario: Several components, one named

- **WHEN** the policy declares `shop` and `site`, and `timber qualify 2.4.0 --for live --component shop` runs
- **THEN** the checks of `shop` `2.4.0` are read

#### Scenario: A version never published

- **WHEN** `shop`'s record holds no `9.9.9`, and `timber qualify 9.9.9 --for live` runs
- **THEN** it is absent naming `shop` and `9.9.9`

#### Scenario: An undeclared channel

- **WHEN** the policy lists no channel `edge` of `shop`, and `timber qualify 2.4.0 --for edge` runs
- **THEN** it is absent naming `edge` and `shop`

### Requirement: What is due is the newest version

`timber qualify --due --for <channel>` SHALL take the version whose checks
`timber status` shows for the channel: the newest that the channel it
promotes from ever moved to, or that the component published where it
promotes from none, no bolt's version standing for one of the default
branch's. It SHALL be absent, naming the channel promoted from
or the component, where there is none.

#### Scenario: A bolt published since

- **WHEN** `live` promotes from no channel, `main` published 2.4.0-alpha.1, and `bolt/x` then published 2.5.0-bolt.x.1
- **THEN** `timber qualify --due --for live` reads the checks of 2.4.0-alpha.1

#### Scenario: The newest on beta

- **WHEN** `live` is bound to `beta`, whose chain moved to `2.3.0` and `2.4.0`, and `timber qualify --due --for live` runs
- **THEN** the checks of `2.4.0` are read, and those of `2.3.0` are not

#### Scenario: beta is empty

- **WHEN** `live` is bound to `beta`, whose chain is empty
- **THEN** it is absent naming `beta`, and the landing is asked for nothing

### Requirement: What is due asks for nothing after a failure

With `--due`, timber SHALL ask for nothing where the version has passed
every required check, or where any of them failed. Otherwise it SHALL ask
for each missing one. It SHALL exit 0 in each case, and its answer SHALL
name each check that failed.

#### Scenario: One failed and one missing

- **WHEN** `ci` failed `shop:load-test` at the newest version's revision, `shop:accessibility` is missing there, and `timber qualify --due --for live` runs
- **THEN** the landing is asked for nothing, the answer names `shop:load-test` failed by `ci`, and the command exits 0

#### Scenario: Run again after both passed

- **WHEN** `timber qualify --due --for live` runs again after both checks passed
- **THEN** the landing is asked for nothing, and the command exits 0

### Requirement: timber holds no clock for the checks

No command of timber's but `timber qualify` SHALL ask the landing for a
check, and timber SHALL start `timber qualify` itself at no time, on no
publish, on no move and by no `check_schedule`
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: A publish, a follow and a status

- **WHEN** a version that lacks a required check is published, `timber follow` runs, and status is asked
- **THEN** the landing is asked to run nothing

### Requirement: A channel that requires no check asks for nothing

Where the channel requires no check, `timber qualify` SHALL say so, SHALL
ask the landing for no result and no check, and SHALL exit 0.

#### Scenario: beta

- **WHEN** `beta` requires provenance alone, and `timber qualify 2.4.0 --for beta` runs
- **THEN** it says that `beta` requires no check of a version, and exits 0

### Requirement: A copy as last fetched asks for nothing

Where the landing answers the results as last fetched, `timber qualify`
SHALL answer unreadable naming the landing with its words, and SHALL ask
for nothing, unless the channel's own move counted every required check. A
result that cannot be read SHALL never be taken as missing (58, 59).

#### Scenario: The remote does not answer

- **WHEN** the landing answers no result of `shop:accessibility`, as last fetched, with the words `no route`
- **THEN** the command answers unreadable with `no route`, and the landing is asked for no check

### Requirement: A CI job asks for no check

In a CI job, `timber qualify` SHALL refuse where it would ask for a check,
naming each one and the revision and saying that it runs on a host. It
SHALL start nothing, and SHALL exit 1.

#### Scenario: A job of GitHub Actions

- **WHEN** `GITHUB_ACTIONS` is `true`, `shop:accessibility` is missing, and `timber qualify 2.4.0 --for live` runs
- **THEN** it is refused naming `shop:accessibility`, no `sluice` is started, and it exits 1

### Requirement: A landing that cannot run a check refuses

Where the landing has no act that runs a check when asked, or refuses the
ask, `timber qualify` SHALL refuse, naming the landing and each check,
with the landing's own words where it gave any, and SHALL exit 1.

#### Scenario: A plain branch

- **WHEN** the landing is a plain branch, `shop:accessibility` is missing, and `timber qualify 2.4.0 --for live` runs
- **THEN** it is refused naming the landing `branch` and `shop:accessibility`

#### Scenario: sluice refuses

- **WHEN** sluice refuses the ask because no task of the revision is `shop:accessibility`
- **THEN** the refusal names `shop:accessibility` and carries sluice's words

### Requirement: The answer gives each check and what the landing said

`timber qualify` SHALL print the version, the channel, the revision and
each required check in the policy's order: passed, failed or missing, and,
for one it asked for, the landing's name and what it answered, with why
one waits or failed. What the landing answers SHALL change no standing.
`--json` SHALL carry the same, `asked` on each check asked for alone (57).

#### Scenario: Running and waiting

- **WHEN** sluice answers `shop:load-test` running and `shop:accessibility` waiting because no machine may run it
- **THEN** the text gives both missing, the first `asked of sluice, running`, the second `asked of sluice, waiting` with sluice's words, and the JSON carries both states and those words

#### Scenario: sluice knows a pass that does not count

- **WHEN** `shop:accessibility` is missing because the signer that passed it expired, and sluice answers it passed
- **THEN** the check is still given as missing, beside sluice's `passed`

### Requirement: timber qualify records nothing

`timber qualify` SHALL append, publish and record nothing in the drive
store, SHALL write nothing in the bound store, and SHALL sign nothing. A
refusal of it SHALL not be recorded.

#### Scenario: An ask and a refusal

- **WHEN** one `timber qualify` asks for a check and another is refused
- **THEN** the drive store records no append and no refusal, the store records no write, and no signer signs
