## MODIFIED Requirements

### Requirement: A promotion moves a channel to an accepted version

A promotion SHALL name one channel, one version of one component and
the branch whose landed head holds the policy. It SHALL move the channel only when the version's index carries an
acceptance claim that counts under the channel's policy (31, 9) and, in
the order the policy lists them, every claim the channel's policy
requires counts; otherwise it SHALL be refused naming the first claim
found wanting, and nothing SHALL be signed, appended or written but the
refusal's record (58, core.7).

#### Scenario: A version with every claim the channel requires

- **WHEN** a version's index carries the gate's acceptance and a rebuild claim by a second signer, and the policy for `stable` requires both
- **THEN** the promotion moves `stable` to that version, and the answer names the claims that satisfied the policy

#### Scenario: A version not accepted

- **WHEN** a version's index carries no acceptance claim by a signer the channel's policy names for acceptance
- **THEN** the promotion is refused naming acceptance as the claim found wanting, nothing is appended to the ledger, the store is not written, and the keeper records the refusal

#### Scenario: A claim the channel requires is wanting

- **WHEN** the policy for `stable` requires a rebuild claim and the index carries none that counts
- **THEN** the promotion is refused naming the rebuild claim and the signers that may make it

#### Scenario: A version never published

- **WHEN** the version's name resolves to nothing in the store
- **THEN** the answer is absent naming the version, and nothing is written

#### Scenario: A channel of another component

- **WHEN** the repository declares `lib` and `web`, only `web` has a channel `edge`, and `edge` is promoted for `lib`
- **THEN** the answer is absent naming `edge` and `lib`, and nothing is read of the version or written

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

### Requirement: An append the ledger refuses is the answer, never retried

An append the ledger refuses as not after the head SHALL be the answer,
naming the head, SHALL be recorded as a refusal, and SHALL never be
retried (core.6, core.34).

#### Scenario: The ledger refuses the append

- **WHEN** the ledger refuses a promotion's append as not after the head, naming the head
- **THEN** the promotion answers that refusal naming the head, asks the ledger to append nothing more, and the keeper records the refusal with the ledger's words

## ADDED Requirements

### Requirement: The gate brings a chain the store lacks before its first append

Before its first append to a channel whose chain the keeper holds none
of while the channel's name in the store names an index, the gate SHALL
append the chain walked back from that name through the promotion claims
attached to each index, each counted through a promoter the channel's
policy names, as signed, in order, each after its predecessor, for each
move the gate makes. A claim that does not count, or a fork, SHALL
refuse the promotion naming it.

#### Scenario: A chain from before the drive's store

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` by the gate's signer, the keeper holds none of `stable`, and the gate promotes `stable` to `0.3.0`
- **THEN** `stable`'s chain holds the two claims as attached and then the new one, which names the claim to `0.2.0` as its predecessor

#### Scenario: A following channel's chain from before the drive's store

- **WHEN** `beta` follows each publish, its name in the store names `0.1.0`'s index, whose attached claim promotes `beta` to it by the gate's signer, the keeper holds none of `beta`, and the gate accepts `0.2.0`
- **THEN** `beta`'s chain holds the attached claim and then the gate's promotion to `0.2.0`, which names it as its predecessor

#### Scenario: An attached claim no promoter made

- **WHEN** the walk meets a promotion claim attached to an index whose signer the channel's policy does not name as a promoter
- **THEN** the promotion is refused naming that claim and its signer, and the keeper appends nothing

### Requirement: A walked chain is appended only with the gate's own promotion

The gate SHALL append a chain it walked from the store's claims only
once its own promotion is to be appended, or the channel is at the
version already; a promotion refused or answered absent SHALL append
none of it.

#### Scenario: A promotion refused after the walk

- **WHEN** `stable`'s name in the store names an index whose attached claims the keeper lacks, and a promotion of `stable` is refused naming where `stable` is, or answered absent naming a version never published
- **THEN** the keeper holds none of `stable`'s chain

#### Scenario: A promotion to where the walked chain is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the keeper lacks, and `stable` is promoted to `0.1.0`
- **THEN** the promotion answers that `stable` is there, and the keeper holds the attached claim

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

- **WHEN** a promotion is refused naming acceptance, and the keeper's record is faulted unreadable with the words `disk full`
- **THEN** the promotion answers its refusal naming acceptance, with `disk full` beside it
