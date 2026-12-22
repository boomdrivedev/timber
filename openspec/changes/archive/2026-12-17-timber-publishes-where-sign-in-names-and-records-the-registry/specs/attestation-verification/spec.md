# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Verify resolves the version to its index first`
- TO: `### Requirement: Verify finds the version's index by its record first`

## MODIFIED Requirements

### Requirement: Verify finds the version's index by its record first

Verify SHALL take a version's index's digest from its record, and read
the index and the artifacts it names in the store that the record names,
or where `version-stores` reads a version with no record, and SHALL name
that digest in its answer (3, core.4). A version neither recorded nor
named in the store SHALL be answered absent naming its name.

#### Scenario: A published version

- **WHEN** a published version is verified by its version
- **THEN** the answer names the index's digest that the version's record names, and every artifact digest the index names

#### Scenario: A version never published

- **WHEN** a version that the drive store does not record, and whose name the store does not hold, is verified
- **THEN** the answer is absent naming the version's name, never refused

