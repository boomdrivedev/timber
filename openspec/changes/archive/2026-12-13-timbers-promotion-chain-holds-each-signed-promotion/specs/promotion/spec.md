# Spec Delta

## ADDED Requirements

### Requirement: A move's appends stop at the first the keeper refuses

A move that appends several promotions, the chain it walked from the
store's claims and then its own, SHALL append each after its own
predecessor, in order, and stop at the first the keeper refuses,
answering that refusal, which names the promotion refused and the claim
at the head. The appends before it SHALL stand, and nothing SHALL be
undone, retried or written to the store
(`each-promotion-of-one-act-is-appended-after-its-own-predecessor`).

#### Scenario: A walk refused part way

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, whose attached claims hold promotions to `0.1.0` and `0.2.0`, the keeper holds none of `stable`, a person promotes `stable` to `0.3.0`, and the keeper refuses the append of the claim to `0.2.0` as not after the head
- **THEN** the move answers that refusal naming the claim to `0.2.0` and the head, `stable`'s chain holds the claim to `0.1.0`, the move's own promotion is not appended, and the store is not written

#### Scenario: The move's own append refused after its walk

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the keeper lacks, a person promotes `stable` to `0.2.0`, the keeper holds the walked claim, and then refuses the move's own promotion as not after the head
- **THEN** the move answers that refusal naming its own promotion and the head, `stable`'s chain still holds the claim to `0.1.0`, and nothing is retried

## RENAMED Requirements

- FROM: `### Requirement: The ledger holds the move before the store`
- TO: `### Requirement: The promotion chain holds the move before the store`
- FROM: `### Requirement: The store is rewritten from the ledger`
- TO: `### Requirement: The store is rewritten from the promotion chain`
- FROM: `### Requirement: A channel is read from the ledger alone`
- TO: `### Requirement: A channel is read from the promotion chain alone`
- FROM: `### Requirement: An append the ledger refuses is the answer, never retried`
- TO: `### Requirement: An append the keeper refuses is the answer, never retried`

## MODIFIED Requirements

### Requirement: A promotion moves a channel to an accepted version

A promotion SHALL name one channel, one version of one component and
the branch whose landed head holds the policy. It SHALL move the channel
only when the one check of a move (`move-checks`) finds that, in the
order the policy lists them, every claim each version requires and then
every claim the channel's policy requires counts (31, 9); otherwise it
SHALL be refused naming the first claim found wanting, and nothing SHALL
be signed, appended or written but the refusal's record (58, core.7).

#### Scenario: A version with every claim the channel requires

- **WHEN** `[acceptance]` requires provenance by `laptop` of each version, the policy for `stable` requires a rebuild claim by a second signer, and the version's index carries both
- **THEN** the promotion moves `stable` to that version, and the answer names the claims that satisfied the policy

#### Scenario: A version not accepted

- **WHEN** `[acceptance]` requires provenance by `laptop` of each version, and the version's index carries an acceptance the gate signed before and no provenance by `laptop`
- **THEN** the promotion is refused naming the provenance as the claim found wanting, nothing is appended to the promotion chain, the store is not written, and the keeper records the refusal

#### Scenario: A claim the channel requires is wanting

- **WHEN** the policy for `stable` requires a rebuild claim and the index carries none that counts
- **THEN** the promotion is refused naming the rebuild claim and the signers that may make it

#### Scenario: A version never published

- **WHEN** the version's name resolves to nothing in the store
- **THEN** the answer is absent naming the version, and nothing is written

#### Scenario: A channel of another component

- **WHEN** the repository declares `lib` and `web`, only `web` has a channel `edge`, and `edge` is promoted for `lib`
- **THEN** the answer is absent naming `edge` and `lib`, and nothing is read of the version or written

### Requirement: The promotion chain holds the move before the store

A promotion SHALL append its claim to the channel's chain, naming the
head it read as predecessor, before it attaches the claim to the index
or moves the channel's name in the store; a promotion the keeper does
not hold SHALL write nothing to the store (33, 39, core.15). A store
write that fails after the append SHALL be reported beside the
promotion, which stands.

#### Scenario: The order of the writes

- **WHEN** a promotion is made over the fakes
- **THEN** the keeper's append comes before the store's attach, and the attach before the name's move

#### Scenario: The store cannot be written after the append

- **WHEN** the store's attach is unreadable after the keeper held the promotion
- **THEN** the answer is the promotion, with the store's unreadable answer beside it, and the chain holds the claim

### Requirement: A channel moves only from where it is

A promotion SHALL read the chain's head as the version the channel moves
from. Given the version it expects the channel to be at, a promotion
whose expectation is not the head's version SHALL be refused naming the
version and index the channel is at, or that it is empty (35). A chain
that holds a fork SHALL refuse the promotion naming the fork, and
nothing SHALL be appended or written (105).

#### Scenario: S7, a promotion from a version the channel has left

- **WHEN** a promotion names `stable` as at 0.1.0 and `stable` has since moved to 0.2.0
- **THEN** it is refused naming 0.2.0 and its index, nothing is appended, and nothing is retried

#### Scenario: Another promotion got there first

- **WHEN** another promotion is appended to the chain between this promotion's read of the head and its append
- **THEN** the answer is the keeper's refusal naming the new head, the keeper is asked to append once, and the store is not written

#### Scenario: A forked chain

- **WHEN** the channel's chain holds two claims naming one predecessor
- **THEN** the promotion is refused naming both claims, and nothing is appended or written

#### Scenario: A promotion to where the channel is

- **WHEN** a promotion names the version the channel's head is already at
- **THEN** the answer says the channel is there, nothing is appended, and the store is brought to the promotion chain

### Requirement: A wrong move is undone by a promotion back

A promotion back SHALL be a promotion to the version the head moved
from, judged and recorded as any other; the chain SHALL hold both
moves, and the version left SHALL stay accepted and readable by digest
with every claim attached to it (34, 38, 94).

#### Scenario: S8, stable moved back

- **WHEN** `stable` moved from 0.1.0 to 0.2.0, and is then promoted back
- **THEN** the chain holds three promotions in order, `stable`'s name is at 0.1.0's index, and 0.2.0's index and its promotion claim are still read by digest

#### Scenario: Back from an empty or first move

- **WHEN** a promotion back is asked of a channel whose chain is empty or whose head moved from nothing
- **THEN** it is absent naming the version the channel moved from, and nothing is written

### Requirement: The store is rewritten from the promotion chain

After every promotion, and when the channel is already where it was
asked to go, the store SHALL be brought to the channel's chain: each
claim of the chain not attached to the index it is about SHALL be
attached, and the channel's name SHALL be moved to the head's index,
so a store that disagrees with the promotion chain is rewritten from it
and
never the other way (101, 106). Nothing SHALL be written to the store
from a chain read as last read.

#### Scenario: A claim missing from the store

- **WHEN** the chain holds a promotion whose claim is not attached to its index, and another promotion of the channel is made
- **THEN** the missing claim is attached to its index, and the keeper is not written but for the new promotion

#### Scenario: The channel's name moved elsewhere

- **WHEN** another writer has moved the channel's name in the store to another index
- **THEN** the name is moved back to the head's index and the answer reports the lost race naming that index

### Requirement: A channel is read from the promotion chain alone

The channel's state SHALL be answered from its chain through the keeper
alone: its head's version and index, the version it moved from,
and every promotion in order with what its claim records; a head that
holds no promotion claim of timber's form SHALL be unreadable naming
it. Reading a channel SHALL ask the store nothing and write nothing
(101, 60, core.32).

#### Scenario: A promotion read on another machine

- **WHEN** a promotion is made in one checkout through the drive's store, and a second checkout of the repository with an empty store binding reads the channel on the same drive
- **THEN** the second checkout answers the same head and the same chain, and its store is asked nothing

#### Scenario: A channel never promoted

- **WHEN** a channel whose chain is empty is read
- **THEN** the answer is that the channel is empty, which is an answer and not an error (31)

#### Scenario: An empty channel read as last read

- **WHEN** the keeper answers a channel's chain as last read, holding no claim, with the time of that read and its words
- **THEN** the answer is that the channel is empty, with that time and those words, and status shows it `empty, as last read` at that time with the words

### Requirement: The channel's name in the store is moved after the append

After the append, the channel's name in the store SHALL be moved from
the version the channel moved from to the version it moved to, a race
lost on it reported and repaired from the promotion chain (109).

#### Scenario: The name follows the chain

- **WHEN** `stable` is promoted from 0.1.0 to 0.2.0
- **THEN** after the keeper's append, `stable`'s name in the store is moved from 0.1.0's index to 0.2.0's

### Requirement: An append the keeper refuses is the answer, never retried

An append the keeper refuses as not after the head SHALL be the answer,
naming the head and the promotion it refused, SHALL be recorded as a refusal, and SHALL never be
retried (core.6, core.34).

#### Scenario: The ledger refuses the append

- **WHEN** the keeper refuses a promotion's append as not after the head, naming the head
- **THEN** the promotion answers that refusal naming the head and the promotion's claim, asks the keeper to append nothing more, and the keeper records the refusal with the keeper's words

### Requirement: A channel read as last read says when

Where the keeper answered the chain as last read, a channel's state
SHALL say when and carry the source's words, an empty channel as any
other (60 as amended at boomdrivedev/blueprints b64d367).

#### Scenario: A promoted channel read as last read

- **WHEN** the keeper answers `stable`'s chain as last read, holding two claims, with the time of that read and its words
- **THEN** the answer is `stable` at its head's version and index, with that time and those words

### Requirement: A person's move asked to where the channel is brings its chain

The ask of a person's move to the version its channel is at SHALL sign
nothing and SHALL answer that the channel is there, bringing the chain
the store's claims project to the keeper and the store after it, as a
move to where its channel is brings them.

#### Scenario: Asked to where the channel is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the keeper lacks, and `timber promote 0.1.0 --to stable` runs
- **THEN** the answer is that `stable` is at `0.1.0`, nothing is signed, and the keeper holds the attached claim

### Requirement: A signed move whose predecessor is no longer the head is refused

The record of a signed move SHALL count it only where the predecessor
it names is the chain's head when it is recorded, or it names none and
the chain is empty; otherwise it SHALL be refused naming the head, never
retried, and the member SHALL sign a move asked again (35, 105,
`a-promotion-is-appended-only-after-its-predecessor-is-the-head`).

#### Scenario: Another move got there first

- **WHEN** `chuck` signed a move of `stable` from `0.1.0`, and before it is recorded `dana`'s move of `stable` to `0.3.0` is recorded
- **THEN** `timber promote --signed` with `chuck`'s move is refused naming `dana`'s move as the head, the keeper is asked to append nothing, and `stable` stays at `0.3.0`
