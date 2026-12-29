# command-line Delta

## ADDED Requirements

### Requirement: Verify checks a proof with what it is given alone

`timber verify --proof <file>` SHALL take `--policy-file`, `--policy
channel:<name>`, `--repository` and `--component`, and SHALL not start without
each of them. It MAY take `--from`, `--branch` and `--json`. It SHALL take no
version, `--export`, `--trust` or `--drive`, and SHALL read no bindings file.

#### Scenario: No repository

- **WHEN** `timber verify --proof <file>` is run with no `--repository`
- **THEN** it exits 2 naming `--repository`, and the file is not read

#### Scenario: An audience that is no channel

- **WHEN** it is run with `--policy acceptance`, or with no `--policy`
- **THEN** it exits 2, saying that a proof is checked for a channel

#### Scenario: A repository that is no address

- **WHEN** it is run with `--repository acme/shop`
- **THEN** it exits 2, showing the form `https://<host>/<path>`

#### Scenario: Another way to write the address

- **WHEN** it is run with `--repository https://github.com/acme/shop.git`
- **THEN** it answers as for `https://github.com/acme/shop`

### Requirement: Verify of a proof exits 0 only where all of it counts

`timber verify --proof` SHALL exit 0 where the last move counts and nothing is
not checked, 1 where a check is refused or a claim or the last move is not
checked, 3 where the proof or the policy file cannot be read, and 4 where
either is absent (58).

#### Scenario: A soak that no file shows

- **WHEN** everything but a soak counts
- **THEN** it exits 1, and its text names the soak as not checked

#### Scenario: A file that is no proof

- **WHEN** the file is no JSON
- **THEN** it exits 3 naming the file

### Requirement: Verify of a proof says each answer apart

The text SHALL have a line for the index, each claim, each move and each thing
not checked. In the JSON, `counts`, `refused` and `not_checked` SHALL be three
values of `answer`, so no reader takes one for another (57).

#### Scenario: Three answers in the JSON

- **WHEN** one claim counts, one is refused and one names no repository
- **THEN** `--json` gives the three `answer` values `counts`, `refused` and `not_checked`, with the reason beside each of the last two
