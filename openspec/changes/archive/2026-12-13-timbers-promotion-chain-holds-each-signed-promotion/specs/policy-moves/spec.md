# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A following channel moves through the ledger first`
- TO: `### Requirement: A following channel moves through the promotion chain first`

## MODIFIED Requirements

### Requirement: A following channel moves through the promotion chain first

The policy's move SHALL sign a promotion claim about the index naming
the channel, the versions it moves from and to, its asker's kind and
cause, the policy and claims that satisfied it, when, and its
predecessor; append it after the chain's head through the keeper;
attach it to the index; and only then move the channel's name in the
store (33, 39, 105, core.6, core.15). A refused append or a fork SHALL
be reported, and nothing retried (35, core.34).

#### Scenario: The ledger holds the move before the name

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** the promotion is held at the head of `beta`'s chain, naming the previous head as its predecessor, before the store is asked to move the name `beta`, and the promotion is attached to the index

#### Scenario: A predecessor that is no longer the head

- **WHEN** another promotion of `beta` is appended between the policy's move's read of the chain and its append
- **THEN** the answer for `beta` is refused naming the claim at the head, the store's name `beta` is not moved, and nothing is retried

### Requirement: The channel follows its installations back

Where every installation a channel comes after last reported a version
older than the one the channel names, the policy's move SHALL move the
channel back to it as any move is made: a promotion naming its
predecessor, held in the promotion chain before the store is written (33, 34,
105).

#### Scenario: S16, back with first

- **WHEN** `first`'s channel is moved back from `0.4.0` to `0.3.0`, `first` converges back and reports `0.3.0`, and `timber follow` runs
- **THEN** `second`'s channel moves back to `0.3.0`, and its chain holds both moves

### Requirement: A move the policy has made already appends nothing

Where a channel's head already moved it to the index the policy's move
would move it to, the move SHALL sign and append nothing, its answer
SHALL say the channel is there already, and the store SHALL be brought
to the promotion chain. Run again with nothing new, `timber follow` SHALL append
nothing (`an-after-channel-moves-only-to-what-every-environment-last-reported`).

#### Scenario: A channel already at the version

- **WHEN** the head of `beta`'s chain is already a promotion to `0.2.0`'s index, and `timber follow 0.2.0` runs
- **THEN** nothing is signed, appended or moved, and the answer for `beta` says it was there already

#### Scenario: A run on reports with nothing new

- **WHEN** `timber follow` moved `second` to `0.4.0` on `first`'s report, and runs again before any installation reports anything new
- **THEN** nothing is appended to `second`'s chain, and the answer for `second` says it is there already
