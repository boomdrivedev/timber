# Spec Delta

## MODIFIED Requirements

### Requirement: Verify checks a proof with what it is given alone

`timber verify --proof <file>` SHALL take `--policy channel:<name>`,
`--repository` and `--component`, and SHALL not start without each of them, nor
without one of `--from` and `--first`. It SHALL take one of `--policy-file` and
`--signer`, never both, and SHALL check nothing without one. It MAY take `--file`,
any number of times, `--branch` and `--json`. It SHALL take no version, `--export`, `--trust` or `--drive`, and SHALL read no bindings file.

#### Scenario: No repository

- **WHEN** `timber verify --proof <file>` is run with no `--repository`
- **THEN** it exits 2 naming `--repository`, and the file is not read

#### Scenario: Neither a move nor a first

- **WHEN** it is run with neither `--from` nor `--first`
- **THEN** it exits 2, its words name both, and no file is read

#### Scenario: An audience that is no channel

- **WHEN** it is run with `--policy acceptance`, or with no `--policy`
- **THEN** it exits 2, saying that a proof is checked for a channel

#### Scenario: A repository that is no address

- **WHEN** it is run with `--repository acme/shop`
- **THEN** it exits 2, showing the form `https://<host>/<path>`

#### Scenario: Another way to write the address

- **WHEN** it is run with `--repository https://github.com/acme/shop.git`
- **THEN** it answers as for `https://github.com/acme/shop`

#### Scenario: Two ways to say whom to trust

- **WHEN** it is run with `--policy-file` and `--signer`
- **THEN** it exits 2 naming both, and no file is read

#### Scenario: A file with no proof

- **WHEN** `timber verify 1.2.0 --file web.tar.gz` is run
- **THEN** it exits 2 naming `--proof`

### Requirement: Verify of a proof exits 0 exactly where its last move counts

`timber verify --proof` SHALL exit 0 exactly where the last move counts and each
file given matches. It SHALL exit 1 where the proof, its last move or a file given
is refused or that move is not checked, 2 where nobody to trust is given, 3 where
the proof, the policy file, the signer's file or a file given cannot be read, and 4
where one of them is absent (58).

#### Scenario: A soak that no file shows

- **WHEN** everything but a soak counts
- **THEN** it exits 1, and its text names the soak as not checked

#### Scenario: A file that is no proof

- **WHEN** the file is no JSON
- **THEN** it exits 3 naming the file

#### Scenario: A changed file beside a move that counts

- **WHEN** the last move counts, and a file given has other bytes than the version's
- **THEN** it exits 1

### Requirement: Verify of a proof says each answer apart

The text SHALL have a line for the index, each file, each file given, the last move's digest, each claim, each move, each record of an unknown type and each thing
not checked. In the JSON, `counts`, `refused` and `not_checked` SHALL be three
values of `answer`, so no reader takes one for another (57). Each file given SHALL
stand in `given`, with `matches` or `refused` as its `answer`, and `holds` SHALL be
true exactly where the exit is 0.

#### Scenario: Three answers in the JSON

- **WHEN** one claim counts, one is refused and one asks what no file can show
- **THEN** `--json` gives the three `answer` values `counts`, `refused` and `not_checked`, with the reason beside each of the last two

#### Scenario: A wrong file in the JSON

- **WHEN** the last move counts and one of two files given is refused
- **THEN** `last.answer` is `counts`, `given` holds `matches` for the one and `refused` with its reason for the other, and `holds` is false
