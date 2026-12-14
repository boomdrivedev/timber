## RENAMED Requirements

- FROM: `### Requirement: The keeper's contract`
- TO: `### Requirement: The drive store's contract`

- FROM: `### Requirement: The keeper's group holds the records`
- TO: `### Requirement: The drive store's group holds the records`

- FROM: `### Requirement: The keeper's group holds each publish's link`
- TO: `### Requirement: The drive store's group holds each publish's link`

- FROM: `### Requirement: The keeper's group holds each installation's address`
- TO: `### Requirement: The drive store's group holds each installation's address`

- FROM: `### Requirement: The keeper's group holds each channel's gate`
- TO: `### Requirement: The drive store's group holds each channel's gate`

- FROM: `### Requirement: The keeper's group holds signed policies`
- TO: `### Requirement: The drive store's group holds signed policies`

## REMOVED Requirements

### Requirement: timber's store for a drive runs the keeper's group

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

### Requirement: The publish group holds the policy a landing declares

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

## MODIFIED Requirements

### Requirement: The drive store's contract

The drive store's group SHALL hold a drive store to 120 to 122, and to 34, 35 and
105 as a drive store keeps them: promotions only appended, each after the
claim it names as predecessor, a stale predecessor refused naming the
head and the promotion, a fork reported and never chosen; to 125: two components'
channels of one name kept as two chains; and to 60 and 61 as C.13 and
C.14 keep them: a chain the drive store cannot reach answered as last read,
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
- **THEN** the drive store answers that none is held, not an error

#### Scenario: Two components' channels of one name

- **WHEN** a promotion of `beta` of `lib` is appended with no predecessor, then one of `beta` of `web` with no predecessor
- **THEN** both appends are held, and each chain answers its own claim alone

#### Scenario: A chain read as last read

- **WHEN** a chain is appended and read, the drive store is made unreachable, and the chain is read again
- **THEN** it answers the claims as read, a time no earlier than the first read, and the rig's words, and an append is unreadable with them

#### Scenario: An empty chain read as last read

- **WHEN** the chain of a channel never appended to is read, the drive store is made unreachable, and the chain is read again
- **THEN** it answers no claims, a time no earlier than the first read, and the rig's words, and not that none is held

### Requirement: The binding

The binding's group SHALL hold the binding to 92, and SHALL hold the
suite itself to 93 by running a seam's group over a profile that breaks
its contract and finding it reported as failed.

#### Scenario: One of each, and any number of projections and targets

- **WHEN** one store, build, landing, policy and drive store, two signers, two projections and two targets are bound
- **THEN** each projection is found by its ecosystem and each target by its profile

#### Scenario: A broken profile fails the suite

- **WHEN** the store's group runs over a store that holds other bytes under a digest
- **THEN** the run fails, reported as that profile's failure

### Requirement: S1 over the fakes

The publish group SHALL play S1 over the fakes, an in-memory store and
a git history: a landed revision with two outputs and a landing
verdict naming their build is published.

#### Scenario: S1, a landed revision published

- **WHEN** a revision landed with a verdict naming its build is published, its two outputs read from the build and packed
- **THEN** both artifacts carry the version history derives, the index is put after both artifacts and their claims and names the revision, each artifact has one provenance in the host's identity naming the revision and build identity with the landing's verdict carried unchanged, each artifact's name by its ecosystem, name and version is made at the index before the version's name is, the answer names every digest and where each claim is attached, and nothing else moved: no other name, no drive store append and no target call

### Requirement: Status over the fakes

The status group SHALL hold status to 58, 60, 61 and 62: answered from
what the host keeps and what the drive store and the store answer, with no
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
far as the drive store goes, a person's move of `stable` signed by a member
the policy names as its approver to a version carrying the claims each
version requires and a rebuild by a second signer the policy for
`stable` requires, the move in the chain before the store, the claim
attached to the index and `stable`'s name at it (33, 39, 101); S7 (35,
105); and S8 (34, 38). Each scenario SHALL cite the clauses it exercises.

#### Scenario: S6 over the fakes

- **WHEN** `chuck`, a member and the one approver the policy for `stable` names, signs a move of `stable` to a version whose index carries every claim each version requires and a second signer's rebuild claim the policy for `stable` requires, and the move is recorded
- **THEN** the drive store's append comes before every store write, the promotion claim is the one `chuck` signed, names its asker's kind `person`, no cause and no one who asked, and is attached to the index, and `stable`'s name resolves to it

#### Scenario: S7 over the fakes

- **WHEN** a promotion names `stable` at a version it has left
- **THEN** it is refused naming the version `stable` is at, and the drive store and the store are asked to write nothing

#### Scenario: S8 over the fakes

- **WHEN** `stable` is moved back to the version before
- **THEN** the chain holds both moves, and the newer version's index and claims are still read by digest

#### Scenario: The register after this unit

- **WHEN** the coverage check runs
- **THEN** 32, 33, 37, 38, 39, 41, 97, 101, 106 and 125 are cited and in no register entry

### Requirement: Apply over the fakes

A core group, apply, SHALL run the core's apply over the fakes, one
scenario per requirement of `installation-apply`: the head's move
checked, its signer, where it moves from, a bound channel's history
and its claims, before the target is asked anything; each check that
fails; an empty channel; an unbound profile; an installation already at
the head. They SHALL cite 9, 31, 35, 37, 40, 42, 88, 90 and 136 as each
exercises them (`a-reconciler-verifies-before-every-apply`; rules
core.29, core.33).

#### Scenario: The head applied after its claims are judged

- **WHEN** an installation follows `beta`, whose head was signed by one of `beta`'s promoters asking `ci` for a publish, moves from where its predecessor moved to, and names an index carrying every claim each version requires and every claim the policy for `beta` requires, and the fake target runs another digest
- **THEN** the fake target records one apply of that index and version, after the claims were read, the answer names them, and no chain is appended to

#### Scenario: A wanting claim stops the apply

- **WHEN** the policy for the channel requires a claim the head's index lacks, and in another world the head's index lacks a claim each version requires
- **THEN** each apply is refused naming that claim, and the fake target records no apply

#### Scenario: S9, a stolen build key's move stops the apply

- **WHEN** the head of `beta`'s chain is a promotion asking `ci` signed by `box`, a build host's key the policy lets claim provenance alone
- **THEN** the apply is refused naming `box` and `beta`'s promoters, the fake target is asked nothing, and the fake drive store records a refusal of the act `apply`

#### Scenario: A head that moves from elsewhere stops the apply

- **WHEN** the head of `beta`'s chain names an index it moves from other than the one its predecessor moved to
- **THEN** the apply is refused naming the index the head should move from and the one it names, the fake target is asked nothing, and the fake drive store records a refusal of the act `apply`

#### Scenario: A head its bound channel never held stops the apply

- **WHEN** an installation follows `stable`, bound to `beta`, and the head of `stable`'s chain, signed by a signer its kind names and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the fake target is asked nothing, and the fake drive store records a refusal of the act `apply`

### Requirement: Status's channels over the fakes, beside the installations

The status group SHALL hold status's channels to 31, 36, 58 to 61, 63,
101 and 131 over the fakes, below its marker, each scenario asking the
landing, the policy and the drive store, the store only for an installation's
reports, and writing nothing but the host's copy: every channel at its
version or empty; S10 for the channels; one chain unreadable and one
forked beside a channel shown; and S12 for the channels.

#### Scenario: Every channel at its version or empty

- **WHEN** the fake policy declares `beta` and `stable` of the world's component and no installation, and the fake drive store holds two promotions of `stable`
- **THEN** status names `beta` empty and `stable` at its head's version with both promotions newest first, and the store, signer and targets record no call

#### Scenario: S10 for status

- **WHEN** the fake store faults every operation, the fake drive store is made unreachable after one answer, and status is asked
- **THEN** each channel is shown as last read with its time and the drive store's words, no part is refused, and the store records no write

#### Scenario: One channel's answer beside another's

- **WHEN** the fake drive store's chain is faulted unreadable once with the words `connection reset` and another channel is forked
- **THEN** the first channel asked is unreadable carrying `connection reset`, the forked one refused naming both claims, and every other channel shown

#### Scenario: S12 for the channels

- **WHEN** status is asked, the host's record is deleted, and status is asked again
- **THEN** the channels' part of both answers is equal, and after a rebuild so is the record's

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
- **THEN** the promotion is refused naming that claim, nothing is signed, appended or written, and the fake drive store records a refusal of the act `promote` naming `stable`

#### Scenario: A forked chain over the fakes

- **WHEN** the fake drive store answers `stable`'s chain with two claims naming one predecessor, and `stable` is promoted
- **THEN** the promotion is refused naming both claims, with nothing appended

### Requirement: The drive store's group holds the records

The drive store's group SHALL hold a drive store to its records: a publish, a
report, a refusal and a policy each answered held and read back as
given, a record given twice held once, a policy held once only where
the newest declares the same, the publishes of one component answered
apart from another's, and an installation's reports answered with their
indexes and envelopes as signed.

#### Scenario: A report recorded and read back

- **WHEN** a report of `srv` is recorded, then recorded again, and the reports of `srv` are asked
- **THEN** one report is answered, with its index and its envelope byte for byte

#### Scenario: Publishes of two components

- **WHEN** a publish of `lib` and one of `web` are recorded, and the publishes of `web` are asked
- **THEN** the publish of `web` is answered alone

#### Scenario: A policy recorded and read back

- **WHEN** a policy declaring `srv` of `lib`, following `beta` and applied by `{ kind = "timber/apply" }`, is recorded, then recorded again for a later revision, and the policies are asked
- **THEN** one policy is answered, naming the first revision, `srv`, `beta` and `{ "kind": "timber/apply" }` as given

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B whose channel `eu` comes after `us`, then A again
- **THEN** the policies answer A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** a drive store holding no policy records one declaring no installation and no channel
- **THEN** the record answers held, and the policies are absent

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the drive store is made unreachable, and the same policy is recorded again
- **THEN** the record answers held, and the drive store holds the policy twice once it is read again

### Requirement: The policy's move on a publish over the fakes

The policy's move's group, `follow`, SHALL hold the core's `timber
follow` of a version over the fakes, below its marker: a publish that
moves nothing, then the move of `beta` by one of its promoters, playing
S3 (32, 33, 39, 125, 131); and a version wanting a claim each version
requires, which moves nothing and is recorded, playing S5 (9, 28)
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: Nothing moves before the policy's move

- **WHEN** the suite publishes a version over the fakes and runs no `timber follow`
- **THEN** the fake drive store and the fake store record no promotion, no acceptance and no append, and `beta` is empty (`the-core-starts-nothing-after-an-offer-or-a-landing`)

#### Scenario: S3, a version a publish offered moves beta

- **WHEN** the suite publishes a version whose index carries every claim each version requires and every claim the policy for `beta` requires, each artifact's provenance made by `ci` in a run on the governed branch at the version's revision, then runs `timber follow` of it on a host signing as `ci`, one of `beta`'s promoters, in a run on that branch
- **THEN** the drive store's append comes before every store write, `beta`'s chain holds one promotion signed by `ci`, naming its asker `ci` and its cause the publish, the version's revision and the index its name resolved to, the claim is attached to that index and `beta`'s name resolves to it, every digest is as the publish answered, and no acceptance is attached anywhere

#### Scenario: S5, a version wanting a claim each version requires

- **WHEN** a version whose carried verdict was signed by a signer the policy does not name is published, and `timber follow` of it is run by one of `beta`'s promoters
- **THEN** `beta` does not move, the answer refuses `beta` naming the required verdict and the first artifact, the fake drive store records a refusal of the act `promote` naming `beta`, nothing is signed, appended or attached, and the version reads back by digest as it was offered

### Requirement: S9 over the fakes

The policy's move's group SHALL play S9 over the fakes: a build host's
key that offers a version moves no channel, by its publish, by `timber
follow` or by `timber promote`, each move refused naming who may sign
before anything is signed, and what it offered stays readable by digest
(9, 20, 32, `offering-is-never-trusting`). The apply group SHALL play
its part at an apply.

#### Scenario: A publish alone

- **WHEN** a build host publishes a version over the fakes
- **THEN** the answer offers the version, names no gate and moves no channel, and the fake drive store records no append

#### Scenario: A build host's key runs the policy's move

- **WHEN** a host signing as `box`, the build host's key and none of `beta`'s promoters, runs `timber follow` of a version it offered
- **THEN** `beta` is refused naming `box` and `beta`'s promoters, nothing is signed, appended or attached, and the fake drive store records a refusal of the act `promote` naming `beta`

#### Scenario: A build host's key asks a person's move

- **WHEN** a host signing as `box` promotes `stable`, whose policy names `desk` as its one approver, to the version `box` offered
- **THEN** the promotion is refused naming `box` and `desk`, nothing is signed or appended, and the version reads back by digest as `box` offered it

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
- **THEN** there is one for each of the store, the build, the landing, the signer, the policy, a projection, a target and the drive store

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
- **THEN** `beta` of `lib` moves and `beta` of `web` does not, and the drive store holds one chain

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

### Requirement: A move's run and the version's build record over the fakes

The checks' group SHALL hold over the fakes, below its marker, a `ci`
move counted only where it was made in a run on the governed branch and
each artifact carries a promoter's provenance made in such a run at the
version's revision, a `person` move made in a run refused, and a move
told before it is appended, nothing appended for one refused (9, 13,
32, `a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A policy's move by a key, or on another branch

- **WHEN** the fake signer scripts `ci` as signing in no run, and a `ci` head of `beta` it signed is checked, then scripts it as signing in a run on `dev` and a second head is checked
- **THEN** each is refused naming `ci`, the governed branch and where the move was made, and nothing is applied

#### Scenario: A version built elsewhere

- **WHEN** `ci` signs in a run on the governed branch, and a version whose notes carry provenance from `box`, a key, is moved by `timber follow`, then a version whose provenance `ci` made at another revision
- **THEN** each move is refused naming the first artifact wanting and why, and nothing is signed or appended

#### Scenario: A person's move by main's CI job

- **WHEN** `stable` names no approvers, `ci` and `chuck`, a member, may claim a promotion, `ci` signs in a run on the governed branch, and a `person` head of `stable` signed by `ci` is checked
- **THEN** it is refused naming `ci` and `chuck` as who may sign a person's move of `stable`

#### Scenario: A member's person's move made in a run

- **WHEN** the fake signer scripts `chuck`, `stable`'s approver, as a member signing in a run on the governed branch, and a `person` head of `stable` signed by `chuck` is checked
- **THEN** it is refused naming `chuck` and the run

#### Scenario: Told before it is appended

- **WHEN** a host signing as `ci` runs `timber follow`, and the fake signer tells the move's own signature as made in a run on `dev`
- **THEN** `beta` is refused once the move is signed, the fake drive store records no append and a refusal of the act `promote`, and the store's name `beta` is not moved

### Requirement: A move that names no asker's kind over the fakes

The checks' group SHALL hold over the fakes, below its marker, that a
promotion naming no asker's kind counts for no move at each check that
meets it: an apply of the head of its chain, the walk of `timber
promote` and of `timber follow` through the claims attached in the
store, and a layout's admission of the version it moved to (9, 32, 47,
`offering-is-never-trusting`).

#### Scenario: A promotion that names no kind, met by every check

- **WHEN** a promotion of `stable` and one of `beta`, which follows each publish, each name no asker's kind and are each signed by one of the channel's promoters, and each world meets one of them: as the head of the drive store's chain of `stable` that an apply checks; attached in the store where the drive store holds none of `stable`, as `timber promote` moves `stable`; attached in the store where the drive store holds none of `beta`, as `timber follow` moves `beta`; and as the one promotion on the index by which a consumer's given admits a version
- **THEN** the apply, the promote and the follow are each refused naming the claim, its signer and that it names no asker's kind, the layout is refused naming the promotion as the claim found wanting, and nothing is signed, appended, applied or held

### Requirement: The publish group holds the publish's link

The publish group SHALL hold publish, over the fakes and below its
marker, citing 7, 11, 78 and 144, to signing one link about each
version's index in the publishing host's identity, naming the landed
revision and each verdict's digest, attached before any name is made,
recorded whole with the version's publish, and signed once for one
signer's repeat.

#### Scenario: A version's link

- **WHEN** a world's landing records two verdicts for the landed revision, and it is published as `0.2.0`
- **THEN** `0.2.0`'s index carries one link by the publishing host, naming the revision and both verdicts' digests, attached before the first artifact's name; the fake drive store's publish of `0.2.0` holds that link byte for byte; and the answer names it

#### Scenario: A landing with no verdict

- **WHEN** a world whose landing records no verdict is published
- **THEN** the index carries one link naming the revision and no verdict

#### Scenario: The same revision again

- **WHEN** a revision is published twice by one host
- **THEN** the fake signer signs no link for the second, the index carries one link, and both answers name it

### Requirement: The drive store's group holds each publish's link

The drive store's group SHALL hold a drive store, citing 60, 61 and 63, to
answering a publish recorded with its link with that link byte for byte,
and one recorded with none with none, and to holding a publish once by
its component and version whatever link a later record of it carries.

#### Scenario: A publish's link read back

- **WHEN** a publish of `0.2.0` of `lib` with its link and a publish of `0.1.0` of `lib` with none are recorded, and the publishes are asked
- **THEN** `0.2.0` is answered with its link byte for byte, and `0.1.0` with none

#### Scenario: A publish recorded again with another link

- **WHEN** a publish of `0.2.0` of `lib` is recorded with one link and then with another
- **THEN** both answer held, and one publish of `0.2.0` is answered, with the first link

### Requirement: The record's group rebuilds each link

The record's group SHALL hold a rebuild, citing 63 and 144, to recording
each publish with the first link the store holds beside its index made
for the tag's revision, none where it holds none, and to answering held
a publish the drive store holds with no link.

#### Scenario: A link rebuilt

- **WHEN** a version is published, the drive store's record is deleted, and the record is rebuilt
- **THEN** the drive store holds the version's publish with its link byte for byte as before the deletion

#### Scenario: A publish held with no link

- **WHEN** the drive store holds a version's publish with no link, its index carries one, and the record is rebuilt
- **THEN** the publish is answered held, and the drive store's publish still holds no link

### Requirement: A person's move asked and recorded over the fakes

The promotion group SHALL hold over the fakes a person's move asked,
which signs, appends and attaches nothing, then signed by a member the
fake signer scripts and recorded, the envelope appended as made before
the store is written (33, 39, 101); and a signed move whose predecessor
is no longer the head, refused naming the head with nothing appended
(35, 105). Each scenario SHALL cite the clauses it exercises.

#### Scenario: Asked, signed and recorded

- **WHEN** a move of `stable` is asked over the fakes, the fake signer signs the answered move as `chuck`, scripted as a member, and the signed move is recorded
- **THEN** the ask asked the drive store and the store to write nothing; the record's append comes before every store write, and the chain's head is the envelope `chuck` signed, unchanged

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
- **THEN** the record is refused naming `desk`, saying a person's move is signed by a member, and the drive store is asked to append nothing

#### Scenario: A key's person's move at an apply

- **WHEN** the fake drive store answers `stable`'s chain with a person's move `desk` signed at its head, and an installation on `stable` is applied
- **THEN** the apply is refused naming `desk`, and the fake target is asked nothing

### Requirement: The drive store's group holds each installation's address

The drive store's group SHALL hold a drive store to recording each installation's
address with its policy and answering it as recorded, and to writing a
policy again where only an installation's address moved, over the fake
drive store and over timber's store for a drive. Its scenarios SHALL cite 61
and 63, and the one that reads a policy back 60 too.

#### Scenario: A policy's addresses recorded and read back

- **WHEN** a policy declaring `srv` at `https://srv.acme.example` and `desk` with no address is recorded, and the policies are asked
- **THEN** one policy is answered, `srv` at `https://srv.acme.example` and `desk` with no address, as given

#### Scenario: An address moved by a later landing

- **WHEN** a policy declaring `srv` at `https://srv.acme.example` is recorded, and then the same policy for a later revision with `srv` at `https://srv2.acme.example`
- **THEN** the policies answer both, in that order, each with its own address

### Requirement: The drive store's group holds each channel's gate

The drive store's group SHALL hold a drive store to recording each channel's
promotion policy, claims and approvers with its policy and answering
them as recorded, and to writing a policy again where only a channel's
gate changed, over the fake drive store and over timber's store for a drive.
Its scenarios SHALL cite 61 and 63, and the one that reads a policy back
60 too.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy declaring `beta`, auto and requiring a verdict of `test` from `landing`, and `stable`, manual, bound to `beta`, requiring that verdict and naming the approver `mbr_7Q2`, is recorded, and the policies are asked
- **THEN** one policy is answered, each channel with its promotion policy, its claims in order and its approvers, as given

#### Scenario: A gate changed by a later landing

- **WHEN** a policy whose `stable` is manual with the approver `mbr_7Q2` is recorded, and then the same policy for a later revision with `stable` auto and no approver
- **THEN** the policies answer both, in that order, each with its own gate for `stable`

### Requirement: The publish group holds each channel's gate

The publish group SHALL hold publish, over the fakes and below its
marker, citing 61, 65 and 136, to handing the drive store each channel in
force with its promotion policy, the claims each version requires
followed by its own, and its approvers' member ids, and to answering a
channel's policy that cannot be read as the publish's policy while every
component is published.

#### Scenario: A landing's gates recorded

- **WHEN** a world's acceptance requires a verdict of `test` from `landing`, its `stable` is manual, requires a review from `qa` and names a member as its approver, and the landed revision is published
- **THEN** the fake drive store records the policy before the version's publish, `beta` auto requiring the verdict, and `stable` manual requiring the verdict and then the review, with the approver's member id

#### Scenario: A gate's policy that cannot be read

- **WHEN** the fake policy answers the next policy for an audience it is asked unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy

### Requirement: The drive store's group holds signed policies

The drive store's group SHALL hold a drive store to its signed policies. A signed
policy recorded SHALL be answered held and read back with its envelope
byte for byte. One given twice SHALL be held once. Two SHALL be answered
in the order recorded. Once the drive store cannot reach its source, they SHALL
be answered as last read. Each scenario SHALL cite the clauses it
exercises (60, 61, 63).

#### Scenario: A signed policy recorded twice

- **WHEN** a signed policy is recorded, then recorded again, and the signed policies are asked
- **THEN** one signed policy is answered, with its revision, its policy digest and its envelope byte for byte

#### Scenario: Two signed policies in order

- **WHEN** signed policies over revisions A and B are recorded in that order
- **THEN** the signed policies answer A, then B

#### Scenario: Signed policies as last read

- **WHEN** a signed policy is recorded and read back, and the drive store is made unreachable
- **THEN** the signed policies answer it as last read, saying when

### Requirement: The counted policy over the fakes

The ledger's and apply's groups SHALL hold over the fakes a change of
`stable`'s approvers that waits. A move that `chuck`, its counted
approver, signs SHALL count, and the answer SHALL name the change. A move
that `alice`, an approver at the head alone, signs SHALL be refused. Once
`chuck`'s signed policy is recorded, `alice`'s move SHALL count. Each
scenario SHALL cite the clauses it exercises (9, 143,
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: A change that waits at an apply

- **WHEN** the fake policy sets `chuck` as `stable`'s approver at the first policy and adds `alice` at the head, the fake drive store holds no signed policy, and an installation on `stable` whose head `alice` signed is applied
- **THEN** the apply is refused naming `alice`, `chuck` and the head's revision, and the fake target is asked nothing

#### Scenario: A counted approver's move while a change waits

- **WHEN** the same change waits, and a move of `stable` that `chuck` signed is asked and recorded
- **THEN** `stable` moves, and both the ask's answer and the record's answer name the change that waits

#### Scenario: The change signed, then the move recorded

- **WHEN** `chuck` signs the statement of the change that waits, the signed policy is recorded, and a move of `stable` that `alice` signed is recorded
- **THEN** the drive store holds the signed policy, `stable` moves to the move `alice` signed, and no change waits

#### Scenario: A signed policy by an approver of the head alone

- **WHEN** `alice` signs the statement of the change that waits, and the signed policy is recorded
- **THEN** it is refused naming `alice` and `chuck`, the fake drive store holds no signed policy, and it holds a refusal of the act `policy`

## ADDED Requirements

### Requirement: timber's store for a drive runs the drive store's group

The drive store's group SHALL run over timber's store for a drive, opened
with no backend in a temporary state folder, and every scenario SHALL
pass; its scenarios of a drive store that cannot be reached SHALL run over a
synced drive's store whose sync fails before any connection is made, its
account's key store keeping no key, so the store answers as last read
with the key store's words.

#### Scenario: The drive store's group

- **WHEN** the drive store's group runs over the store `timber_local` in a temporary state folder
- **THEN** every scenario passes, each of a drive store that cannot be reached answered not applicable

#### Scenario: A drive store that cannot be reached

- **WHEN** the drive store's group's scenarios of a drive store that cannot be reached run over the store `timber_d1`, attached through a `host.toml` whose account keeps no key
- **THEN** each passes, a chain read before answered as last read with the words of the store's sync

### Requirement: The publish group holds each policy a landing declares

The publish group SHALL hold publish, over the fakes and below its
marker, citing 57, 58, 61, 65, 131 and 136, to recording the policy the
landed revision declares before any component is published, held once
where the newest declares the same, and to answering it apart: a
policy that cannot be read or recorded stops no component, and a
revision not landed records none.

#### Scenario: A landing's policy recorded

- **WHEN** a world's policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }`, and the landed revision is published
- **THEN** the fake drive store records the policy before the version's publish, naming the revision, `srv`, `beta` and what runs its apply, and the publish's answer names that policy

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares an installation
- **THEN** the answer names every component unchanged and the policy, and the fake drive store holds the policy

#### Scenario: A policy that cannot be read

- **WHEN** the fake policy answers the installations unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy

#### Scenario: A policy the drive store cannot hold

- **WHEN** the fake drive store's record of a policy is scripted unreadable with the words `disk full`, and the landed revision is published
- **THEN** the version is published and its publish recorded, and the publish's policy answers unreadable with `disk full`

#### Scenario: A revision not landed records no policy

- **WHEN** a revision the branch has not landed is published
- **THEN** the fake policy is asked nothing, and the fake drive store records the publish's refusal and no policy
