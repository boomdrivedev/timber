# Spec Delta

## MODIFIED Requirements

### Requirement: Apply reads the notes and the assets by digest

apply SHALL read the version's index, its notes and each named output's
file artifact by digest in the store that the version's record names,
which the core hands it with the version (`version-stores`), checking
each against its digest, before `gh` runs (42, 134, rules core.4, core.5). An index
naming no notes, notes that are not UTF-8, and a named output with no
file artifact SHALL each be refused naming the version and what it
lacks.

#### Scenario: A version published before notes

- **WHEN** the version's index names no artifact of the ecosystem `notes`
- **THEN** apply is refused naming the version and its notes, and `gh` is not run

#### Scenario: An asset the version does not carry

- **WHEN** the table names `assets = ["flume-x86_64-linux.tar.gz"]` and the index names no `file` artifact of that output
- **THEN** apply is refused naming the output and the version, and `gh` is not run

#### Scenario: A version in the store its record names

- **WHEN** the core hands apply `0.31.0` at index `A` with the store `first`, and the target was bound beside the store `second`
- **THEN** the index, the notes and each asset are read in `first`, and `second` is asked nothing

### Requirement: current is the version of the release GitHub marks latest

current SHALL read the release GitHub marks latest in the repository and
SHALL answer the index that the record of the installation's
component's version of its tag names, read in the store that the
record names (`version-stores`) (89, rule core.4).

#### Scenario: After a converged apply

- **WHEN** GitHub marks `v0.31.0`'s release latest and the drive store records the component's version `v0.31.0` at the index `A`
- **THEN** current answers `A`

### Requirement: current is unread where no release names a version

current SHALL answer unread with the reason, never a digest, where
GitHub marks no release latest, naming the repository, and where the
latest release's tag names no version of the component that the drive
store records or, where `version-stores` reads it there, the bound store
holds, naming the tag (119).

#### Scenario: A repository with no release

- **WHEN** GitHub answers `gh: Not Found (HTTP 404)` for the latest release
- **THEN** current is unread naming the repository, and is no digest

#### Scenario: A release made by hand

- **WHEN** the latest release's tag is `nightly`, which names no version of the component that the drive store records or the store holds
- **THEN** current is unread naming `nightly`, and is no digest

