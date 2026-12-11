# Spec Delta

## ADDED Requirements

### Requirement: A person's move is asked before it is signed

`timber promote` asked for a version and a channel, or back, SHALL check
the move as every check does, but for its signature, and SHALL answer
the move for a member to sign: the promotion claim, naming `person`, no
cause and no one who asked, and the statement a member signs. It SHALL
sign nothing, and SHALL append and write nothing but a refusal's record
or, asked to where the channel is, the chain it walked
(`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: stable asked

- **WHEN** `stable` is at `0.1.0`, `chuck` is its approver, and `timber promote 0.2.0 --to stable` runs for a version `beta` has held
- **THEN** the answer is the move of `stable` from `0.1.0` to `0.2.0`, naming the head as its predecessor, the policy's revision and the claims that satisfied it, and the statement to sign; nothing is signed, appended or attached, and `stable`'s name does not move

#### Scenario: Asked twice

- **WHEN** `timber promote 0.2.0 --to stable` runs twice with nothing between
- **THEN** both answers name the same move, but for the moment each was asked, and the chain holds nothing new

### Requirement: A person's move asked to where the channel is brings its chain

The ask of a person's move to the version its channel is at SHALL sign
nothing and SHALL answer that the channel is there, bringing the chain
the store's claims project to the ledger and the store after it, as a
move to where its channel is brings them.

#### Scenario: Asked to where the channel is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the keeper lacks, and `timber promote 0.1.0 --to stable` runs
- **THEN** the answer is that `stable` is at `0.1.0`, nothing is signed, and the keeper holds the attached claim

### Requirement: A channel no member may move is refused when asked

The ask of a person's move SHALL be refused, before anything of the
version is read, where the channel names no approvers and the policy
lists no member that may claim a promotion, naming the channel, since
no signature of that move would count (C.10).

#### Scenario: A policy that lists no member

- **WHEN** the policy lists `main`, a workflow, as its one signer that may claim a promotion, and `timber promote 0.2.0 --to stable` runs
- **THEN** it is refused naming `stable`, saying no member may sign a person's move of it, and nothing is read of `0.2.0`

### Requirement: A signed move is recorded as its member made it

`timber promote --signed` SHALL take a move a member signed, check it as
every check does, its signer told through the channel's approvers, and
then append its envelope to the chain as made, before the store is
written, never signing it again or adding a signature
(`timber-signs-only-what-its-own-party-observed`, 33). Nothing SHALL
countersign it.

#### Scenario: chuck's yes recorded

- **WHEN** `chuck` signs the move `timber promote 0.2.0 --to stable` answered, and `timber promote --signed` is given it
- **THEN** the chain's head is that envelope byte for byte, `stable` names `0.2.0`, and the host's signer signed nothing

#### Scenario: A signed move changed after signing

- **WHEN** `timber promote --signed` is given a move `chuck` signed, whose payload was changed after it was signed
- **THEN** it is refused naming `stable`'s approvers, and nothing is appended

### Requirement: A signed move whose predecessor is no longer the head is refused

The record of a signed move SHALL count it only where the predecessor
it names is the chain's head when it is recorded, or it names none and
the chain is empty; otherwise it SHALL be refused naming the head, never
retried, and the member SHALL sign a move asked again (35, 105,
`a-promotion-is-appended-only-after-its-predecessor-is-the-head`).

#### Scenario: Another move got there first

- **WHEN** `chuck` signed a move of `stable` from `0.1.0`, and before it is recorded `dana`'s move of `stable` to `0.3.0` is recorded
- **THEN** `timber promote --signed` with `chuck`'s move is refused naming `dana`'s move as the head, the ledger is asked to append nothing, and `stable` stays at `0.3.0`

### Requirement: A signed move is judged at the landed head when it is recorded

The record of a signed move SHALL judge the version under the policy at
the governed branch's landed head when it is recorded, whatever revision
the move's body names, and SHALL refuse it naming the claim found
wanting (65, `the-policy-is-read-from-a-landed-revision`).

#### Scenario: A policy landed between the ask and the record

- **WHEN** `chuck` signs a move of `stable` to `0.2.0` asked at one revision, and the branch then lands a revision whose policy for `stable` requires a review `0.2.0` does not carry
- **THEN** `timber promote --signed` is refused naming the review, and nothing is appended

### Requirement: A signed move whose body names its asker is refused

The record of a signed move whose body names a cause or one who asked
SHALL be refused naming each it names, before its channel is found, and
nothing SHALL be appended, since a person's move's asker is the member
its signature names
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`).

#### Scenario: A member's move that names who asked

- **WHEN** `timber promote --signed` is given a move of `stable` that `chuck`, its approver, signed, whose body names `chuck` as who asked
- **THEN** it is refused naming `chuck` as the one the body says asked, saying a person's move names no cause and no one who asked, and nothing is appended

#### Scenario: A member's move that names a cause

- **WHEN** `timber promote --signed` is given a move of `stable` that `chuck`, its approver, signed, whose body names a publish as its cause
- **THEN** it is refused naming the cause, saying a person's move names no cause and no one who asked, and nothing is appended

## MODIFIED Requirements

### Requirement: The promotion claim records the move

The promotion claim SHALL be about the index of the version moved to,
name the revision that version's tag names and no build identity, and
record the channel, the component, the version and index moved to and
from or that the channel was empty, the digest of the promotion it
follows or none, its asker's kind and, but for a person's move, who
asked, the revision the policy was read at and the claims that
satisfied it, and when (33, 39, 105, core.9).

#### Scenario: The claim read back

- **WHEN** a person's move of `stable` from 0.1.0 to 0.2.0 has been recorded
- **THEN** the chain's head is a promotion claim about 0.2.0's index naming `stable`, 0.1.0 and its index, the digest of the claim before it, the asker's kind `person` and no one who asked, the policy's revision, the counted claims and the time

#### Scenario: A claim that names no asker's kind

- **WHEN** the chain's head is a promotion claim made before the asker's kind, whose body names none
- **THEN** it is read naming no asker's kind, the channel is read at the version it moved to, and it counts for no move (`move-checks`)

### Requirement: Only an approver asks for a channel that names approvers

Where the channel's policy names approvers, a person's move of it SHALL
be signed by one of them, a member under a root the policy names
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`), or its
record SHALL be refused naming the signer and the approvers, before
anything is appended
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`, C.10).
Where the policy names none, any member it lets claim a promotion SHALL
sign.

#### Scenario: An asker the policy does not name

- **WHEN** the policy for `stable` names `chuck` as the one approver, and `timber promote --signed` is given a move of `stable` that `dana`, a member that may claim a promotion, signed
- **THEN** the record is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A channel that names no approvers

- **WHEN** the policy for `stable` names no approvers, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `dana`, a member that may claim a promotion, signed
- **THEN** `stable` moves, its head the move `dana` signed

### Requirement: A promotion is a person's move

A promotion, `timber promote`, SHALL be a person's move
(`a-channel-move-is-signed-by-whoever-makes-it`): asked, it answers the
move to sign; recorded, the claim SHALL be the one a member signed,
naming `person`, no cause and no one who asked. Its signer SHALL be
checked as a person's move's (`move-checks`) before anything is
appended. No host key and no key service SHALL sign it, and nothing
SHALL countersign it (`only-the-gate-accepts-or-promotes`).

#### Scenario: A person moves a given stable

- **WHEN** the policy writes no line under `stable` and lists `chuck` as a member that may claim a promotion, and `chuck` signs the move `timber promote` asked of a version `beta` has held
- **THEN** `timber promote --signed` moves `stable`, its claim the one `chuck` signed, naming `person` as the asker's kind and no cause

#### Scenario: A host the policy does not let promote

- **WHEN** the channel names no approvers, and `timber promote --signed` is given a move of `stable` the host's own key signed, a signer `[signers]` lets claim a promotion
- **THEN** it is refused naming the host's signer, saying a person's move is signed by a member, and nothing is appended

### Requirement: A promotion finds its channel and resolves its version first

A promotion SHALL find the channel among the channels the policy lists
at the branch's landed head for its component, absent naming the
channel and the component where none is listed (125, 131). Asked, it
SHALL resolve the version's name in the store to its index before
anything else is read of it; recorded, it SHALL judge the index the
signed move names. Each SHALL read the channel's policy at the branch's
landed head (3, 65, core.4, core.22).

#### Scenario: The version resolved before it is read

- **WHEN** a move of `stable` to 0.2.0, whose name resolves to index `D`, is asked
- **THEN** the ask resolves 0.2.0's name before reading anything of it, reads its claims from `D`, and reads `stable`'s policy at the landed head

#### Scenario: A signed move of a channel the policy no longer lists

- **WHEN** `timber promote --signed` is given a move of `edge` a member signed, and the policy at the landed head lists no `edge` for its component
- **THEN** the answer is absent naming `edge` and the component, and nothing is appended
