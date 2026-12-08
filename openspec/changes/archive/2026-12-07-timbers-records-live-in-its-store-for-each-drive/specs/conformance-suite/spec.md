## ADDED Requirements

### Requirement: The keeper's group holds the records

The keeper's group SHALL hold a keeper to its records: a publish, a
report and a refusal each answered held and read back as given, a
record given twice held once, the publishes of one component answered
apart from another's, and an environment's reports answered with their
indexes and envelopes as signed.

#### Scenario: A report recorded and read back

- **WHEN** a report of `srv` is recorded, then recorded again, and the reports of `srv` are asked
- **THEN** one report is answered, with its index and its envelope byte for byte

#### Scenario: Publishes of two components

- **WHEN** a publish of `lib` and one of `web` are recorded, and the publishes of `web` are asked
- **THEN** the publish of `web` is answered alone

### Requirement: timber's store for a drive runs the keeper's group

The keeper's group SHALL run over timber's store for a drive, opened
with no backend in a temporary state folder, and every scenario SHALL
pass; its scenarios of a keeper that cannot be reached SHALL run over a
synced drive's store whose sync fails before any connection is made, its
account's key store keeping no key, so the store answers as last read
with the key store's words.

#### Scenario: The drive store's group

- **WHEN** the keeper's group runs over the store `timber_local` in a temporary state folder
- **THEN** every scenario passes, each of a keeper that cannot be reached answered not applicable

#### Scenario: A keeper that cannot be reached

- **WHEN** the keeper's group's scenarios of a keeper that cannot be reached run over the store `timber_d1`, attached through a `host.toml` whose account keeps no key
- **THEN** each passes, a chain read before answered as last read with the words of the store's sync
