# conformance-suite Delta

## ADDED Requirements

### Requirement: The store's group holds the bytes under a digest

The store's group SHALL hold a store to answering, under the digest of an
index, of an artifact and of bytes that it put, bytes that have that digest,
and absent for a digest never put (1, 2, 72).

#### Scenario: The bytes of what was put

- **WHEN** an index, an artifact and bytes are put, and the bytes under each digest are asked
- **THEN** each answer has the digest asked, and a digest never put is answered not held

### Requirement: An apply hands over the proof, over the fakes

The core's group for apply SHALL hold an apply to handing its target and its
tools the version's proof, and to the unread answer in its place where a part
of it cannot be read (`version-proof`).

#### Scenario: A move since the version that runs

- **WHEN** the fake target runs the version before, and an apply deploys the head to an installation that one tool is told of
- **THEN** the fakes record the target's apply and each state with one proof, which holds the head's index, its claims, the move to the version before and the head's own

#### Scenario: Bytes that cannot be read

- **WHEN** the fake store cannot answer the bytes of the head's index
- **THEN** the version is applied, and the fakes record the unread answer in place of the proof
