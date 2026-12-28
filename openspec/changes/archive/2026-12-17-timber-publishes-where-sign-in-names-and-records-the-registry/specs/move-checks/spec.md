# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A check resolves the version's name to its index first`
- TO: `### Requirement: A check finds the version's index by its record first`

## MODIFIED Requirements

### Requirement: A check finds the version's index by its record first

The check of the policy's move on a publish, and of a person's move when
it is asked, SHALL take the version's index and store from its record
(`version-stores`) before it reads anything of the version, and SHALL
name that index in its answer (core.4). A move on reports, a signed move
recorded and an apply SHALL judge the index that the reports, the move
or the head names, in the store its record names, resolving no name
(core.50).

#### Scenario: The policy's move resolves the name first

- **WHEN** `timber follow 0.2.0` runs in a repository whose drive store records `0.2.0` at index `D` in the store `first`
- **THEN** its answer names `D`, `D` is read in `first`, and nothing of the version is read before its record

#### Scenario: A version never offered

- **WHEN** `timber promote 0.9.0 --to stable` runs for the drive `local`, its drive store holds no record of `0.9.0`, and the bound store holds no name `v0.9.0`
- **THEN** the answer is absent from the store, naming the version's tag, and nothing is asked to be signed or appended

#### Scenario: An apply judges the head's index

- **WHEN** the head of `stable`'s chain moved it to index `D`, whose record names the store `first`, and an installation on `stable` is applied
- **THEN** the apply judges `D` in `first`, and no store is asked to resolve a name

#### Scenario: A signed move judges the index it names

- **WHEN** `timber promote --signed` is given a move of `stable` to `0.2.0`'s index `D`, which a member signed, and `D`'s record names the store `first`
- **THEN** the record judges `D` in `first`, and no store is asked to resolve a name
