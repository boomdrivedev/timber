# promotion Specification

## Purpose
A promotion: one channel of a component moved to an accepted version
under the policy at the governed branch's landed head, signed by the
host's signer as one of the channel's promoters, held by the ledger
before the store, moved only from where its chain says it is, a wrong
move undone by a promotion back, and the channel read from its chain
alone (31, 33 to 35, 39, 101, 105).

## Requirements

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
- **THEN** the promotion is refused naming the provenance as the claim found wanting, nothing is appended to the ledger, the store is not written, and the keeper records the refusal

#### Scenario: A claim the channel requires is wanting

- **WHEN** the policy for `stable` requires a rebuild claim and the index carries none that counts
- **THEN** the promotion is refused naming the rebuild claim and the signers that may make it

#### Scenario: A version never published

- **WHEN** the version's name resolves to nothing in the store
- **THEN** the answer is absent naming the version, and nothing is written

#### Scenario: A channel of another component

- **WHEN** the repository declares `lib` and `web`, only `web` has a channel `edge`, and `edge` is promoted for `lib`
- **THEN** the answer is absent naming `edge` and `lib`, and nothing is read of the version or written

### Requirement: The promotion claim records the move

The promotion claim SHALL be about the index of the version moved to,
name the revision that version's tag names and no build identity, and
record the channel, the component, the version and index moved to, the
version and index moved from or that the channel was empty, the digest
of the promotion it follows or that it is the channel's first, who
asked and its kind, the revision the policy was read at and the digests
of the claims that satisfied it, and when (33, 39, 105, core.9).

#### Scenario: The claim read back

- **WHEN** a promotion of `stable` from 0.1.0 to 0.2.0 has been made
- **THEN** the chain's head is a promotion claim about 0.2.0's index naming `stable`, 0.1.0 and its index, the digest of the claim before it, the asker and its kind, `person`, the policy's revision, the counted claims and the time

#### Scenario: A claim that names no asker's kind

- **WHEN** the chain's head is a promotion claim made before the asker's kind, whose body names none
- **THEN** it is read naming no asker's kind, the channel is read at the version it moved to, and it counts for no move (`move-checks`)

### Requirement: The ledger holds the move before the store

A promotion SHALL append its claim to the channel's chain, naming the
head it read as predecessor, before it attaches the claim to the index
or moves the channel's name in the store; a promotion the ledger does
not hold SHALL write nothing to the store (33, 39, core.15). A store
write that fails after the append SHALL be reported beside the
promotion, which stands.

#### Scenario: The order of the writes

- **WHEN** a promotion is made over the fakes
- **THEN** the ledger's append comes before the store's attach, and the attach before the name's move

#### Scenario: The store cannot be written after the append

- **WHEN** the store's attach is unreadable after the ledger held the promotion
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
- **THEN** the answer is the ledger's refusal naming the new head, the ledger is asked to append once, and the store is not written

#### Scenario: A forked chain

- **WHEN** the channel's chain holds two claims naming one predecessor
- **THEN** the promotion is refused naming both claims, and nothing is appended or written

#### Scenario: A promotion to where the channel is

- **WHEN** a promotion names the version the channel's head is already at
- **THEN** the answer says the channel is there, nothing is appended, and the store is brought to the ledger

### Requirement: A wrong move is undone by a promotion back

A promotion back SHALL be a promotion to the version the head moved
from, judged and recorded as any other; the ledger SHALL hold both
moves, and the version left SHALL stay accepted and readable by digest
with every claim attached to it (34, 38, 94).

#### Scenario: S8, stable moved back

- **WHEN** `stable` moved from 0.1.0 to 0.2.0, and is then promoted back
- **THEN** the chain holds three promotions in order, `stable`'s name is at 0.1.0's index, and 0.2.0's index and its promotion claim are still read by digest

#### Scenario: Back from an empty or first move

- **WHEN** a promotion back is asked of a channel whose chain is empty or whose head moved from nothing
- **THEN** it is absent naming the version the channel moved from, and nothing is written

### Requirement: A bound channel takes only versions its bound channel held

Where the channel's policy binds it to another channel, a promotion
SHALL move it only to a version that is the subject of a promotion in
the bound channel's chain, whether or not the bound channel is still at
it; any other version SHALL be refused naming the bound channel, and
nothing SHALL be written (37, 83). A bound channel's chain read as last
read SHALL serve, since a chain only grows.

#### Scenario: A version the bound channel never held

- **WHEN** `stable` is bound to `beta` and a version `beta` was never promoted to is promoted to `stable`
- **THEN** it is refused naming `beta`, and nothing is appended

#### Scenario: A version the bound channel has since left

- **WHEN** `beta` was promoted to 0.2.0 and then to 0.3.0, and 0.2.0 is promoted to `stable`
- **THEN** `stable` moves to 0.2.0

### Requirement: The store is rewritten from the ledger

After every promotion, and when the channel is already where it was
asked to go, the store SHALL be brought to the channel's chain: each
claim of the chain not attached to the index it is about SHALL be
attached, and the channel's name SHALL be moved to the head's index,
so a store that disagrees with the ledger is rewritten from it and
never the other way (101, 106). Nothing SHALL be written to the store
from a chain read as last read.

#### Scenario: A claim missing from the store

- **WHEN** the chain holds a promotion whose claim is not attached to its index, and another promotion of the channel is made
- **THEN** the missing claim is attached to its index, and the ledger is not written but for the new promotion

#### Scenario: The channel's name moved elsewhere

- **WHEN** another writer has moved the channel's name in the store to another index
- **THEN** the name is moved back to the head's index and the answer reports the lost race naming that index

### Requirement: A channel is read from the ledger alone

The channel's state SHALL be answered from its chain through the ledger
seam alone: its head's version and index, the version it moved from,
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

- **WHEN** the ledger answers a channel's chain as last read, holding no claim, with the time of that read and its words
- **THEN** the answer is that the channel is empty, with that time and those words, and status shows it `empty, as last read` at that time with the words

### Requirement: Only an approver asks for a channel that names approvers

Where the channel's policy names approvers, a person's move of it SHALL
be asked by one of them: its signer, a key that stands for the person
until the passkey unit
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`), SHALL be
among them, or the promotion SHALL be refused naming the signer and the
approvers, before anything is signed
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`, C.10).
Where the policy names none, any signer `[signers]` lets claim a
promotion SHALL ask.

#### Scenario: An asker the policy does not name

- **WHEN** the policy for `stable` names `ops` as the one approver, and the host signing as `desk`, one of `stable`'s promoters, promotes a version `beta` has held
- **THEN** the promotion is refused naming `desk` and `ops`, and nothing is signed or appended

#### Scenario: A channel that names no approvers

- **WHEN** the policy for `stable` names no approvers, and the host signing as `desk`, which `[signers]` lets claim a promotion, promotes a version `beta` has held
- **THEN** `stable` moves, naming `desk` as who asked

### Requirement: A promotion finds its channel and resolves its version first

A promotion SHALL find the channel among the channels the policy lists
at the branch's landed head for its component, absent naming the
channel and the component where none is listed (125, 131); it SHALL
resolve the version's name in the store to its index before anything
else is read of it, and SHALL read the channel's policy at the branch's
landed head (3, 65, core.4, core.22).

#### Scenario: The version resolved before it is read

- **WHEN** `stable` is promoted to 0.2.0, whose name resolves to index `D`
- **THEN** the promotion resolves 0.2.0's name before reading anything of it, reads its claims from `D`, and reads `stable`'s policy at the landed head

### Requirement: The channel's name in the store is moved after the append

After the append, the channel's name in the store SHALL be moved from
the version the channel moved from to the version it moved to, a race
lost on it reported and repaired from the ledger (109).

#### Scenario: The name follows the chain

- **WHEN** `stable` is promoted from 0.1.0 to 0.2.0
- **THEN** after the ledger's append, `stable`'s name in the store is moved from 0.1.0's index to 0.2.0's

### Requirement: An append the ledger refuses is the answer, never retried

An append the ledger refuses as not after the head SHALL be the answer,
naming the head, SHALL be recorded as a refusal, and SHALL never be
retried (core.6, core.34).

#### Scenario: The ledger refuses the append

- **WHEN** the ledger refuses a promotion's append as not after the head, naming the head
- **THEN** the promotion answers that refusal naming the head, asks the ledger to append nothing more, and the keeper records the refusal with the ledger's words

### Requirement: A channel read as last read says when

Where the ledger answered the chain as last read, a channel's state
SHALL say when and carry the source's words, an empty channel as any
other (60 as amended at boomdrivedev/blueprints b64d367).

#### Scenario: A promoted channel read as last read

- **WHEN** the ledger answers `stable`'s chain as last read, holding two claims, with the time of that read and its words
- **THEN** the answer is `stable` at its head's version and index, with that time and those words

### Requirement: A refused promotion is recorded

A promotion the core answers refused SHALL be recorded through the
keeper as a refusal of the act `promote`, naming the channel, its
component, the version, the revision of the policy, the refusing source
and its words verbatim. A keeper that cannot record it SHALL leave the
promotion's answer as it is, with the keeper's words beside it.

#### Scenario: A refused move back

- **WHEN** `stable` moved to `0.1.0` and then `0.2.0`, and `timber promote stable --back --from 0.1.0` is refused naming where `stable` is
- **THEN** the keeper records the refusal naming `stable`, its component and `0.1.0`, the version it was to move back to

#### Scenario: A refusal the keeper cannot record

- **WHEN** a promotion is refused naming a claim each version requires, and the keeper's record is faulted unreadable with the words `disk full`
- **THEN** the promotion answers its refusal naming that claim, with `disk full` beside it

### Requirement: A promotion is a person's move

A promotion, `timber promote`, SHALL be a person's move
(`a-channel-move-is-signed-by-whoever-makes-it`): its claim SHALL be
signed by the host's signer, a key that stands for the person, and
SHALL name its asker's kind, `person`, and no cause. Its signer SHALL be
checked as a person's move's (`move-checks`) before anything is signed,
and one the channel's policy does not name for a person's move SHALL
refuse it naming the signer and who may sign. Nothing SHALL countersign
it.

#### Scenario: A person moves a given stable

- **WHEN** the policy writes no line under `stable` and lets `desk` claim a promotion, and the host signing as `desk` promotes a version `beta` has held
- **THEN** `stable` moves, its claim made by `desk`, naming `desk` as who asked, `person` as the asker's kind and no cause

#### Scenario: A host the policy does not let promote

- **WHEN** the channel names no approvers, and the host's signer is one `[signers]` holds with kinds that lack `promotion`
- **THEN** the promotion is refused naming the host's signer and the signers that may claim a promotion, and nothing is signed or appended

### Requirement: A move brings a chain the store lacks before its first append

Before its first append to a channel whose chain the keeper holds none
of while the channel's name in the store names an index, a move, the
policy's (`timber follow`) or a person's (`timber promote`), SHALL
append the chain walked back from that name through the promotion
claims attached to each index, each counted through the signers its
kind of move names (`move-checks`), as signed, in order, each after its
predecessor. A claim that does not count, or a fork, SHALL refuse the
move naming it.

#### Scenario: A chain from before the drive's store

- **WHEN** `stable` names no approvers, its name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `desk`, each naming `person` as its asker's kind, which `[signers]` lets claim a promotion, the keeper holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** `stable`'s chain holds the two claims as attached and then the new one, which names the claim to `0.2.0` as its predecessor

#### Scenario: A following channel's chain from before the drive's store

- **WHEN** `beta` follows each publish, its name in the store names `0.1.0`'s index, whose attached claim promotes `beta` to it signed by one of `beta`'s promoters, the keeper holds none of `beta`, and `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s chain holds the attached claim and then the policy's move to `0.2.0`, which names it as its predecessor

#### Scenario: An attached claim no signer of its kind made

- **WHEN** the walk meets a promotion claim attached to an index whose signer the channel's policy does not name for the claim's kind of move
- **THEN** the move is refused naming that claim and its signer, and the keeper appends nothing

#### Scenario: An attached person's move by a promoter who is no approver

- **WHEN** `stable` names `ops` as its one approver, and the walk meets an attached person's move of `stable` signed by `ci`, one of its promoters
- **THEN** the move is refused naming that claim and `ci`, and the keeper appends nothing

#### Scenario: An attached claim that names no asker's kind

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `gate`, which name no asker's kind and which `[signers]` still lets claim a promotion, the keeper holds none of `stable`, and a person promotes `stable` to `0.3.0`
- **THEN** the move is refused naming the claim to `0.1.0`, the chain's first, `gate` and that it names no asker's kind, and the keeper appends nothing

### Requirement: A walked chain is appended only with the move's own promotion

A move, the policy's or a person's, SHALL append a chain it walked from
the store's claims only once its own promotion is to be appended, or
the channel is at the version already; a move refused or answered
absent SHALL append none of it.

#### Scenario: A promotion refused after the walk

- **WHEN** `stable`'s name in the store names an index whose attached claims the keeper lacks, and a promotion of `stable` is refused naming where `stable` is, or answered absent naming a version never published
- **THEN** the keeper holds none of `stable`'s chain

#### Scenario: The policy's move refused after the walk

- **WHEN** `beta`'s name in the store names an index whose attached claims the keeper lacks, and `timber follow` is refused for `beta` naming a claim each version requires
- **THEN** the keeper holds none of `beta`'s chain

#### Scenario: A promotion to where the walked chain is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the keeper lacks, and `stable` is promoted to `0.1.0`
- **THEN** the promotion answers that `stable` is there, and the keeper holds the attached claim

### Requirement: A person's move of a channel an after makes is refused

A person's move asked of a channel an `after` makes SHALL be refused,
naming the channel and the installations it comes after, since only the
policy's move moves it, on their reports
(`an-after-channel-moves-only-to-what-every-environment-last-reported`,
37, 43, C.10, rule core.72). It SHALL be refused before the channel's
chain is read, with nothing signed or appended, whoever signs, among
them the channel's own promoters and approvers.

#### Scenario: Asked ahead of what first last reported

- **WHEN** `first` reported `0.4.0`, then was moved back and reported `0.3.0`, the policy's move moved `second` to `0.3.0`, and the host signing as one of `second`'s promoters asks `timber promote 0.4.0 --to second`
- **THEN** the promotion is refused naming `second` and `first`, nothing is appended, and `second` stays at `0.3.0`
