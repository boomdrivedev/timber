## ADDED Requirements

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

- **WHEN** `stable`'s name in the store names `0.2.0`'s index, its attached claims hold promotions to `0.1.0` and `0.2.0` signed by `gate`, which name no asker's kind and which `[signers]` still lets claim a promotion, the keeper holds none of `stable`, and a person promotes `stable` to `0.3.0`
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
naming the channel and the environments it comes after, since only the
policy's move moves it, on their reports
(`an-after-channel-moves-only-to-what-every-environment-last-reported`,
37, 43, C.10, rule core.72). It SHALL be refused before the channel's
chain is read, with nothing signed or appended, whoever signs, among
them the channel's own promoters and approvers.

#### Scenario: Asked ahead of what first last reported

- **WHEN** `first` reported `0.4.0`, then was moved back and reported `0.3.0`, the policy's move moved `second` to `0.3.0`, and the host signing as one of `second`'s promoters asks `timber promote 0.4.0 --to second`
- **THEN** the promotion is refused naming `second` and `first`, nothing is appended, and `second` stays at `0.3.0`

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
- **THEN** it is read as a host's move, and the channel is read at the version it moved to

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

## REMOVED Requirements

### Requirement: Only the gate's signer makes a promotion

**Reason**: No gate signs a move. A promotion is a person's move, signed
by the host's signer as a key that stands for the person, and the
channel's promoters sign the policy's moves
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: A person's move's signer is checked in `promotion`, "A
promotion is a person's move" and "Only an approver asks for a channel
that names approvers"; every move's signer in `move-checks`, "A move's
signer is one the channel's policy names for its kind"; the policy's
move's signer in `policy-moves`, "The policy's move is signed by one of
the channel's promoters".

### Requirement: The gate brings a chain the store lacks before its first append

**Reason**: No gate appends. Whichever move appends first, the policy's
or a person's, walks the chain the store holds.

**Migration**: `promotion`, "A move brings a chain the store lacks
before its first append".

### Requirement: A walked chain is appended only with the gate's own promotion

**Reason**: No gate appends. A walked chain goes in with the move's own
promotion, whichever move it is.

**Migration**: `promotion`, "A walked chain is appended only with the
move's own promotion".
