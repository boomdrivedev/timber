# Spec Delta

## ADDED Requirements

### Requirement: A person's move is recorded where its key stands

The record of a signed move SHALL append it where every check of it
holds and its key stands under the ledger's last head taken, whether or
not the move counts for good yet, and its answer SHALL say how it stands.
A move whose key was revoked, or that the ledger never held, SHALL be
refused naming the key's fingerprint and why, and nothing SHALL be
appended.

#### Scenario: Recorded, and waiting

- **WHEN** `chuck`, whose key stands, signs a move of `stable` to `0.2.0`, and it is recorded
- **THEN** the chain's head is that move, the answer says it waits for its store's head, and `stable`'s name in the store has not moved

#### Scenario: A revoked key

- **WHEN** `chuck`'s key was revoked at entry 35, and a move signed with it is given to be recorded
- **THEN** it is refused naming `chuck`, the fingerprint and entry 35, and the chain is unchanged

### Requirement: The store follows a person's move once it counts for good

Where a channel's head is a person's move, the store SHALL be brought to
the chain only once that move counts for good. Until then, its claim
SHALL not be attached and the channel's name SHALL not move, and the
answer SHALL say why
(`a-release-moves-only-on-a-yes-that-counts-for-good`).

#### Scenario: The head enters the ledger

- **WHEN** `chuck`'s move of `stable` to `0.2.0` waits, a head that holds it then enters the ledger with the key standing, and `timber promote 0.2.0 --to stable` runs
- **THEN** the move's claim is attached to `0.2.0`'s index, `stable`'s name moves to it, nothing is signed, and the chain holds nothing new

#### Scenario: A head of a policy's move above it

- **WHEN** `chuck`'s move of `beta` waits, and `timber follow` then appends the policy's move of `beta` to `0.3.0`
- **THEN** `beta`'s name moves to `0.3.0`, and `chuck`'s claim is attached only once it counts for good

### Requirement: A signed move given again is answered, not refused

A signed move given to be recorded whose envelope is the chain's head
SHALL be answered as recorded: nothing SHALL be appended, how it stands
SHALL be named, and the store SHALL be brought to the chain where it
counts for good.

#### Scenario: Recorded twice

- **WHEN** `timber promote --signed yes.json` runs, and runs again once a head that holds the move is in the ledger
- **THEN** the second run appends nothing, says the move counts for good, and `stable`'s name moves

#### Scenario: A move further back

- **WHEN** `yes.json` holds a move that is in the chain and is not its head
- **THEN** it is refused naming the head, as a move whose predecessor is no longer the head

### Requirement: A move that counts for nothing is signed again

Where a channel's head is a person's move that counts for nothing, the
ask of a move SHALL answer a move to sign after that head, to any version
the channel's policy admits, the version that head names among them. The
head SHALL stay in the chain, and the channel's name in the store SHALL
stay where the last move that counted left it.

#### Scenario: The same version signed again

- **WHEN** `stable`'s head is `chuck`'s move to `0.2.0`, whose key was revoked before any head held it, and `timber promote 0.2.0 --to stable` runs
- **THEN** the answer is a move of `stable` to `0.2.0` naming that head as its predecessor, and not that `stable` is there

#### Scenario: Signed by another approver

- **WHEN** `dana`, a counted approver, signs that move and it comes to count for good
- **THEN** `stable`'s name in the store moves to `0.2.0`, and the chain holds both moves

## MODIFIED Requirements

### Requirement: The store is rewritten from the promotion chain

After every promotion, and when the channel is already where it was
asked to go, the store SHALL be brought to the channel's chain: each
claim of the chain not attached to the index it is about SHALL be
attached, and the channel's name SHALL be moved to the head's index,
each person's move among them once it counts for good, so a store that
disagrees with the chain is rewritten from it and never the other way
(101, 106). Nothing SHALL be written to the store from a chain read as
last read.

#### Scenario: A claim missing from the store

- **WHEN** the chain holds a promotion whose claim is not attached to its index, and another promotion of the channel is made
- **THEN** the missing claim is attached to its index, and the drive store is not written but for the new promotion

#### Scenario: The channel's name moved elsewhere

- **WHEN** another writer has moved the channel's name in the store to another index
- **THEN** the name is moved back to the head's index and the answer reports the lost race naming that index

### Requirement: The channel's name in the store is moved after the append

After the append, and for a person's move once it counts for good, the
channel's name SHALL be moved, in the store that
the record of the version it moved to names (`version-stores`), from
where that store names it to the version it moved to, a race lost on it
reported and repaired from the promotion chain (109).

#### Scenario: The name follows the chain

- **WHEN** `stable` is promoted from 0.1.0 to 0.2.0, each recorded in one store, and the move counts for good
- **THEN** after the drive store's append, `stable`'s name in that store is moved from 0.1.0's index to 0.2.0's

### Requirement: A signed move is recorded as its member made it

`timber promote --signed` SHALL take a move a member signed, check it as
every check does, its signer told through the channel's approvers, and
then append its envelope to the chain as made, before the store is
written, never signing it again or adding a signature
(`timber-signs-only-what-its-own-party-observed`, 33). Nothing SHALL
countersign it.

#### Scenario: chuck's yes recorded

- **WHEN** `chuck` signs the move `timber promote 0.2.0 --to stable` answered, and `timber promote --signed` is given it
- **THEN** the chain's head is that envelope byte for byte, `stable` names `0.2.0` once the move counts for good, and the host's signer signed nothing

#### Scenario: A signed move changed after signing

- **WHEN** `timber promote --signed` is given a move `chuck` signed, whose payload was changed after it was signed
- **THEN** it is refused naming `stable`'s approvers, and nothing is appended
