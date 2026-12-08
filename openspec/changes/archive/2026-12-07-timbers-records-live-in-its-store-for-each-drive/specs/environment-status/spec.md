## MODIFIED Requirements

### Requirement: What an environment runs is its newest counted report

What an environment runs SHALL be its newest counted report among the
reports the keeper holds of that environment and component, with its
version, its index, the time the target says it converged, the apply's
moment, the claim's digest and its signer (43, 91, 98). It SHALL never
be asked of a target or of the store (60). Where no report counts, it
SHALL be absent naming the environment, saying so where the policy lets
no signer claim one (58).

#### Scenario: Two reports, the later counted

- **WHEN** `srv` reported 0.3.0 from an apply at 10:00 and 0.4.0 from an apply at 11:00, both by a signer whose kinds hold `report`
- **THEN** `srv` runs 0.4.0, with the converged time its report names, and the fake target records no call

#### Scenario: A report by a signer that may not report

- **WHEN** the only report of `srv` is signed by a signer whose kinds lack `report`
- **THEN** what `srv` runs is absent naming `srv`, and its state is unread with that reason

#### Scenario: A policy that lets no signer report

- **WHEN** the policy lists no signer with `report` among its kinds
- **THEN** what each environment runs is absent, saying the policy lets no signer claim a report

## REMOVED Requirements

### Requirement: The reports are fetched into the host's copy

**Reason**: Status reads each environment's reports from the drive's store through the keeper; the store's copy on the host is the host's copy, and status keeps none of its own (timbers-records-are-events-of-its-store-for-each-drive).
**Migration**: A host's `timber/reports/` under the repository's common git directory is read by no command; `timber rebuild` records the reports attached in the store that the drive's store lacks.

### Requirement: The copy answers where the store does not

**Reason**: No copy of the reports is kept apart from the drive's store.
**Migration**: See below, The keeper answers the reports as it last read them.

## ADDED Requirements

### Requirement: The keeper answers the reports as it last read them

Where the keeper answers an environment's reports as last read, status
SHALL answer what the environment runs from them, saying when they were
read and carrying the keeper's words verbatim. Reports the keeper
cannot read SHALL make what the environment runs unreadable with its
words, and status SHALL exit 0 (58, 59, 60).

#### Scenario: The store's sync cut off

- **WHEN** the keeper answers `srv`'s reports as last read at a moment with the words `connection refused`
- **THEN** status shows `srv` running what its newest counted report names, saying it was read at that moment with `connection refused`, nothing refused

#### Scenario: Reports that cannot be read

- **WHEN** the keeper's reports of `srv` are faulted unreadable with the words `database disk image is malformed`
- **THEN** what `srv` runs is unreadable with those words, its state is unread, and status exits 0
