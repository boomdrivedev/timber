## MODIFIED Requirements

### Requirement: Status shows every installation the policy declares

Beside the channels and the record, status SHALL answer every
installation the policy declares at the branch's landed head (136), of
the component asked where status names one, in the policy seam's order,
each with its name, its component, the channel it follows, whether it
waits, and the teams it names as its approvers (41, 97, 98). Where the landed head or the
policy's installations cannot be read, the part SHALL be that answer,
the channels and the record shown as they are (58).

#### Scenario: Two installations of one component

- **WHEN** the policy declares `srv`, which moves on its own on `stable`, and `desk`, which waits on `stable` with the team `@ops` its approvers
- **THEN** status names both, `srv` on `stable` not waiting and `desk` on the channel made for it, waiting, with `@ops` its approvers

#### Scenario: One component asked

- **WHEN** status is asked for one of two declared components
- **THEN** only that component's installations are shown, and the counts are of those alone

### Requirement: Each installation's state

An installation SHALL be unread, carrying the reason, where what it
should run or what it runs is not answered; behind where its newest
counted report names another index than its channel's head (rule
core.4); waiting where it waits and the channel its own is bound to is
at another index than its own; and running what it should otherwise
(98). A waiting installation that is behind SHALL be behind.

#### Scenario: Behind

- **WHEN** `stable` is at 0.4.0 and `srv`'s newest counted report names 0.3.0
- **THEN** `srv` is behind

#### Scenario: Waiting on a person

- **WHEN** `desk` waits on `stable`, its own channel is at 0.3.0, `stable` is at 0.4.0, and `desk`'s newest counted report names 0.3.0
- **THEN** `desk` is waiting, naming `stable` at 0.4.0 and its approvers `@ops`

### Requirement: What an installation waits on

Beside its state, status SHALL answer what an installation's channel
moves on: for one that waits, the teams it names as its approvers, or
any member that may claim a promotion where it names none, and the
channel its own is
bound to with that channel's head; for one that comes after others, the
installations its channel comes after; and nothing for one that moves on
its own (37, 41, 97, 132).

#### Scenario: An installation after another

- **WHEN** `second` comes after `first`
- **THEN** `second` names `first` as what its channel moves on, and is never waiting on a person
