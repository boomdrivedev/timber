# Spec Delta

## ADDED Requirements

### Requirement: Status shows each required check of the newest version

Status SHALL answer, with each channel whose policy requires a check, the
newest version that the channel can take, its revision and each required
check, in the policy's order, as passed, failed or missing, a passed or
failed one naming who made the result, as the check of a move judges it.
A channel that requires no check SHALL carry no such part.

#### Scenario: One of each

- **WHEN** `stable` requires `cli:test-tools`, `cli:test-e2e` and `cli:test-perf` from `forge`, and at the revision of the newest version of `beta` `forge` passed the first, failed the third and recorded nothing of the second
- **THEN** status answers `stable` with that version, `cli:test-tools` passed by `forge`, `cli:test-e2e` missing and `cli:test-perf` failed by `forge`

#### Scenario: beta requires none

- **WHEN** `beta`'s policy requires no check
- **THEN** status answers `beta` with no checks, and asks the landing for no result on its account

### Requirement: The newest version is of the channel followed

The version whose checks status shows SHALL be the newest, by semantic
version, that the chain of the channel it is bound to moved to; for a
channel bound to none, the newest that its component's record holds as
published. Its revision SHALL be the one its record names. Where there is
none, the checks SHALL be answered absent naming the channel followed or
the component.

#### Scenario: beta moved back

- **WHEN** `beta`'s chain moved to `1.4.2`, `1.4.3` and back to `1.4.2`, and `stable` is bound to `beta`
- **THEN** status shows the checks of `1.4.3` for `stable`

#### Scenario: beta holds no version

- **WHEN** `stable` is bound to `beta`, whose chain is empty
- **THEN** `stable`'s checks are absent naming `beta`

### Requirement: A channel's checks are an answer of their own

A part of a channel's checks that cannot be read SHALL be the checks'
answer with its source's words, and the channel's chain, its notes and
every other part SHALL answer as before, with exit 0. Results that the
landing answers as last fetched SHALL be shown with the time they were
fetched and the landing's words (58, 59).

#### Scenario: The landing's results unreadable

- **WHEN** the landing answers the results at the version's revision unreadable with the words `no route`
- **THEN** `stable`'s checks are unreadable with `no route`, its chain is shown as before, and `timber status` exits 0

#### Scenario: The landing as last fetched

- **WHEN** the landing answers a pass of `cli:test-tools` as last fetched
- **THEN** `stable` shows it passed, with the time of the fetch and the landing's words

### Requirement: A channel's checks print under its line

`timber status` SHALL print under the channel's line the version whose
checks it shows and one line for each required check, with its standing
and its signer; `--json` SHALL carry them with the channel as `checks`,
and no `checks` for a channel that requires none (57).

#### Scenario: As text and as JSON

- **WHEN** `timber status` is asked as text and with `--json`, and `stable` requires `cli:test-tools`, passed by `forge`, and `cli:test-e2e`, missing, of `0.42.0`
- **THEN** the text prints under `stable`'s line `0.42.0`, `cli:test-tools` passed by `forge` and `cli:test-e2e` missing, the JSON's `checks` carries the same, and `beta` prints and carries none
