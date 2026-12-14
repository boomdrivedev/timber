## ADDED Requirements

### Requirement: Each version status shows names each installation that runs it

Status SHALL answer, with each version of its published part, each
installation of the version's component whose newest counted report, as
the installations part answers what it runs, names the version's index,
in the installations part's order, each with the time its target says it
converged and the apply's moment that report names (43, 91, 98,
`a-follow-carries-where-the-publisher-runs-each-version`).

#### Scenario: One version on two installations

- **WHEN** `production` and `staging` each last reported `0.4.0`'s index, by a signer whose kinds hold `report`, and `0.3.0` was published before it
- **THEN** status's `0.4.0` names `production` and `staging`, each with the converged time and the apply's moment its report names, and `0.3.0` names none

#### Scenario: A version rolled back to

- **WHEN** `srv` reported `0.4.0` from an apply at 10:00 and `0.3.0` from one at 11:00
- **THEN** `0.3.0` names `srv` with the converged time of the report of 11:00, and `0.4.0` names none

### Requirement: Where a version runs is read as the installations part reads it

A version SHALL name only installations whose newest counted report the
installations part answers, so an installation whose report is absent
or unreadable SHALL be in no version's list and SHALL show its own
answer in the installations part. Where the installations part is not
answered, each version SHALL carry that answer in place of its list, and
status SHALL reach no target or signer for it (60).

#### Scenario: An installation whose report cannot be read

- **WHEN** `production` last reported `0.4.0`'s index, and `staging`'s reports are faulted unreadable
- **THEN** `0.4.0` names `production` alone, and the installations part shows `staging` unreadable with the store's words

#### Scenario: A head not landed

- **WHEN** the local branch's head is a revision the landing has not landed, and `0.4.0` was published
- **THEN** `0.4.0` is answered with its entry and notes, and where it runs carries the installations part's refusal naming the branch and the revision

### Requirement: Where each version runs on the command line

`timber status` SHALL print, beneath each published version's line and
above its notes, one line for each installation that runs it, as
`runs on` then the installation's name, then `since` and the time its
target says it converged, and nothing for a version that runs nowhere or
whose list is not answered; `--json` SHALL carry each version's `runs`
in the one answer form, a list of `installation`, `converged_at` and
`at` (57).

#### Scenario: A version on two installations, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json` while `production` and `staging` run `0.4.0`, converged at `2026-12-05T14:02:11Z` and `2026-12-04T09:00:00Z`
- **THEN** the text prints `runs on production since 2026-12-05T14:02:11Z` and `runs on staging since 2026-12-04T09:00:00Z` beneath `0.4.0`'s line, and the JSON carries `0.4.0`'s `runs` as `ok` with both, value for value
