## MODIFIED Requirements

### Requirement: A channel's name follows the chain's head

Moving a channel's name SHALL read the channel's chain through the
drive store and move the name to the digest its head promotion claim
is about, from the digest the caller expects it at (39, 109). An empty
chain SHALL be absent and a forked one refused naming the fork, and
the name SHALL not move (105, 121).

#### Scenario: The name moved to the head

- **WHEN** the chain's head is a promotion about an index, and the channel's name is at the version before
- **THEN** the name is moved to that index from the version before, and the answer says it moved

#### Scenario: A forked chain

- **WHEN** the channel's chain holds two promotions naming one predecessor
- **THEN** the answer is refused naming the fork, and the store is not written

### Requirement: A chain read as last read moves no name

Moving a channel's name SHALL refuse to act on a chain the drive store
answered as last read: the answer SHALL be unreadable naming the
channel's chain and carrying the drive store's words, and the store SHALL not
be written (101, 106, core.4).

#### Scenario: The ledger unreachable after a read

- **WHEN** the channel's chain is answered as last read because the drive store cannot be reached
- **THEN** the answer is unreadable with the drive store's words, and the store is asked nothing
