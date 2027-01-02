# act-standing Specification

## Purpose
Whether a person's act counts: the key that signed it, where the act lies
in its store's log, and what the ledger's order of heads and revocations
says of it, for a move of a channel and for a signed policy alike.

## Requirements

### Requirement: An act counts for good once its head is in the ledger before a revocation

timber SHALL count a person's act for good where the first head in the
ledger that holds the act, a head of the store's own tree, entered after its key's registration and
before any revocation of the key
(`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`).
The ledger's order alone SHALL decide it, never a time that an event or a
claim names.

#### Scenario: The head entered before the revocation

- **WHEN** `casey`'s move is event 41 of the drive's store, a head of the store at size 41 entered the ledger at entry 30, and `casey`'s key was registered at entry 12 and revoked at entry 35
- **THEN** the move counts for good, at entry 30

#### Scenario: The head entered after the revocation

- **WHEN** the same move, whose key was revoked at entry 28
- **THEN** the move counts for nothing, naming entry 28

#### Scenario: A claim that names an earlier time

- **WHEN** the same move's claim names a time a day before the revocation's own
- **THEN** the move still counts for nothing

### Requirement: A head holds an act only by the store's own tree

Before a head in the ledger holds an act, timber SHALL compare the head's
root with the root of the store's own tree at the head's size, in the host's
own ledger and in an account's alike. Where they differ, or where the store
holds fewer events than the head, the head SHALL hold nothing, and the answer
SHALL name it by its entry and its size. The next head that reaches the act
SHALL then be asked.

#### Scenario: A store begun anew

- **WHEN** the ledger holds a head of the store at size 500, at entry 7, the store's folder was deleted and begun anew, `casey`'s key was revoked at entry 20, and a move by it is then recorded as event 1
- **THEN** the move counts for nothing, naming entry 20, and the answer says that the head at entry 7 is of another tree and holds nothing

#### Scenario: A head of the new store

- **WHEN** the key stands, and the ledger then takes a head of the store's own tree at size 1, at entry 21
- **THEN** the move counts for good at entry 21

#### Scenario: A store whose tree cannot be read

- **WHEN** a head reaches the move, and the store cannot answer its root
- **THEN** the move's standing is unreadable

### Requirement: An act whose head is not in the ledger counts on its host

An act that no head in the ledger holds SHALL count on its host while its
key stands at the last head taken, and SHALL be named as one that waits
for its store's head. It SHALL count for nothing once the ledger holds
its key's revocation first.

#### Scenario: A move just recorded

- **WHEN** `casey` signs a move, it is recorded as event 41, and the newest head of the store in the ledger is at size 40
- **THEN** the move counts on its host and waits for its store's head

#### Scenario: A key revoked while the act waits

- **WHEN** the ledger then takes the revocation of `casey`'s key, before any head at size 41 or more
- **THEN** the move counts for nothing, naming the revocation's entry

### Requirement: An act whose key the ledger never held counts for nothing

An act SHALL count for nothing where the pinned domain's ledger holds no
registration of its key for its signer before the head that holds the
act, or under the last head taken where none does.

#### Scenario: A key registered after the act's head

- **WHEN** a head that holds `casey`'s move entered at entry 30, and the key that signed it was registered at entry 33
- **THEN** the move counts for nothing, saying the ledger did not hold its key there

### Requirement: The signer is the principal who holds the key

A person's act SHALL be told by the principal for whom the ledger holds
the key that made its signature, never by a name or a key id that the
envelope writes
(`who-signed-is-read-from-the-key`).

#### Scenario: An envelope that names another key

- **WHEN** an envelope names `dana`'s fingerprint as its key id, and `casey`'s key made its signature
- **THEN** the act is told as `casey`'s

### Requirement: An act is found by its number in its store

An act's place SHALL be its number in the log of the store that holds it,
as the store's object ordered it. An act that its object has not yet
taken SHALL have no place, and SHALL wait, whatever head the ledger holds.

#### Scenario: A move that waits to sync

- **WHEN** a host records `casey`'s move as event 41 while another host's event 41 is in the store's object, and the ledger holds the store's head at size 41
- **THEN** the move waits, and is not counted by that head

#### Scenario: An act recorded twice

- **WHEN** one signed policy is recorded twice, as events 41 and 52
- **THEN** it is counted by the first head that holds event 41

### Requirement: One rule counts a move and a signed policy

A person's move and a signed policy SHALL be counted by one rule, in the
core alone, against one read of the ledger for each command. Every command
and surface SHALL render its answer: for good with its entry, waiting,
revoked with its entry, or never held.

#### Scenario: A move and the policy it rests on

- **WHEN** `casey` signed a policy that adds `alice`, recorded as event 40, `alice` signed a move, recorded as event 41, and a head at size 41 is in the ledger with both keys standing before it
- **THEN** both count for good at that head's entry

### Requirement: A record on a host with no sync waits

A store that never syncs SHALL be counted against the heads that the
host's own ledger holds of it. While that ledger holds none, a person's
act in it SHALL count on the host and wait, and no channel's name or
installation SHALL move on it.

#### Scenario: A laptop's own drive

- **WHEN** the policy pins the host's own domain, the owner signs a move in the drive `local`, and `ledger_local` holds no head of the store
- **THEN** the move is recorded, and its answer says it waits for its store's head

#### Scenario: The head written

- **WHEN** `ledger_local` then takes a head of the store that holds the move, with the owner's key standing
- **THEN** the move counts for good
