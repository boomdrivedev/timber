## RENAMED Requirements

- FROM: `### Requirement: The keeper answers the reports as it last read them`
- TO: `### Requirement: The drive store answers the reports as it last read them`

## MODIFIED Requirements

### Requirement: What an installation should run is its channel's head as status shows it

What an installation should run SHALL be the head of the chain of the
channel it follows, as the channels part of the same status answers
it: a version and its index, empty, or that chain's own answer, read
once for both parts (40, 88, rule core.50).

#### Scenario: The head the channels part shows

- **WHEN** `stable` is at 0.4.0 and `srv` follows it
- **THEN** `srv` should run 0.4.0 at the index the channels part names for `stable`'s head

#### Scenario: A chain that cannot be read

- **WHEN** the drive store answers the chain of the channel `srv` follows unreadable with its words
- **THEN** what `srv` should run carries that answer verbatim, and its state is unread naming it

### Requirement: What an installation runs is its newest counted report

What an installation runs SHALL be its newest counted report among the
reports the drive store holds of that installation and component, with its
version, its index, the time the target says it converged, the apply's
moment, the claim's digest and its signer (43, 91, 98). It SHALL never
be asked of a target or of the store (60). Where no report counts, it
SHALL be absent naming the installation, saying so where the policy lets
no signer claim one (58).

#### Scenario: Two reports, the later counted

- **WHEN** `srv` reported 0.3.0 from an apply at 10:00 and 0.4.0 from an apply at 11:00, both by a signer whose kinds hold `report`
- **THEN** `srv` runs 0.4.0, with the converged time its report names, and the fake target records no call

#### Scenario: A report by a signer that may not report

- **WHEN** the only report of `srv` is signed by a signer whose kinds lack `report`
- **THEN** what `srv` runs is absent naming `srv`, and its state is unread with that reason

#### Scenario: A policy that lets no signer report

- **WHEN** the policy lists no signer with `report` among its kinds
- **THEN** what each installation runs is absent, saying the policy lets no signer claim a report

### Requirement: The drive store answers the reports as it last read them

Where the drive store answers an installation's reports as last read, status
SHALL answer what the installation runs from them, saying when they were
read and carrying the drive store's words verbatim. Reports the drive store
cannot read SHALL make what the installation runs unreadable with its
words, and status SHALL exit 0 (58, 59, 60).

#### Scenario: The store's sync cut off

- **WHEN** the drive store answers `srv`'s reports as last read at a moment with the words `connection refused`
- **THEN** status shows `srv` running what its newest counted report names, saying it was read at that moment with `connection refused`, nothing refused

#### Scenario: Reports that cannot be read

- **WHEN** the drive store's reports of `srv` are faulted unreadable with the words `database disk image is malformed`
- **THEN** what `srv` runs is unreadable with those words, its state is unread, and status exits 0
