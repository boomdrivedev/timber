# Spec Delta

## ADDED Requirements

### Requirement: Status gives the command for a missing check

Where a required check is missing, status SHALL answer with the channel's
checks the command that asks for it, `timber test <component>@<version>
--for <channel>`, the version alone for the one component of a repository
that declares none. Where none is missing, it SHALL answer no command.

#### Scenario: A declared component

- **WHEN** `stable` of `cli` requires `cli:test-e2e`, which is missing of `0.42.0`
- **THEN** its checks carry `timber test cli@0.42.0 --for stable`

#### Scenario: Failed alone

- **WHEN** each check not passed has failed
- **THEN** the checks carry no command

### Requirement: Status shows a check as passed, failed or missing alone

Status SHALL show a required check as passed, failed or missing. It SHALL
not say that a check runs or waits, and SHALL ask the landing to run none.

#### Scenario: A check that was asked for

- **WHEN** `timber test` asked for `cli:test-e2e`, which now runs, and status is asked
- **THEN** it shows `cli:test-e2e` missing with the command, says nothing of a run, and the landing is asked for its results alone

## MODIFIED Requirements

### Requirement: A channel's checks print under its line

`timber status` SHALL print under the channel's line the version whose
checks it shows and one line for each required check, with its standing
and its signer, and at the end of a missing one's line the command that
asks for it; `--json` SHALL carry them with the channel as `checks`, the
command as `ask`, and no `checks` for a channel that requires none (57).

#### Scenario: As text and as JSON

- **WHEN** `timber status` is asked as text and with `--json`, and `stable` requires `cli:test-tools`, passed by `forge`, and `cli:test-e2e`, missing, of `0.42.0`
- **THEN** the text prints under `stable`'s line `0.42.0`, `cli:test-tools` passed by `forge` and `cli:test-e2e` missing with `timber test cli@0.42.0 --for stable`, the JSON's `checks` carries the same, and `beta` prints and carries none
