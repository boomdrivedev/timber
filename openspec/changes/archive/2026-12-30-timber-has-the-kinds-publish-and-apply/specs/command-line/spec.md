# Spec Delta

## ADDED Requirements

### Requirement: Publish and apply read their arguments from a file

`timber publish --params <file>` and `timber apply --params <file>` SHALL read
their arguments from the file, one JSON object of strings with each of these
keys: `drive` and `branch` for a publish; `drive`, `component`, `installation`
and `start` for an apply. The command SHALL then do what it does with the same
arguments typed (`a-launch-carries-parameters-that-flume-never-reads`).

#### Scenario: A publish from a file

- **WHEN** `timber publish --params p.json --json` runs, and the file holds `{"drive": "d1", "branch": "main"}`
- **THEN** it publishes the newest merged commit of `main` and makes the policy's moves, as `timber publish --drive d1 --branch main --json` does

#### Scenario: An apply from a file

- **WHEN** `timber apply --params p.json` runs, and the file names the drive `d1`, the component `site`, the installation `live` and a start
- **THEN** it puts live what `timber apply live --component site --drive d1` would

### Requirement: A params file's drive is a named drive

The file's `drive` SHALL count as one that `--drive` names, before `TIMBER_DRIVE`
and the drive that keeps the repository
(`timber-takes-the-named-drive-else-its-repositorys-else-the-default`). The line on
standard error that says which drive the command takes SHALL say that the file of
`--params` names it.

#### Scenario: Another drive in the environment

- **WHEN** the file names the drive `d1`, and `TIMBER_DRIVE` names another
- **THEN** the command reads and records in the store `timber_d1`, and its answer's `drive` is `d1`

#### Scenario: Another drive that keeps the repository

- **WHEN** the drive `d1` keeps the repository, and the file of `timber publish --params p.json --json` names the drive `d2`
- **THEN** the command records in the store `timber_d2` alone, its answer's `drive` is `d2`, and standard error says that the file of `--params` names `d2`

### Requirement: An apply gives back the start that its file names

`timber apply --params` SHALL give the file's `start` in its answer: a line of its
text, and the member `start` with `--json`, whether it applied, had nothing to do
or was refused. An apply with no file SHALL give none.

#### Scenario: The start in the answer

- **WHEN** `timber apply --params p.json --json` runs with the start `019b2f1e`, once with a version to put live and once with none
- **THEN** each answer's `start` is `019b2f1e`

### Requirement: A params file outside its form is unreadable

Where the file can't be read, is no JSON object, lacks a key of the command, holds
another key, or gives a key a value that is no string or is empty, the command
SHALL answer unreadable, naming the file and each such key, and no value. It SHALL
do so before it opens a store, asks a target or signs, and with `--json` in the one form of an
error.

#### Scenario: A key that the command does not take

- **WHEN** `timber publish --params p.json` runs with a file that has each key of a publish and `revision`
- **THEN** it exits 3 naming `revision` and the keys that a publish takes, and nothing is published or recorded

#### Scenario: A missing key

- **WHEN** `timber apply --params p.json --json` runs with a file that has no `start` and no `drive`
- **THEN** it exits 3 with one JSON document whose error names the file, `drive` and `start`, and nothing is applied

#### Scenario: Each other wrong file

- **WHEN** the file is missing, holds `[]`, or gives `branch` the value `1` or `""`
- **THEN** `timber publish --params` exits 3 each time, naming the file, and `branch` for the last two

### Requirement: A params file stands alone

`--params` beside a revision, an installation, `--branch`, `--component` or
`--drive` SHALL be arguments that timber can't read, so no argument has two
sources. `--json`, and `--yes` for an apply, SHALL be taken beside it, since they
say how the command answers and not what it does.

#### Scenario: An argument typed beside the file

- **WHEN** `timber apply live --params p.json` runs, and then `timber publish --branch bolt/x --params p.json`
- **THEN** each exits 2 naming `--params` and the other argument, and the file is not read

#### Scenario: Yes and JSON beside the file

- **WHEN** `timber apply --yes --json --params p.json` runs with a file of an apply's keys
- **THEN** it puts the version live and prints one JSON document
