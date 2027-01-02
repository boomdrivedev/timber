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

- **WHEN** `[acceptance]` requires provenance by `laptop` of each version, and the version's index carries a promotion that `gate` signed and no provenance by `laptop`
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

### Requirement: A promotion reads the newest landing that is known

The landed head that `timber promote` reads SHALL be the governed branch's
newest landing, also where the clone's own branch is behind it. Where the
landing's remote does not answer, it SHALL be the newest that the clone last
read. The ask and the record SHALL then go on, and SHALL warn with the
remote's words and with the commit and the time that the policy is from, since
each apply judges the move again.

#### Scenario: A clone behind another's merge

- **WHEN** another clone landed a policy that adds the channel `preview`, and `timber promote 0.2.0 --to preview` runs in a clone whose own `main` lacks it
- **THEN** the move is judged by the newer policy, and `preview` is found

#### Scenario: A remote that does not answer

- **WHEN** the landing's remote does not answer, and `timber promote` asks a move or records a signed one
- **THEN** it goes on, and its warnings hold the remote's words and `The policy and its roots are from <commit>, read <time>. A newer one may have merged.`

#### Scenario: A pull, and then no remote

- **WHEN** a pull brought a landing that timber's own copy of the remote lacks, the clone's `main` holds a commit over it that never landed, the remote goes away, and `timber promote` runs
- **THEN** it goes on by the policy at the pulled landing, and its warning says `merged <time>`, the commit's, in place of `read <time>`

### Requirement: A promotion by a branch's policy moves that branch's own channel alone

Where a promotion is asked or recorded for another branch than the default one,
any channel but the branch's own SHALL be refused, naming whose it is, before
anything of the version is read
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).
`timber qualify` SHALL refuse it in the same words.

#### Scenario: A bolt's promotion of beta

- **WHEN** `timber promote 0.3.0 --to beta --branch bolt/x` runs
- **THEN** it is refused with `beta is main's channel. bolt/x may only put out its own preview.`, and nothing is asked of a member

### Requirement: A person moves a bolt's channel to that bolt's versions alone

A person's move of a channel that a pattern makes the own one of a bolt SHALL be
refused, when asked and when recorded, where its version is none of that bolt's:
by the default branch too, and though a policy writes the channel by hand. The
refusal SHALL name the channel, the bolt and the version
(`each-bolt-moves-an-alpha-channel-of-its-own@9f291fb4dcfd`).

#### Scenario: Main's version

- **WHEN** `main`'s policy writes `[channels."alpha/x"]` beside `[channels."alpha/*"]`, and `timber promote 0.3.0 --to alpha/x` runs for `main`
- **THEN** it is refused, saying that `alpha/x` is `bolt/x`'s own channel

#### Scenario: The bolt's version

- **WHEN** `timber promote 0.3.0-bolt.x.1 --to alpha/x` runs there
- **THEN** it is not refused for whose version it is

### Requirement: The promotion claim records the move

The promotion claim SHALL be about the index of the version moved to,
name the revision that version's tag names and no build identity, and
record the channel, the component, the version and index moved to and
from or that the channel was empty, the digest of the promotion it
follows or none, its asker's kind, the revision the policy was read at
and the claims that satisfied it, and when (33, 39, 105, core.9). Who
asked SHALL be the signer that its signature names, and no member of the
claim.

#### Scenario: The claim read back

- **WHEN** a person's move of `stable` from 0.1.0 to 0.2.0 has been recorded
- **THEN** the chain's head is a promotion claim about 0.2.0's index naming `stable`, 0.1.0 and its index, the digest of the claim before it, the asker's kind `person`, the policy's revision, the counted claims and the time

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

### Requirement: A wrong move is undone by a promotion back

A promotion back SHALL be a promotion to the version the head moved
from, recorded as any other; the chain SHALL hold both moves, and the
version left SHALL stay accepted and readable by digest with every claim attached to it (34, 38, 94).

#### Scenario: S8, stable moved back

- **WHEN** `stable` moved from 0.1.0 to 0.2.0, and is then promoted back
- **THEN** the chain holds three promotions in order, `stable`'s name is at 0.1.0's index, and 0.2.0's index and its promotion claim are still read by digest

#### Scenario: Back from an empty or first move

- **WHEN** a promotion back is asked of a channel whose chain is empty or whose head moved from nothing
- **THEN** it is absent naming the version the channel moved from, and nothing is written

### Requirement: A promotion to a version held before asks for approval alone

A person's promotion to a version that the channel held before, back or by
the version's name, SHALL ask for their approval and the version's own proof,
and for no suite, check or soak of the channel again (`move-checks`,
`stable-moves-once-every-requirement-of-its-policy-holds@b8d4b320848e`).

#### Scenario: Back once the soak ended

- **WHEN** `stable` requires a soak of `staging`, moved from `0.1.0` to `0.2.0`, a failed apply on `staging` then ended the soak, and `chuck` promotes `stable` back
- **THEN** the chain holds the move to `0.1.0`, which names no claim of the channel's own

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

### Requirement: A person's move of a channel that names teams is refused

Where the channel's policy names teams as its approvers, timber reads no
team's members, so a person's move of it SHALL be refused, asked or
recorded, naming the channel and the teams, before anything is appended
(`a-gate-counts-an-approval-only-from-its-teams`, C.10). Where it names
none, a member that may claim a promotion SHALL sign
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`), and any
other signer SHALL be refused naming who may sign.

#### Scenario: A channel that names a team

- **WHEN** the policy for `stable` names the team `@release` as its approvers, and `timber promote --signed` is given a move of `stable` that `chuck`, a member that may claim a promotion, signed
- **THEN** the record is refused naming `stable` and `@release`, and nothing is appended

#### Scenario: An asker the policy does not name

- **WHEN** the policy for `stable` names no approvers and lets `chuck` alone among members sign a person's move of it, and `timber promote --signed` is given a move of `stable` that `dana` signed
- **THEN** the record is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A channel that names no approvers

- **WHEN** the policy for `stable` names no approvers, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `dana`, a member that may claim a promotion, signed
- **THEN** `stable` moves, its head the move `dana` signed

### Requirement: A promotion finds its channel and its version's record first

A promotion SHALL find the channel among the channels the policy lists
at the branch's landed head for its component, absent naming the
channel and the component where none is listed (125, 131). Asked, it
SHALL take the version's index and store from its record
(`version-stores`) before anything else is read of it; recorded, it SHALL
judge the index the signed move names. Each SHALL read the channel's
policy at the branch's landed head (3, 65, core.4, core.22).

#### Scenario: The version resolved before it is read

- **WHEN** a move of `stable` to 0.2.0, whose record names index `D` in the store `first`, is asked
- **THEN** the ask reads 0.2.0's record before reading anything of it, reads its claims from `D` in `first`, and reads `stable`'s policy at the landed head

#### Scenario: A signed move of a channel the policy no longer lists

- **WHEN** `timber promote --signed` is given a move of `edge` a member signed, and the policy at the landed head lists no `edge` for its component
- **THEN** the answer is absent naming `edge` and the component, and nothing is appended

### Requirement: The channel's name in the store is moved after the append

After the append, and for a person's move once it counts for good, the
channel's name SHALL be moved, in the store that
the record of the version it moved to names (`version-stores`), from
where that store names it to the version it moved to, a race lost on it
reported and repaired from the promotion chain (109).

#### Scenario: The name follows the chain

- **WHEN** `stable` is promoted from 0.1.0 to 0.2.0, each recorded in one store, and the move counts for good
- **THEN** after the drive store's append, `stable`'s name in that store is moved from 0.1.0's index to 0.2.0's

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

### Requirement: A promotion is a person's move

A promotion, `timber promote`, SHALL be a person's move
(`a-channel-move-is-signed-by-whoever-makes-it`): asked, it answers the
move to sign; recorded, the claim SHALL be the one a member signed,
naming `person` and no cause. Its signer SHALL be
checked as a person's move's (`move-checks`) before anything is
appended. No host key and no key service SHALL sign it, and nothing
SHALL countersign it (`only-the-gate-accepts-or-promotes`).

#### Scenario: A person moves a given stable

- **WHEN** the policy writes no line under `stable` and lists `chuck` as a member that may claim a promotion, and `chuck` signs the move `timber promote` asked of a version `beta` has held
- **THEN** `timber promote --signed` moves `stable`, its claim the one `chuck` signed, naming `person` as the asker's kind and no cause

#### Scenario: A host the policy does not let promote

- **WHEN** the channel names no approvers, and `timber promote --signed` is given a move of `stable` the host's own key signed, a signer `[signers]` lets claim a promotion
- **THEN** it is refused naming the host's signer, saying a person's move is signed by a member, and nothing is appended

### Requirement: A move brings a chain the store lacks before its first append

Before its first append to a channel whose chain the drive store lacks
while the channel's name in the store names an index, a move, the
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

- **WHEN** `stable` names no approvers and lets `ops` alone among members sign a person's move of it, and the walk meets an attached person's move of `stable` signed by `ci`, one of its promoters
- **THEN** the move is refused naming that claim and `ci`, and the drive store appends nothing

### Requirement: A walked move is held to the checks that its channel required

The walk of a channel's attached chain SHALL hold each move to every
check that the policy it names required of its version, a result it
counted still counting. One not met SHALL refuse the walk, naming the
claim and each check. A person's move to a version that an earlier
walked claim moved to SHALL be asked no check
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: A walked move whose version lacks a check

- **WHEN** `stable` requires `cli:test-tools`, the drive store lacks `stable`'s chain, its attached claim moved it to `0.1.0`, at whose revision no result of that check is recorded, and a person promotes `stable` to `0.2.0`
- **THEN** the move is refused naming that claim, `0.1.0` and the missing check, and the drive store appends nothing

#### Scenario: A check required since

- **WHEN** the walked claim names a policy that required no check of `stable`, and the head's policy requires `cli:test-tools`
- **THEN** the walk asks no check of that claim, and the move brings it

#### Scenario: A walked move back

- **WHEN** the attached claims moved `stable` to `0.1.0`, to `0.2.0` and back to `0.1.0`, the last a person's, and the first two met each check
- **THEN** the last is asked no check, and the move brings all three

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

### Requirement: A person's move is asked before it is signed

`timber promote` asked for a version and a channel, or back, SHALL check
the move as every check does, but for its signature, and SHALL answer
the move for a member to sign: the promotion claim, naming `person` and
no cause, and the statement a member signs. It SHALL
sign nothing, and SHALL append and write nothing but a refusal's record
or, asked to where the channel is, the chain it walked
(`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: stable asked

- **WHEN** `stable` is at `0.1.0`, `chuck` is its approver, and `timber promote 0.2.0 --to stable` runs for a version `beta` has held
- **THEN** the answer is the move of `stable` from `0.1.0` to `0.2.0`, naming the head as its predecessor, the policy's revision and the claims that satisfied it, and the statement to sign; nothing is signed, appended or attached, and `stable`'s name does not move

#### Scenario: Asked twice

- **WHEN** `timber promote 0.2.0 --to stable` runs twice with nothing between
- **THEN** both answers name the same move, but for the moment each was asked, and the chain holds nothing new

### Requirement: A move of a channel to a bolt's version says so before it is signed

A person's move asked by the default branch's policy, of a bolt's version to a
channel that no channel pattern gives a bolt, SHALL say in one line, beside the
move to sign, that the version is that bolt's and the channel the default
branch's. It SHALL refuse nothing for it.

#### Scenario: A bolt's version to stable

- **WHEN** `timber promote 0.3.0-bolt.x.1 --to stable` is asked on `main`, and the version meets what `stable` requires
- **THEN** the answer is the move to sign, and one warning names 0.3.0-bolt.x.1, the bolt `x`, and `stable` as `main`'s channel

#### Scenario: A release to stable

- **WHEN** `timber promote 0.3.0 --to stable` is asked on `main`
- **THEN** no warning names a bolt

### Requirement: A person's move asked to where the channel is brings its chain

The ask of a person's move to the version its channel is at SHALL sign
nothing and SHALL answer that the channel is there, bringing the chain
the store's claims project to the drive store and the store after it, as a
move to where its channel is brings them.

#### Scenario: Asked to where the channel is

- **WHEN** `stable`'s name in the store names `0.1.0`'s index, whose attached claim the drive store lacks, and `timber promote 0.1.0 --to stable` runs
- **THEN** the answer is that `stable` is at `0.1.0`, nothing is signed, and the drive store holds the attached claim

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
- **THEN** the chain's head is that envelope byte for byte, `stable` names `0.2.0` once the move counts for good, and the host's signer signed nothing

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
- **THEN** `timber promote --signed` with `chuck`'s move is refused naming `dana`'s move as the head, the drive store is asked to append nothing, and `stable` stays at `0.3.0`

### Requirement: A signed move is judged at the landed head when it is recorded

The record of a signed move SHALL judge the version under the policy at
the governed branch's landed head when it is recorded, whatever revision
the move's body names, and SHALL refuse it naming the claim found
wanting (65, `the-policy-is-read-from-a-landed-revision`).

#### Scenario: A policy landed between the ask and the record

- **WHEN** `chuck` signs a move of `stable` to `0.2.0` asked at one revision, and the branch then lands a revision whose policy for `stable` requires a review `0.2.0` does not carry
- **THEN** `timber promote --signed` is refused naming the review, and nothing is appended

### Requirement: A signed person's move that names a cause is refused

The record of a signed person's move that names a cause SHALL be refused
naming it, before its channel is found, and nothing SHALL be appended,
since a person's move follows the member who signed it
(`the-asker-of-a-promotion-is-a-signer-the-gate-verified`).

#### Scenario: A member's move that names a cause

- **WHEN** `timber promote --signed` is given a move of `stable` that `chuck`, its approver, signed, which names a publish as its cause
- **THEN** it is refused naming the cause, saying a person's move names none, and nothing is appended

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
