## MODIFIED Requirements

### Requirement: An environment already running the head is reported once

Where apply was not asked because the environment already runs the
head, the core SHALL ask the target's report, and sign one only where
the environment's newest report names another index or none. A report
the keeper holds that the store lacks beside its index SHALL be attached
again, and none SHALL be made twice.

#### Scenario: Already running the head, reported

- **WHEN** current already answers the channel's head, and the environment's newest report names that head
- **THEN** no report is signed

#### Scenario: Already running the head, its report lost

- **WHEN** current already answers the channel's head, and the attach of the report of the apply that converged it was refused
- **THEN** no report is signed, and the report the keeper holds is attached beside the head's index, byte for byte

### Requirement: A report is attached beside its index

The report claim SHALL be recorded through the keeper, then attached to
the index digest it is about, through the store, and kept by no other
store (91, rule core.27). A keeper that cannot record it SHALL leave it
unattached, with apply's answer for the report carrying the keeper's
words. A store that refuses the attach SHALL make apply's answer for the
report carry the store's refusal verbatim, with the convergence reported
as made (59).

#### Scenario: Read back from the store

- **WHEN** a second machine with the same store asks claims-of `sha256:aa…`
- **THEN** the report claim is among the attestations, as signed

#### Scenario: Recorded before it is attached

- **WHEN** apply converges `srv` and signs its report
- **THEN** the keeper records the report before the store is asked to attach it

### Requirement: An environment's newest report

The core SHALL read an environment's newest report from the reports the
keeper holds of that environment and its component: those that count
under the policy, and of those the one whose apply came last by the
moment each names, the later recorded where two name one moment. The
target's convergence time SHALL order nothing (40, rule core.50). The
reports SHALL be told newest first, and none older than the first that
counts SHALL be told.

#### Scenario: srv rolled back

- **WHEN** `srv` reported 0.4.0 from an apply at 10:00 and 0.3.0 from one at 11:00
- **THEN** its newest report names 0.3.0

#### Scenario: The gate on a chain as last read

- **WHEN** the gate follows `srv` while the keeper answers `srv`'s reports as last read
- **THEN** `srv`'s newest report is unreadable naming the keeper, with its words, and the channel after `srv` is held

#### Scenario: Status on a chain as last read

- **WHEN** status is asked while the keeper answers `srv`'s reports as last read
- **THEN** status answers `srv`'s newest report from them, saying when they were read

### Requirement: No newest report is absent or unreadable, never a guess

Where no report of the environment counts, its newest report SHALL be
absent naming the environment. Reports that cannot be read SHALL make
it unreadable naming what could not be read (58).

#### Scenario: No report yet

- **WHEN** the keeper holds no counted report of `srv`
- **THEN** its newest report is absent naming `srv`

### Requirement: Each reader reads the newest report from the chain it reads

The gate and apply SHALL read an environment's newest report from the
keeper read from its source, and reports answered as last read SHALL
make it unreadable naming the keeper (rule core.45). Status SHALL read
it from the keeper as last read included, saying when (60, 61, 98).

#### Scenario: Apply on a chain as last read

- **WHEN** apply reads `srv`'s newest report while the keeper answers `srv`'s reports as last read
- **THEN** `srv`'s newest report is unreadable naming the keeper, with its words

#### Scenario: Status with the reports fetched

- **WHEN** status is asked while the keeper holds two reports of `srv` on two indexes
- **THEN** status reads `srv`'s newest report from the keeper, and the store is asked no claim
