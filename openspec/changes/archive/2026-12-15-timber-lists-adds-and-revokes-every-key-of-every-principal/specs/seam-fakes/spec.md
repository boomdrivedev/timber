## ADDED Requirements

### Requirement: The fake ledger takes an entry a test writes as held

The fake of the trust domain's ledger SHALL take an entry that a test
writes at the head with no check, as a host's copy holds an entry that
a host pushed, so that the core's check of each entry's proof runs over
it (`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: An entry with no owner's signature

- **WHEN** a test writes into the fake ledger an entry that registers a machine's key with no owner's signature
- **THEN** entries answers it as held, and the core counts it for nothing
