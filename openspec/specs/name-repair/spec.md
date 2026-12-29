# name-repair Specification

## Purpose
A channel's name moved in the store to the version the ledger's head
promotion is about, and a race lost on that name reported and repaired
from the ledger, never retried blind (109, 101, 106).

## Requirements

### Requirement: A channel's name follows the chain's head

Moving a channel's name SHALL read the channel's chain through the
drive store, check its head, and move the name to the digest that head
is about, from the digest the caller expects it at (39, 109). An empty
chain SHALL be absent and a forked one refused naming the fork, and
the name SHALL not move (105, 121).

#### Scenario: The name moved to the head

- **WHEN** the chain's head is a promotion about an index, and the channel's name is at the version before
- **THEN** the name is moved to that index from the version before, and the answer says it moved

#### Scenario: A forked chain

- **WHEN** the channel's chain holds two promotions naming one predecessor
- **THEN** the answer is refused naming the fork, and the store is not written

### Requirement: A channel's name moves only on a head that counts

A channel's name SHALL move only on a head whose signature, run, key and
standing in the ledger count as an apply of it counts them, whatever the
head's body says of its asker (`offering-is-never-trusting`). Where the head
does not count, the store SHALL not be written, and the answer SHALL name the
head and say why.

#### Scenario: A head that no listed signer signed

- **WHEN** the head of `beta`'s chain says that the policy asked it, and no promoter of `beta` signed it
- **THEN** `beta`'s name stays where it was, and the answer names the head, its signer and why it does not count

### Requirement: A lost race is reported and repaired from the promotion chain

When the store refuses the move naming a digest the chain's head is
not about, the answer SHALL report a lost race naming that digest. The
chain's head SHALL then be read and checked anew, and the name SHALL be
moved once from that digest to the head's, or left where it is when it is
at the head's already. The caller's move SHALL never be retried (109,
core.6). Where the head read anew is about an index in another store, the
store's refusal SHALL be the answer.

#### Scenario: Another writer moved the name

- **WHEN** another writer moves the channel's name to another index between the caller's read and its move
- **THEN** the answer reports a lost race naming that index, the name is moved from it to the head's index, and the store is asked to move the name twice in all

#### Scenario: A later move of the channel took the name first

- **WHEN** the store refuses the move naming the index of a later promotion, which is the chain's head by then
- **THEN** the answer reports a lost race naming that index, and the name stays there

#### Scenario: The name already where the ledger says

- **WHEN** the store refuses the move naming the digest the head is about
- **THEN** the answer says the name is where the chain says, and nothing more is written

#### Scenario: The repair refused

- **WHEN** the repair's move is refused in turn, the name having moved again
- **THEN** the answer is that refusal, naming where the name is now, and nothing is retried

### Requirement: A lost race moves no name on a head that does not count

Where the head read anew after a lost race does not count, the name SHALL
stay where the store has it, and the answer SHALL name that head and say why.

#### Scenario: The head read anew waits for the ledger

- **WHEN** the store refuses the move naming another index, and the chain's head is by then a person's move that no head in the ledger holds
- **THEN** the name stays where the store has it, and the answer names that head and that it waits

### Requirement: A move recorded while the name moved is followed

Once a channel's name is moved, the chain's head SHALL be read again. Where
it is a later promotion, the head SHALL be checked and the name SHALL be
moved on to its index in the same store, so an earlier move's name never
stands over a later move on a store whose names take no condition (109). A
later promotion that does not count SHALL move no name, and the answer SHALL
name it and say why.

#### Scenario: Two moves of one channel at once

- **WHEN** a second promotion is appended after the first, while the first's name is being moved
- **THEN** the name ends at the second promotion's index, whichever of the two wrote the name last

#### Scenario: A later move that waits for the ledger

- **WHEN** a person's move that no head in the ledger holds is appended while the name of the move before it is being moved
- **THEN** the name ends at the earlier move's index, and the answer says that the store holds the later one back

### Requirement: A race lost on a registry is repaired

A race lost on a registry's tag SHALL be reported and repaired from
the promotion chain as on any store (109, C.1).

#### Scenario: A race on zot

- **WHEN** another writer moves a channel's tag in zot between the store's put and its read back
- **THEN** the answer reports the lost race naming the other writer's index, and the tag ends at the index the chain's head is about

### Requirement: A chain read as last read moves no name

Moving a channel's name SHALL refuse to act on a chain the drive store
answered as last read: the answer SHALL be unreadable naming the
channel's chain and carrying the drive store's words, and the store SHALL not
be written (101, 106, core.4).

#### Scenario: The ledger unreachable after a read

- **WHEN** the channel's chain is answered as last read because the drive store cannot be reached
- **THEN** the answer is unreadable with the drive store's words, and the store is asked nothing
