## ADDED Requirements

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

- **WHEN** the suite publishes a version whose index carries every claim each version requires and every claim the policy for `beta` requires, then runs `timber follow` of it on a host signing as `ci`, one of `beta`'s promoters
- **THEN** the ledger's append comes before every store write, `beta`'s chain holds one promotion signed by `ci`, naming its asker `ci` and its cause the publish, the version's revision and the index its name resolved to, the claim is attached to that index and `beta`'s name resolves to it, every digest is as the publish answered, and no acceptance is attached anywhere

#### Scenario: S5, a version wanting a claim each version requires

- **WHEN** a version whose carried verdict was signed by a signer the policy does not name is published, and `timber follow` of it is run by one of `beta`'s promoters
- **THEN** `beta` does not move, the answer refuses `beta` naming the required verdict and the first artifact, the fake keeper records a refusal of the act `promote` naming `beta`, nothing is signed, appended or attached, and the version reads back by digest as it was offered

### Requirement: S9 over the fakes

The policy's move's group SHALL play S9 over the fakes: a build host's
key that offers a version moves no channel, by its publish, by `timber
follow` or by `timber promote`, each move refused naming who may sign
before anything is signed, and what it offered stays readable by digest
(9, 20, 32, `offering-is-never-trusting`). The apply group SHALL play
its part at an apply.

#### Scenario: A publish alone

- **WHEN** a build host publishes a version over the fakes
- **THEN** the answer offers the version, names no gate and moves no channel, and the fake keeper records no append

#### Scenario: A build host's key runs the policy's move

- **WHEN** a host signing as `box`, the build host's key and none of `beta`'s promoters, runs `timber follow` of a version it offered
- **THEN** `beta` is refused naming `box` and `beta`'s promoters, nothing is signed, appended or attached, and the fake keeper records a refusal of the act `promote` naming `beta`

#### Scenario: A build host's key asks a person's move

- **WHEN** a host signing as `box` promotes `stable`, whose policy names `desk` as its one approver, to the version `box` offered
- **THEN** the promotion is refused naming `box` and `desk`, nothing is signed or appended, and the version reads back by digest as `box` offered it

### Requirement: The one judgment over the fakes

The checks' group, `check`, SHALL hold over the fakes, below its marker,
the one judgment that `timber follow`, `timber promote` and apply each
call: the policy read at the landed head (107); the claims, the landing
and the policy alone (29); a version counted or refused whole (28);
each artifact judged by its making against the claims each version
requires, then the channel's (28, 134); and a rebuild counted, never
made (30).

#### Scenario: The policy at the landed head

- **WHEN** a version is published, the branch then lands a policy whose claims each version requires add a review the version lacks, and a move of `beta` to the version is checked
- **THEN** it is refused naming the review and the later revision as the one it read, and every ask of the fake policy after the publish is at that revision

#### Scenario: Judged by the claims, the landing and the policy alone

- **WHEN** a move of `beta` to a version is checked
- **THEN** the fake store is asked for the index and the claims on each digest and never for an artifact's bytes, and no seam but the landing, the policy, the store and the signer is asked

#### Scenario: One artifact wanting refuses the version

- **WHEN** a version names two artifacts, the second lacking a claim each version requires, and a move to it is checked
- **THEN** it is refused naming the second artifact and that claim, and nothing is signed, appended or attached

#### Scenario: The claims each version requires come before the channel's

- **WHEN** a version lacks one claim each version requires and one the policy for `beta` requires, and a move of `beta` to it is checked, then checked again once the first claim is attached
- **THEN** the first check is refused naming the claim each version requires, and the second naming the claim `beta` requires

#### Scenario: Each artifact by its making

- **WHEN** the claims each version requires ask the landing's verdict of built artifacts alone and the publisher's provenance of every artifact, a version's notes carry that provenance and no verdict, and a move to the version is checked, then checked again over a store that answers no claim of the notes' provenance
- **THEN** the first check counts the version, and the second is refused naming the notes and the publisher's provenance

#### Scenario: An independent rebuild

- **WHEN** the policy for `beta` requires a rebuild by a signer other than the offering one, and a move of `beta` is checked with the offering host's rebuild attached, then again once a second signer's matching rebuild is attached
- **THEN** the first check is refused naming the rebuild, the second counts the version, and no check made a rebuild

#### Scenario: One judgment for three callers

- **WHEN** a version lacks one claim the policy for `beta` requires, `beta` is moved to it by `timber follow` and by `timber promote`, and an environment on `beta` is applied with its chain's head naming the version
- **THEN** each is refused naming the same artifact and the same claim, and nothing is signed, appended or applied

### Requirement: A move's signer and where it moves from over the fakes

The checks' group SHALL hold over the fakes each move's signer to the
list its kind names: a `ci` move to the channel's promoters with a cause
that fits how the channel moves; a `person` move to its approvers, or
where it names none to the signers the policy lets claim a promotion;
a move naming no asker to its promoters; and each move to start where
its predecessor moved to (9, 32, 35, 105,
`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).

#### Scenario: Each kind counted through its own list

- **WHEN** the policy for `beta`, which follows each publish, names `ci` as its promoter and `desk` as its approver, and five heads of `beta` are each checked: signed by `ci` asking `ci` for a publish, by `desk` asking `person`, by `ci` naming no asker, by `ci` asking `person`, and by `desk` asking `ci` for a publish
- **THEN** the first three count, and the last two are each refused naming the signer and the list its kind names

#### Scenario: A move that does not fit how the channel moves

- **WHEN** a head of `beta`, which follows each publish, is signed by `ci` asking `ci` for the reports, and a head of `second`, which an `after` makes, is signed by one of its promoters asking `person`
- **THEN** the first is refused naming its cause and how `beta` moves, and the second naming its signer and `second`

#### Scenario: Where a move moves from

- **WHEN** a head of `stable` names an index it moves from other than the one its predecessor moved to, and the first move of another chain names an index it moves from
- **THEN** each is refused naming the index it should move from, or none, and the one it names

### Requirement: The register after the policy's move

No scenario SHALL cite 25, 26, 27, 94, 95, 96, 108 or 130, which the
gate's scenarios cited and no move exercises
(`a-channel-move-is-signed-by-whoever-makes-it`). Each SHALL be in the
register, pending, naming that claim and why no scenario exercises it,
in the commit that takes the gate's group away, and 28, 29, 30, 107 and
134 SHALL be cited by the checks' group (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 25, 26, 27, 94, 95, 96, 108 and 130 are cited by no scenario, the policy's group included, and are pending, each naming `a-channel-move-is-signed-by-whoever-makes-it` with its reason; 28, 29, 30, 107 and 134 are cited by the checks' group; no group is named `gate`; and the check passes

### Requirement: The suite's groups each end at a marker

The suite SHALL hold its scenarios in groups: one per seam of Part B,
one for the binding, and one per part of the core (version, publish,
verify, status, surfaces, follow, check, ledger, cache, record,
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

The policy's move's and the ledger's groups SHALL hold the core to the
channels the policy gives and makes: `timber follow` moving every
channel the channels answer says moves on each publish, of the
component published and no other, and no channel it reads from the
policy file (125, 131), a prerelease moving only those that take
prereleases (131); and a person's move counted through the approvers,
or with none named the signers that may claim a promotion (32, 33).

#### Scenario: beta of one component

- **WHEN** the fake policy lists `beta` of `lib` and of `web`, both moving on each publish, and `timber follow` is run for a version of `lib` a publish offered
- **THEN** `beta` of `lib` moves and `beta` of `web` does not, and the ledger holds one chain

#### Scenario: stable promoted by a signer the policy lets claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `desk` alone claim its promotion, and in one world a host signing as `desk` and in another one signing as `laptop` promotes a version `beta` has held
- **THEN** the first moves `stable` with a claim naming its asker `person`, and the second is refused naming `laptop` and `desk` with nothing appended

#### Scenario: A prerelease and the channels that follow

- **WHEN** the fake policy lists `edge` moving on each publish with prereleases and `nightly` moving on each publish with releases alone, and `timber follow` is run for a prerelease a publish offered
- **THEN** `edge` moves and `nightly` does not, and no acceptance is attached to the version

#### Scenario: An asker the approvers do not name

- **WHEN** the policy for `next` names `ci` as its promoter and `desk` as its one approver, and a host signing as `ci` promotes a version
- **THEN** the promotion is refused naming `ci` as the signer and `desk`, with nothing signed or appended

## MODIFIED Requirements

### Requirement: The policy's contract

The policy's group SHALL hold a policy to 82, 83 and 131: for each
audience, the claims required with the signers that may make each and
the kinds and checks each may claim, binding no signer by output or
ecosystem (116), acceptance answering the claims each version requires;
an audience no policy declares, as "The policy's group asks an absence
of a channel" says; and the channels, as "The policy's group holds the
channels a policy declares" says.

#### Scenario: The claims an audience requires
- **WHEN** the policy for acceptance, the claims each version requires, is asked at a revision whose policy requires a provenance from one signer and a verdict for one check from another
- **THEN** it answers both requirements, each with its signers and what each may claim

#### Scenario: Acceptance names no channel
- **WHEN** the policy for acceptance and for a channel bound to another are asked
- **THEN** acceptance answers no channel, and the bound channel's answer names the channel it is bound to

#### Scenario: No channel asks an acceptance
- **WHEN** the policy for each channel the profile gives is asked at a revision that declares acceptance
- **THEN** none of the claims it answers is of the kind acceptance

#### Scenario: No policy for an audience
- **WHEN** the policy for the channel `nightly` is asked where no policy declares it
- **THEN** the answer is absent naming the audience, never refused

#### Scenario: The channels a policy declares

- **WHEN** the channels are asked at a revision declaring the components `lib` and `web`, `edge` of `lib` moving by promotion alone, `nightly` of `web` moving on each publish and `next` of `lib` bound to `edge`
- **THEN** the answer is those three channels and the ones the profile gives `lib` and `web`, once each by name and then component, each with its component and how it moves, and the policy for `next` names `edge` as the channel it is bound to

#### Scenario: One component has every channel

- **WHEN** the channels `edge` and `next` are declared, at one revision declaring no component and at another declaring the one component `lib`
- **THEN** both are of no declared component, spelled by name alone, at the first, and of `lib` at the second, and so is every channel the profile gives

#### Scenario: A policy declaring no channel

- **WHEN** the channels are asked at a revision whose policy declares acceptance and no channel
- **THEN** the answer is the channels the profile gives the one component, an empty list where it gives none, and not an absence

#### Scenario: Each way a channel moves

- **WHEN** the channels are asked at a revision declaring one channel of each way it moves, and a second channel moving on each publish with prereleases
- **THEN** the answer says each as declared, prereleases of the second alone, and policy-for of each agrees on the channel it is bound to

#### Scenario: The givens held off

- **WHEN** the channels are asked at a revision declaring the components `lib` and `web` and the channel `edge` of `lib`
- **THEN** the answer's held givens are what the rig says its profile holds off for `lib` and `web`, an empty list where it holds none, each with how it would move and a line, and none of them is among the answer's channels in force

#### Scenario: The channels of a policy that cannot be reached

- **WHEN** the rig makes the policy unreachable and the channels are asked
- **THEN** the answer is unreadable naming the policy, with its words unchanged, and not an empty list

### Requirement: The layouts over the fakes
The layouts' group SHALL hold the core to 47, 50, 51, 61, 62, 63, 99,
113 and 118 over the fakes, below its marker, playing S4, with a scenario for
each requirement of consumer layouts. 47, 51, 99 and 113 SHALL leave the
register in the commit whose scenario first cites them.

#### Scenario: S4 over the fakes
- **WHEN** a checkout whose fake projection pins two versions the store names under the consumer's policy is synced, and the store holds a third version of the name
- **THEN** the projection is asked to render exactly the two versions' artifacts at the checkout's layout place, and the store was asked nothing about the third

#### Scenario: The publisher's policy through the host's trust over the fakes
- **WHEN** the fake policy answers no policy for layouts and a pinned version's index carries layout-policy claims by a trusted and an untrusted signer of different content
- **THEN** the version is judged under the trusted signer's claim alone, and the answer names its revision

#### Scenario: The publisher's above the consumer's given over the fakes
- **WHEN** the fake policy answers a given policy for layouts and a pinned version's index carries a trusted signer's layout-policy claim
- **THEN** the version is judged under the publisher's policy, and where the index carries none, under the consumer's given

#### Scenario: A consumer's file reads under its own signers alone over the fakes
- **WHEN** the fake policy answers a given policy for layouts whose file lets `ci` claim a promotion and `curator` a layout policy, the host trusts `box`, and three pinned versions carry a promotion by `box`, a promotion by `ci` with a layout-policy claim by `box`, and a layout-policy claim by `curator` requiring provenance by the host or `box` with a provenance by the host
- **THEN** the first is refused naming the promotion checked against `ci` alone, the second is held under the consumer's given, and the third is judged under the publisher's policy and refused naming provenance checked against `box` alone

#### Scenario: A claim the file names no signer for read through the host's trust over the fakes
- **WHEN** the fake policy answers a given policy requiring a promotion naming no signer, whose file lets no signer claim a promotion and names `laptop` for provenance alone, the host trusts its own signer and `ci`, and one pinned version carries a promotion by `laptop` and another a promotion by the host's own signer
- **THEN** the first is refused naming the promotion checked against the host's own signer and `ci`, never `laptop`, and the second is held under the consumer's given

#### Scenario: The given admits what a counted move reached over the fakes
- **WHEN** the fake policy answers a given policy for layouts requiring a promotion by `ci`, and one pinned version's index carries a promotion by `ci` and another only an acceptance by `ci`
- **THEN** the first is held under the consumer's given, and the second is refused naming the promotion, its acceptance counting for nothing

#### Scenario: A version refused over the fakes
- **WHEN** a pinned version's index lacks the promotion claim the consumer's given policy requires
- **THEN** the answer names the version and the promotion as the claim found wanting, and the render was not given it

#### Scenario: The store unreachable over the fakes
- **WHEN** a layout was rendered and the fake store's resolve is then unreadable for a second sync
- **THEN** the second answer names what the layout holds, when it was rendered and the store's own words, the projection was not asked to render, and nothing is named refused

#### Scenario: The register after the layouts
- **WHEN** the coverage check runs after this group's scenarios are added
- **THEN** 47, 51, 99 and 113 are cited and none of them is in the register

### Requirement: Promotion over the fakes

The ledger's group SHALL hold the core's promotion over the fakes: S6 as
far as the ledger goes, a person's move of `stable` signed by an
approver to a version carrying the claims each version requires and a
rebuild by a second signer the policy for `stable` requires, the move
in the ledger before the store, the claim attached to the index and
`stable`'s name at it (33, 39, 101); S7 (35, 105); and S8 (34, 38). Each
scenario SHALL cite the clauses it exercises.

#### Scenario: S6 over the fakes

- **WHEN** a host signing as `desk`, the one approver the policy for `stable` names, promotes `stable` to a version whose index carries every claim each version requires and a second signer's rebuild claim the policy for `stable` requires
- **THEN** the ledger's append comes before every store write, the promotion claim is signed by `desk`, names its asker `person` and no cause, and is attached to the index, and `stable`'s name resolves to it

#### Scenario: S7 over the fakes

- **WHEN** a promotion names `stable` at a version it has left
- **THEN** it is refused naming the version `stable` is at, and the ledger and the store are asked to write nothing

#### Scenario: S8 over the fakes

- **WHEN** `stable` is moved back to the version before
- **THEN** the ledger holds both moves, and the newer version's index and claims are still read by digest

#### Scenario: The register after this unit

- **WHEN** the coverage check runs
- **THEN** 32, 33, 37, 38, 39, 101 and 106 are cited and in no register entry, 41 and 97 are pending with the first target, and 125 is pending with `the-policy-seam-lists-the-channels`

### Requirement: The projection's group holds serve

The projection's group SHALL hold a projection to serve, below its
marker, over the rig's own request for a version, which the rig names
since a request's form is the ecosystem's: a version the layout holds is
answered and asks the core nothing (86, 46); a version it lacks is asked
of the core once, and answered once the core renders it (115, 50); a
refusal the core answers is carried in the response in its own words
(99, 59).

#### Scenario: A version held, served
- **WHEN** a projection that serves renders two of the rig's artifacts and is asked to serve the rig's request for one
- **THEN** the response answers it, and the core was asked nothing

#### Scenario: A version lacked, asked of the core
- **WHEN** a projection that serves renders one of two artifacts and is asked for the other, the core rendering it on the ask
- **THEN** the core was asked once for that version's ecosystem name and version, and the response answers it

#### Scenario: A refusal in the response
- **WHEN** a projection that serves is asked for a version it lacks and the core answers it refused with the words `promotion wanting`
- **THEN** the response is no answer of the version and carries `promotion wanting` verbatim

#### Scenario: One base, two places
- **WHEN** one set of artifacts is rendered at two places and the same request is served from each under one base
- **THEN** the two responses are the same, and neither names either place

#### Scenario: Every projection runs it
- **WHEN** the projection group runs over the fake projection, the npm projection, and the file, image and moon cache profiles
- **THEN** the serve scenarios pass over the fake and npm, and are not applicable to the three profiles, each of which answers absent naming serving

### Requirement: Apply over the fakes

A core group, apply, SHALL run the core's apply over the fakes, a
scenario for each requirement of `environment-apply`: the head's move
checked, its signer, where it moves from and its claims, before the
target is asked anything; each check that fails; an empty channel; an
unbound profile; an environment already at the head. They SHALL cite
9, 31, 35, 40, 42, 88, 90 and 136 as each exercises them
(`a-reconciler-verifies-before-every-apply`; rules core.29, core.33).

#### Scenario: The head applied after its claims are judged

- **WHEN** an environment follows `beta`, whose head was signed by one of `beta`'s promoters asking `ci` for a publish, moves from where its predecessor moved to, and names an index carrying every claim each version requires and every claim the policy for `beta` requires, and the fake target runs another digest
- **THEN** the fake target records one apply of that index and version, after the claims were read, the answer names them, and no chain is appended to

#### Scenario: A wanting claim stops the apply

- **WHEN** the policy for the channel requires a claim the head's index lacks, and in another world the head's index lacks a claim each version requires
- **THEN** each apply is refused naming that claim, and the fake target records no apply

#### Scenario: S9, a stolen build key's move stops the apply

- **WHEN** the head of `beta`'s chain is a promotion asking `ci` signed by `box`, a build host's key the policy lets claim provenance alone
- **THEN** the apply is refused naming `box` and `beta`'s promoters, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

#### Scenario: A head that moves from elsewhere stops the apply

- **WHEN** the head of `beta`'s chain names an index it moves from other than the one its predecessor moved to
- **THEN** the apply is refused naming the index the head should move from and the one it names, the fake target is asked nothing, and the fake keeper records a refusal of the act `apply`

### Requirement: S16 over the fakes

The `after` group SHALL play S16 over the fakes, with `first` a manual
environment on `stable` whose `approvers` name `desk`, and `second`
after `first`. An asking by `desk` moves `first`'s channel and not
`second`'s; `first` is applied and reports, moving no channel, and
`timber follow` with no version moves `second`'s channel; `first` is
moved back, applied and reports, and `timber follow` moves `second`'s
channel back. It SHALL cite 37, 41, 43, 83, 91 and 97.

#### Scenario: S16 passes over the fakes

- **WHEN** the `after` group runs over the fakes
- **THEN** S16 passes, `second`'s chain holding two moves, each after a report of `first`, each signed by one of `second`'s promoters, naming its asker `ci` and its cause the reports by their digests

#### Scenario: An apply moves no channel

- **WHEN** `first` is applied and reports, and no `timber follow` is run
- **THEN** `second`'s chain and every other chain are as they were

#### Scenario: The policy's move on reports run again

- **WHEN** `timber follow` with no version runs again after it moved `second`, with no new report of `first`
- **THEN** it appends nothing, and `second`'s chain is as it was

### Requirement: S16 checks that second is never ahead

After each step of S16, the scenario SHALL assert that `second`'s
channel is empty or names the index of `first`'s newest report (37,
C.10).

#### Scenario: A move ahead fails the scenario

- **WHEN** the fakes are scripted so `timber follow` would move `second` to a version `first` has not reported
- **THEN** S16 fails naming the step and the two indexes

### Requirement: Promotion's refusals, its store and its reading over the fakes

The ledger's group SHALL also hold over the fakes a bound channel taking
a version its bound channel held and since left, and refusing one it
never held (37, 83); a version wanting a claim each version or the
channel requires, and a signer the policy does not let move it, each
refused naming it and writing nothing (9, 31, 32, 58); a forked chain
refusing the promotion (105); the store rewritten from the ledger
(106); and a channel read from the ledger alone, the store asked
nothing (101, 60).

#### Scenario: A bound channel over the fakes

- **WHEN** `stable`, bound to `beta`, is promoted over the fakes to a version `beta` held and has since left, and then to one `beta` never held
- **THEN** the first moves `stable`, and the second is refused naming `beta`, with nothing written

#### Scenario: A claim each version requires wanting over the fakes

- **WHEN** `stable` is promoted over the fakes to a version that carries every claim the policy for `stable` requires and lacks one claim each version requires
- **THEN** the promotion is refused naming that claim, nothing is signed, appended or written, and the fake keeper records a refusal of the act `promote` naming `stable`

#### Scenario: A forked chain over the fakes

- **WHEN** the fake ledger answers `stable`'s chain with two claims naming one predecessor, and `stable` is promoted
- **THEN** the promotion is refused naming both claims, with nothing appended

### Requirement: Who may promote a given channel, over the fakes

The ledger's group SHALL hold a person's move of a given channel that
names no approvers counted only where its signer is one the policy lets
claim a promotion, refusing any other signer (32, 9), and a person's
move signed by a signer the channel's approvers do not name refused
(32, 33). Each scenario SHALL cite the clauses it exercises.

#### Scenario: A host that is not the promoter

- **WHEN** the policy for `stable` names no approvers and lets `ci` alone claim its promotion, and a host signing as `desk` promotes a version `beta` held
- **THEN** the promotion is refused naming `desk` and `ci`, with nothing signed or appended

### Requirement: Prune over the fakes

The core's cache group SHALL hold, below its line, scenarios citing
145, 22, 34 and 54: an entry past its time removed and one within kept;
an entry with no moment removed; the keeping time read from the policy
at the landed revision; and a version published and promoted read back
whole after its entries are removed.

#### Scenario: The cache group over the fakes

- **WHEN** the core's cache group runs over the fakes
- **THEN** every prune scenario passes, and none cites a clause outside Parts A and B

## REMOVED Requirements

### Requirement: Scenarios sit in groups that later units only add to

**Reason**: Its scenario holds the gate's group, which goes with the
gate (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: conformance-suite "The suite's groups each end at a
marker", with the groups `follow` and `check` where the gate's group
was.

### Requirement: The given channels over the fakes

**Reason**: Its scenarios have the gate move the channels that follow
each publish and the gate's signer promote `stable`, and the gate goes
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: conformance-suite "The channels the policy gives and
makes, over the fakes", where `timber follow` moves them and a person's
move counts through the approvers.

### Requirement: The gate told by a publish's answer over the fakes

**Reason**: No gate is told of a publish and no told index is judged: a
publish offers and moves nothing, and main's CI job runs `timber follow`
as a step of its own (`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: The scenarios move to conformance-suite "The policy's
move on a publish over the fakes"; the behaviour is policy-moves "The
policy's move on a publish moves each channel that follows each
publish"; 95 and 130 are pending as conformance-suite "The register
after the policy's move" says.

### Requirement: The told gate's scenarios cite 95 and 130

**Reason**: No scenario tells a gate, so none exercises 95 or 130
(`a-channel-move-is-signed-by-whoever-makes-it`).

**Migration**: 95 and 130 are in the register, pending, as
conformance-suite "The register after the policy's move" says; the
policy's move's scenarios cite the clauses they exercise, as
conformance-suite "The policy's move on a publish over the fakes" says.
