# Spec Delta

## MODIFIED Requirements

### Requirement: Status over the fakes

The status group SHALL hold status to 58, 60, 61 and 62: answered from
what the host keeps and what the keeper and the store answer, with no
signer or target asked, and nothing written but the host's copy.

#### Scenario: Status after a publish

- **WHEN** status is asked after a publish, in a world whose policy declares no installation
- **THEN** it answers the component, version, revision and index published with the notes the index names, byte for byte, no fake records a call after the publish's last, and no file of the record changes

#### Scenario: The record read with a file reader

- **WHEN** an entry of the host's record is read as plain JSON from its file
- **THEN** it names the component, version, revision, branch, index, store and the revisions the notes were rendered from, and nothing the store or git holds besides

#### Scenario: Nothing kept, and an entry that cannot be read

- **WHEN** status is asked with no record, and then with an entry that does not parse
- **THEN** the first is absent naming the directory, and the second unreadable naming the file

### Requirement: Promotion over the fakes

The promotion group SHALL hold the core's promotion over the fakes: S6 as
far as the keeper goes, a person's move of `stable` signed by a member
the policy names as its approver to a version carrying the claims each
version requires and a rebuild by a second signer the policy for
`stable` requires, the move in the chain before the store, the claim
attached to the index and `stable`'s name at it (33, 39, 101); S7 (35,
105); and S8 (34, 38). Each scenario SHALL cite the clauses it exercises.

#### Scenario: S6 over the fakes

- **WHEN** `chuck`, a member and the one approver the policy for `stable` names, signs a move of `stable` to a version whose index carries every claim each version requires and a second signer's rebuild claim the policy for `stable` requires, and the move is recorded
- **THEN** the keeper's append comes before every store write, the promotion claim is the one `chuck` signed, names its asker's kind `person`, no cause and no one who asked, and is attached to the index, and `stable`'s name resolves to it

#### Scenario: S7 over the fakes

- **WHEN** a promotion names `stable` at a version it has left
- **THEN** it is refused naming the version `stable` is at, and the keeper and the store are asked to write nothing

#### Scenario: S8 over the fakes

- **WHEN** `stable` is moved back to the version before
- **THEN** the chain holds both moves, and the newer version's index and claims are still read by digest

#### Scenario: The register after this unit

- **WHEN** the coverage check runs
- **THEN** 32, 33, 37, 38, 39, 41, 97, 101, 106 and 125 are cited and in no register entry

### Requirement: Promotion's refusals, its store and its reading over the fakes

The promotion group SHALL also hold over the fakes a bound channel taking
a version its bound channel held and since left, and refusing one it
never held (37, 83); a version wanting a claim each version or the
channel requires, and a signer the policy does not let move it, each
refused naming it and writing nothing (9, 31, 32, 58); a forked chain
refusing the promotion (105); the store rewritten from the chain (106);
and a channel read from its chain alone, the store asked
nothing (101, 60).

#### Scenario: A bound channel over the fakes

- **WHEN** `stable`, bound to `beta`, is promoted over the fakes to a version `beta` held and has since left, and then to one `beta` never held
- **THEN** the first moves `stable`, and the second is refused naming `beta`, with nothing written

#### Scenario: A claim each version requires wanting over the fakes

- **WHEN** `stable` is promoted over the fakes to a version that carries every claim the policy for `stable` requires and lacks one claim each version requires
- **THEN** the promotion is refused naming that claim, nothing is signed, appended or written, and the fake keeper records a refusal of the act `promote` naming `stable`

#### Scenario: A forked chain over the fakes

- **WHEN** the fake keeper answers `stable`'s chain with two claims naming one predecessor, and `stable` is promoted
- **THEN** the promotion is refused naming both claims, with nothing appended

### Requirement: Who may promote a given channel, over the fakes

The promotion group SHALL hold a person's move of a given channel that
names no approvers counted only where its signer is a member the policy
lets claim a promotion, refusing any other signer (32, 9), and a
person's move signed by a member the channel's approvers do not name
refused (32, 33). Each scenario SHALL cite the clauses it exercises.

#### Scenario: A host that is not the promoter

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, and `ci` claim its promotion, and a move of `stable` the host's key signed as `desk`, which the fake signer tells as no member, is recorded
- **THEN** the record is refused naming `desk`, with nothing appended

#### Scenario: A member that may not claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, alone claim its promotion, and `dana`, a member the fake signer tells, signs a move of `stable` to a version `beta` held, which is recorded
- **THEN** the record is refused naming `dana` and `chuck`, with nothing appended

### Requirement: The policy's move on a publish over the fakes

The policy's move's group, `follow`, SHALL hold the core's `timber
follow` of a version over the fakes, below its marker: a publish that
moves nothing, then the move of `beta` by one of its promoters, playing
S3 (32, 33, 39, 125, 131); and a version wanting a claim each version
requires, which moves nothing and is recorded, playing S5 (9, 28)
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: Nothing moves before the policy's move

- **WHEN** the suite publishes a version over the fakes and runs no `timber follow`
- **THEN** the fake keeper and the fake store record no promotion, no acceptance and no append, and `beta` is empty (`the-core-starts-nothing-after-an-offer-or-a-landing`)

#### Scenario: S3, a version a publish offered moves beta

- **WHEN** the suite publishes a version whose index carries every claim each version requires and every claim the policy for `beta` requires, each artifact's provenance made by `ci` in a run on the governed branch at the version's revision, then runs `timber follow` of it on a host signing as `ci`, one of `beta`'s promoters, in a run on that branch
- **THEN** the keeper's append comes before every store write, `beta`'s chain holds one promotion signed by `ci`, naming its asker `ci` and its cause the publish, the version's revision and the index its name resolved to, the claim is attached to that index and `beta`'s name resolves to it, every digest is as the publish answered, and no acceptance is attached anywhere

#### Scenario: S5, a version wanting a claim each version requires

- **WHEN** a version whose carried verdict was signed by a signer the policy does not name is published, and `timber follow` of it is run by one of `beta`'s promoters
- **THEN** `beta` does not move, the answer refuses `beta` naming the required verdict and the first artifact, the fake keeper records a refusal of the act `promote` naming `beta`, nothing is signed, appended or attached, and the version reads back by digest as it was offered

### Requirement: The suite's groups each end at a marker

The suite SHALL hold its scenarios in groups: one per seam of Part B,
one for the binding, and one per part of the core (version, publish,
verify, status, surfaces, follow, check, promotion, cache, record,
layouts). Each group SHALL end at a marker, and a later unit SHALL add
its scenarios below its group's marker and change no scenario above it.
A group with nothing yet SHALL exist with its marker.

#### Scenario: The policy's move's group and the checks' group

- **WHEN** the groups `follow` and `check` are listed
- **THEN** each has its marker in place, below `follow`'s are the scenarios playing S3, S5 and S9, below `check`'s are the one judgment's, between them they cite 28, 29, 30, 107 and 134, and none cites 25, 26, 27, 94, 95, 96, 108 or 130

#### Scenario: Every seam has a group

- **WHEN** the suite's groups are listed
- **THEN** there is one for each of the store, the build, the landing, the signer, the policy, a projection, a target and the keeper

### Requirement: The channels the policy gives and makes, over the fakes

The policy's move's and the promotion groups SHALL hold the core to the
channels the policy gives and makes: `timber follow` moving each auto
channel of the published component alone, one bound to another only to
what its bound channel held and after it, reading no channel from the
policy file, a prerelease moving only those that take prereleases (125,
131); and a person's
move counted through the approvers, or with none named the signers that
may claim a promotion (32, 33).

#### Scenario: beta of one component

- **WHEN** the fake policy lists `beta` of `lib` and of `web`, both auto, and `timber follow` is run for a version of `lib` a publish offered
- **THEN** `beta` of `lib` moves and `beta` of `web` does not, and the keeper holds one chain

#### Scenario: An auto channel bound to another

- **WHEN** the fake policy lists `beta` auto, `next` auto and bound to `beta`, and `stable` manual and bound to `beta`, and `timber follow` is run for a version a publish offered
- **THEN** `beta` moves, then `next` moves to the same index, and `stable` does not move and is not answered

#### Scenario: stable promoted by a signer the policy lets claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `desk` alone claim its promotion, and in one world a host signing as `desk` and in another one signing as `laptop` promotes a version `beta` has held
- **THEN** the first moves `stable` with a claim naming its asker `person`, and the second is refused naming `laptop` and `desk` with nothing appended

#### Scenario: A prerelease and the channels that follow

- **WHEN** the fake policy lists `edge` auto with prereleases and `nightly` auto with releases alone, and `timber follow` is run for a prerelease a publish offered
- **THEN** `edge` moves and `nightly` does not, and no acceptance is attached to the version

#### Scenario: An asker the approvers do not name

- **WHEN** the policy for `next` names `ci` as its promoter and `desk` as its one approver, and a host signing as `ci` promotes a version
- **THEN** the promotion is refused naming `ci` as the signer and `desk`, with nothing signed or appended

### Requirement: A person's move asked and recorded over the fakes

The promotion group SHALL hold over the fakes a person's move asked,
which signs, appends and attaches nothing, then signed by a member the
fake signer scripts and recorded, the envelope appended as made before
the store is written (33, 39, 101); and a signed move whose predecessor
is no longer the head, refused naming the head with nothing appended
(35, 105). Each scenario SHALL cite the clauses it exercises.

#### Scenario: Asked, signed and recorded

- **WHEN** a move of `stable` is asked over the fakes, the fake signer signs the answered move as `chuck`, scripted as a member, and the signed move is recorded
- **THEN** the ask asked the keeper and the store to write nothing; the record's append comes before every store write, and the chain's head is the envelope `chuck` signed, unchanged

#### Scenario: Recorded after another move

- **WHEN** two moves of `stable` are asked from one head, each signed by a member, and both are recorded in turn
- **THEN** the first moves `stable`, and the second is refused naming the first as the head, with nothing appended

### Requirement: A person's move signed by no member over the fakes

The promotion and apply groups SHALL hold over the fakes a person's
move signed by an identity the fake signer tells as no member, refused
at its record and at an apply of an installation on its channel, naming
the signer, with nothing appended and the target asked nothing (9, 32,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A key's person's move recorded

- **WHEN** a move of `stable` is asked over the fakes, signed by `desk`, an approver the fake signer tells as no member, and recorded
- **THEN** the record is refused naming `desk`, saying a person's move is signed by a member, and the keeper is asked to append nothing

#### Scenario: A key's person's move at an apply

- **WHEN** the fake keeper answers `stable`'s chain with a person's move `desk` signed at its head, and an installation on `stable` is applied
- **THEN** the apply is refused naming `desk`, and the fake target is asked nothing

### Requirement: The keeper's contract

The keeper's group SHALL hold a keeper to 120 to 122, and to 34, 35 and
105 as a keeper keeps them: promotions only appended, each after the
claim it names as predecessor, a stale predecessor refused naming the
head and the promotion, a fork reported and never chosen; to 125: two components'
channels of one name kept as two chains; and to 60 and 61 as C.13 and
C.14 keep them: a chain the keeper cannot reach answered as last read,
saying when, an empty chain as any other, and never appended to.

#### Scenario: A chain appended in order

- **WHEN** a first promotion is appended with no predecessor and a second naming the first
- **THEN** the chain answers both, in that order, to two readers alike

#### Scenario: A stale predecessor

- **WHEN** a promotion names as its predecessor a claim that is no longer the head
- **THEN** the append is refused naming the claim at the head and the promotion's digest, and the chain is unchanged

#### Scenario: A fork

- **WHEN** the rig holds two promotions naming one predecessor and the chain is read
- **THEN** the chain is refused naming both claims, and neither is chosen

#### Scenario: A channel with no promotion

- **WHEN** the chain of a channel never appended to is read
- **THEN** the keeper answers that none is held, not an error

#### Scenario: Two components' channels of one name

- **WHEN** a promotion of `beta` of `lib` is appended with no predecessor, then one of `beta` of `web` with no predecessor
- **THEN** both appends are held, and each chain answers its own claim alone

#### Scenario: A chain read as last read

- **WHEN** a chain is appended and read, the keeper is made unreachable, and the chain is read again
- **THEN** it answers the claims as read, a time no earlier than the first read, and the rig's words, and an append is unreadable with them

#### Scenario: An empty chain read as last read

- **WHEN** the chain of a channel never appended to is read, the keeper is made unreachable, and the chain is read again
- **THEN** it answers no claims, a time no earlier than the first read, and the rig's words, and not that none is held
