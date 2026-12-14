## RENAMED Requirements

- FROM: `### Requirement: An append the keeper refuses is the answer, never retried`
- TO: `### Requirement: An append the drive store refuses is the answer, never retried`

- FROM: `### Requirement: A move's appends stop at the first the keeper refuses`
- TO: `### Requirement: A move's appends stop at the first the drive store refuses`

## REMOVED Requirements

### Requirement: A refused promotion is recorded

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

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
- **THEN** the promotion is refused naming the provenance as the claim found wanting, nothing is appended to the promotion chain, the store is not written, and the drive store records the refusal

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
or moves the channel's name in the store; a promotion the drive store does
not hold SHALL write nothing to the store (33, 39, core.15). A store
write that fails after the append SHALL be reported beside the
promotion, which stands.

#### Scenario: The order of the writes

- **WHEN** a promotion is made over the fakes
- **THEN** the drive store's append comes before the store's attach, and the attach before the name's move

#### Scenario: The store cannot be written after the append

- **WHEN** the store's attach is unreadable after the drive store held the promotion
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
- **THEN** the answer is the drive store's refusal naming the new head, the drive store is asked to append once, and the store is not written

#### Scenario: A forked chain

- **WHEN** the channel's chain holds two claims naming one predecessor
- **THEN** the promotion is refused naming both claims, and nothing is appended or written

#### Scenario: A promotion to where the channel is

- **WHEN** a promotion names the version the channel's head is already at
- **THEN** the answer says the channel is there, nothing is appended, and the store is brought to the promotion chain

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
- **THEN** the missing claim is attached to its index, and the drive store is not written but for the new promotion

#### Scenario: The channel's name moved elsewhere

- **WHEN** another writer has moved the channel's name in the store to another index
- **THEN** the name is moved back to the head's index and the answer reports the lost race naming that index

### Requirement: A channel is read from the promotion chain alone

The channel's state SHALL be answered from its chain through the drive store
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

- **WHEN** the drive store answers a channel's chain as last read, holding no claim, with the time of that read and its words
- **THEN** the answer is that the channel is empty, with that time and those words, and status shows it `empty, as last read` at that time with the words

### Requirement: The channel's name in the store is moved after the append

After the append, the channel's name in the store SHALL be moved from
the version the channel moved from to the version it moved to, a race
lost on it reported and repaired from the promotion chain (109).

#### Scenario: The name follows the chain

- **WHEN** `stable` is promoted from 0.1.0 to 0.2.0
- **THEN** after the drive store's append, `stable`'s name in the store is moved from 0.1.0's index to 0.2.0's

### Requirement: An append the drive store refuses is the answer, never retried

An append the drive store refuses as not after the head SHALL be the answer,
naming the head and the promotion it refused, SHALL be recorded as a refusal, and SHALL never be
retried (core.6, core.34).

#### Scenario: The ledger refuses the append

- **WHEN** the drive store refuses a promotion's append as not after the head, naming the head
- **THEN** the promotion answers that refusal naming the head and the promotion's claim, asks the drive store to append nothing more, and the drive store records the refusal with the drive store's words

### Requirement: A channel read as last read says when

Where the drive store answered the chain as last read, a channel's state
SHALL say when and carry the source's words, an empty channel as any
other (60 as amended at boomdrivedev/blueprints b64d367).

#### Scenario: A promoted channel read as last read

- **WHEN** the drive store answers `stable`'s chain as last read, holding two claims, with the time of that read and its words
- **THEN** the answer is `stable` at its head's version and index, with that time and those words

### Requirement: A move brings a chain the store lacks before its first append

Before its first append to a channel whose chain the drive store holds none
of while the channel's name in the store names an index, a move, the
policy's (`timber follow`) or a person's (`timber promote`), SHALL
append the chain walked back from that name through the promotion
claims attached to each index, each counted through the signers its
kind of move names (`move-checks`), as signed, in order, each after its
predecessor. A claim that does not count, or a fork, SHALL refuse the
move naming it.

#### Scenario: A chain from before the drive's store

- **WHEN** `stable` names no approvers, its name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `desk`, each naming `person` as its asker's kind, which `[signers]` lets claim a promotion, the drive store holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** `stable`'s chain holds the two claims as attached and then the new one, which names the claim to `0.2.0` as its predecessor

#### Scenario: A following channel's chain from before the drive's store

- **WHEN** `beta` follows each publish, its name in the store names `0.1.0`'s index, whose attached claim promotes `beta` to it signed by one of `beta`'s promoters, the drive store holds none of `beta`, and `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s chain holds the attached claim and then the policy's move to `0.2.0`, which names it as its predecessor

#### Scenario: An attached claim no signer of its kind made

- **WHEN** the walk meets a promotion claim attached to an index whose signer the channel's policy does not name for the claim's kind of move
- **THEN** the move is refused naming that claim and its signer, and the drive store appends nothing

#### Scenario: An attached person's move by a promoter who is no approver

- **WHEN** `stable` names `ops` as its one approver, and the walk meets an attached person's move of `stable` signed by `ci`, one of its promoters
- **THEN** the move is refused naming that claim and `ci`, and the drive store appends nothing

#### Scenario: An attached claim that names no asker's kind

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `gate`, which name no asker's kind and which `[signers]` still lets claim a promotion, the drive store holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** the move is refused naming the claim to `0.1.0`, the chain's first, `gate` and that it names no asker's kind, and the drive store appends nothing

### Requirement: A walked chain is appended only with the move's own promotion

A move, the policy's or a person's, SHALL append a chain it walked from
the store's claims only once its own promotion is to be appended, or
the channel is at the version already; a move refused or answered
absent SHALL append none of it.

#### Scenario: A promotion refused after the walk

- **WHEN** `stable`'s name in the store names an index whose attached claims the drive store lacks, and a promotion of `stable` is refused naming where `stable` is, or answered absent naming a version never published
- **THEN** the drive store holds none of `stable`'s chain

#### Scenario: The policy's move refused after the walk

- **WHEN** `beta`'s name in the store names an index whose attached claims the drive store lacks, and `timber follow` is refused for `beta` naming a claim each version requires
- **THEN** the drive store holds none of `beta`'s chain

#### Scenario: A promotion to where the walked chain is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the drive store lacks, and `stable` is promoted to `0.1.0`
- **THEN** the promotion answers that `stable` is there, and the drive store holds the attached claim

### Requirement: A person's move asked to where the channel is brings its chain

The ask of a person's move to the version its channel is at SHALL sign
nothing and SHALL answer that the channel is there, bringing the chain
the store's claims project to the drive store and the store after it, as a
move to where its channel is brings them.

#### Scenario: Asked to where the channel is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the drive store lacks, and `timber promote 0.1.0 --to stable` runs
- **THEN** the answer is that `stable` is at `0.1.0`, nothing is signed, and the drive store holds the attached claim

### Requirement: A signed move whose predecessor is no longer the head is refused

The record of a signed move SHALL count it only where the predecessor
it names is the chain's head when it is recorded, or it names none and
the chain is empty; otherwise it SHALL be refused naming the head, never
retried, and the member SHALL sign a move asked again (35, 105,
`a-promotion-is-appended-only-after-its-predecessor-is-the-head`).

#### Scenario: Another move got there first

- **WHEN** `chuck` signed a move of `stable` from `0.1.0`, and before it is recorded `dana`'s move of `stable` to `0.3.0` is recorded
- **THEN** `timber promote --signed` with `chuck`'s move is refused naming `dana`'s move as the head, the drive store is asked to append nothing, and `stable` stays at `0.3.0`

### Requirement: A move's appends stop at the first the drive store refuses

A move that appends several promotions, the chain it walked from the
store's claims and then its own, SHALL append each after its own
predecessor, in order, and stop at the first the drive store refuses,
answering that refusal, which names the promotion refused and the claim
at the head. The appends before it SHALL stand, and nothing SHALL be
undone, retried or written to the store
(`each-promotion-of-one-act-is-appended-after-its-own-predecessor`).

#### Scenario: A walk refused part way

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, whose attached claims hold promotions to `0.1.0` and `0.2.0`, the drive store holds none of `stable`, a person promotes `stable` to `0.3.0`, and the drive store refuses the append of the claim to `0.2.0` as not after the head
- **THEN** the move answers that refusal naming the claim to `0.2.0` and the head, `stable`'s chain holds the claim to `0.1.0`, the move's own promotion is not appended, and the store is not written

#### Scenario: The move's own append refused after its walk

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the drive store lacks, a person promotes `stable` to `0.2.0`, the drive store holds the walked claim, and then refuses the move's own promotion as not after the head
- **THEN** the move answers that refusal naming its own promotion and the head, `stable`'s chain still holds the claim to `0.1.0`, and nothing is retried

### Requirement: A person's move is asked and recorded through the counted approvers

The ask of a person's move SHALL refuse it where the counted policy lets no
member sign it, and the ask's answer SHALL name a change that waits. The
record of a signed person's move SHALL count it through the counted
approvers, and its answer SHALL name a change that waits
(`a-persons-move-is-asked-then-recorded-as-its-member-signed-it`,
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: Asked while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and `timber promote 0.2.0 --to stable` runs
- **THEN** the answer is the move for a member to sign and names the change that waits, with `chuck` as who may sign it

#### Scenario: Recorded by an approver of the head alone

- **WHEN** the same change waits, and `timber promote --signed` is given a move of `stable` that `alice` signed
- **THEN** the record is refused naming `alice`, `chuck` and the head's revision as the change that waits, and nothing is appended

#### Scenario: Recorded once the change is signed

- **WHEN** the drive store then holds `chuck`'s signed policy over the head, and the move `alice` signed is recorded
- **THEN** `stable` moves, its head the move `alice` signed, and the answer names no change that waits

### Requirement: A walked chain counts a person's move through the counted approvers

The walk of a channel's attached chain SHALL count each attached person's
move through the channel's counted approvers, as each check does. A walked
person's move that a signer who is no counted approver signed SHALL count
for nothing, and nothing SHALL be appended
(`a-move-brings-a-channels-attached-chain-before-its-first-append`).

#### Scenario: An attached move by an approver of the head alone

- **WHEN** the drive store lacks `stable`'s chain, the claim attached to the index `stable`'s name names is a person's move `alice` signed, and `alice` is an approver at the head alone, whose change waits
- **THEN** the walk counts that claim for nothing, naming `alice` and the change that waits, and nothing is appended

## ADDED Requirements

### Requirement: A promotion that is refused is recorded

A promotion the core answers refused SHALL be recorded through the
drive store as a refusal of the act `promote`, naming the channel, its
component, the version, the revision of the policy, the refusing source
and its words verbatim. A drive store that cannot record it SHALL leave the
promotion's answer as it is, with the drive store's words beside it.

#### Scenario: A refused move back

- **WHEN** `stable` moved to `0.1.0` and then `0.2.0`, and `timber promote stable --back --from 0.1.0` is refused naming where `stable` is
- **THEN** the drive store records the refusal naming `stable`, its component and `0.1.0`, the version it was to move back to

#### Scenario: A refusal the drive store cannot record

- **WHEN** a promotion is refused naming a claim each version requires, and the drive store's record is faulted unreadable with the words `disk full`
- **THEN** the promotion answers its refusal naming that claim, with `disk full` beside it
