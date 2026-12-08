## ADDED Requirements

### Requirement: An environment's newest report is its last counted apply's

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

#### Scenario: The policy's move on a chain as last read

- **WHEN** the policy's move, `timber follow`, reads `srv`'s newest report while the keeper answers `srv`'s reports as last read
- **THEN** `srv`'s newest report is unreadable naming the keeper, with its words, and the channel after `srv` is held

#### Scenario: Status on a chain as last read

- **WHEN** status is asked while the keeper answers `srv`'s reports as last read
- **THEN** status answers `srv`'s newest report from them, saying when they were read

## MODIFIED Requirements

### Requirement: Each reader reads the newest report from the chain it reads

The policy's move and apply SHALL read an environment's newest report
from the keeper read from its source, and reports answered as last read
SHALL make it unreadable naming the keeper (rule core.45). Status SHALL
read it from the keeper as last read included, saying when (60, 61,
98).

#### Scenario: Apply on a chain as last read

- **WHEN** apply reads `srv`'s newest report while the keeper answers `srv`'s reports as last read
- **THEN** `srv`'s newest report is unreadable naming the keeper, with its words

#### Scenario: Status with the reports fetched

- **WHEN** status is asked while the keeper holds two reports of `srv` on two indexes
- **THEN** status reads `srv`'s newest report from the keeper, and the store is asked no claim

## REMOVED Requirements

### Requirement: An environment's newest report

**Reason**: Its scenario of the gate following `srv` goes with the gate;
the policy's move, `timber follow`, reads the newest report in its
place, and the requirement stands under a name of its own.

**Migration**: `environment-reports`, "An environment's newest report is
its last counted apply's".
