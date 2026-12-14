## MODIFIED Requirements

### Requirement: Promotion over the fakes

The promotion group SHALL hold the core's promotion over the fakes: S6 as
far as the drive store goes, a person's move of `stable` signed by the
one member that may sign it, to a version carrying the claims each
version requires and a rebuild by a second signer the policy for
`stable` requires, the move in the chain before the store, the claim
attached to the index and `stable`'s name at it (33, 39, 101); S7 (35,
105); and S8 (34, 38). Each scenario SHALL cite the clauses it exercises.

#### Scenario: S6 over the fakes

- **WHEN** `chuck`, the one member the policy for `stable`, which names no approvers, lets sign a person's move of it, signs a move of `stable` to a version whose index carries every claim each version requires and a second signer's rebuild claim the policy for `stable` requires, and the move is recorded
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

### Requirement: S16 over the fakes

The `after` group SHALL play S16 over the fakes, with `first` a manual
installation on `stable` whose channel `chuck`, a member, alone may
move, and `second` after `first`. An asking by `chuck` moves `first`'s
channel and not `second`'s; `first` is applied and reports, moving no
channel, and `timber follow` with no version moves `second`'s channel;
`first` is moved back, applied and reports, and `timber follow` moves
`second`'s channel back. It SHALL cite 37, 41, 43, 83, 91 and 97.

#### Scenario: S16 passes over the fakes

- **WHEN** the `after` group runs over the fakes
- **THEN** S16 passes, `second`'s chain holding two moves, each after a report of `first`, each signed by one of `second`'s promoters, naming its asker `ci` and its cause the reports by their digests

#### Scenario: An apply moves no channel

- **WHEN** `first` is applied and reports, and no `timber follow` is run
- **THEN** `second`'s chain and every other chain are as they were

#### Scenario: The policy's move on reports run again

- **WHEN** `timber follow` with no version runs again after it moved `second`, with no new report of `first`
- **THEN** it appends nothing, and `second`'s chain is as it was

### Requirement: Who may promote a given channel, over the fakes

The promotion group SHALL hold a person's move of a given channel that
names no approvers counted only where its signer is a member the policy
lets claim a promotion, refusing any other signer (32, 9), a person's
move signed by a member the policy does not let sign refused, and a
person's move of a channel that names a team refused naming the team,
with nothing written (32, 33,
`a-gate-counts-an-approval-only-from-its-teams`). Each scenario SHALL
cite the clauses it exercises.

#### Scenario: A host that is not the promoter

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, and `ci` claim its promotion, and a move of `stable` the host's key signed as `desk`, which the fake signer tells as no member, is recorded
- **THEN** the record is refused naming `desk`, with nothing appended

#### Scenario: A member that may not claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, alone claim its promotion, and `dana`, a member the fake signer tells, signs a move of `stable` to a version `beta` held, which is recorded
- **THEN** the record is refused naming `dana` and `chuck`, with nothing appended

#### Scenario: An asker the policy does not let sign

- **WHEN** the policy for `stable` names no approvers and lets `dana`, a member, alone sign a person's move of it, and `chuck` signs a move of `stable` to a version `beta` held
- **THEN** the move is refused naming `chuck` and `dana`, with nothing written or signed and `stable`'s chain unwritten

#### Scenario: A person's move of a channel that names a team

- **WHEN** the policy for `stable` names the team `@release` as its approvers, and `chuck`, a member, signs a move of `stable` to a version `beta` held
- **THEN** the move is refused naming `stable` and `@release`, with nothing written or signed and `stable`'s chain unwritten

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

- **WHEN** a host signing as `box` promotes `stable`, whose policy names no approvers and lets `desk` alone sign a person's move of it, to the version `box` offered
- **THEN** the promotion is refused naming `box` and `desk`, nothing is signed or appended, and the version reads back by digest as `box` offered it

### Requirement: The channels the policy gives and makes, over the fakes

The policy's move's and the promotion groups SHALL hold the core to the
channels the policy gives and makes: `timber follow` moving each auto
channel of the published component alone, one bound to another only to
what its bound channel held and after it, reading no channel from the
policy file, a prerelease moving only those that take prereleases (125,
131); and a person's move counted through the members that may claim a
promotion, none where the channel names teams (32, 33).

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

- **WHEN** the policy for `next` names `ci` as its promoter and no approvers, letting `desk` alone sign a person's move of it, and a host signing as `ci` promotes a version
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

- **WHEN** the fake signer scripts `chuck`, who may sign a person's move of `stable`, as a member signing in a run on the governed branch, and a `person` head of `stable` signed by `chuck` is checked
- **THEN** it is refused naming `chuck` and the run

#### Scenario: Told before it is appended

- **WHEN** a host signing as `ci` runs `timber follow`, and the fake signer tells the move's own signature as made in a run on `dev`
- **THEN** `beta` is refused once the move is signed, the fake drive store records no append and a refusal of the act `promote`, and the store's name `beta` is not moved

### Requirement: A person's move signed by no member over the fakes

The promotion and apply groups SHALL hold over the fakes a person's
move signed by an identity the fake signer tells as no member, refused
at its record and at an apply of an installation on its channel, naming
the signer, with nothing appended and the target asked nothing (9, 32,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A key's person's move recorded

- **WHEN** a move of `stable` is asked over the fakes, signed by `desk`, whom the policy lets sign a person's move of `stable` and the fake signer tells as no member, and recorded
- **THEN** the record is refused naming `desk`, saying a person's move is signed by a member, and the drive store is asked to append nothing

#### Scenario: A key's person's move at an apply

- **WHEN** the fake drive store answers `stable`'s chain with a person's move `desk` signed at its head, and an installation on `stable` is applied
- **THEN** the apply is refused naming `desk`, and the fake target is asked nothing

### Requirement: The drive store's group holds each channel's gate

The drive store's group SHALL hold a drive store to recording each channel's
promotion policy, claims and approvers with its policy and answering
them as recorded, and to writing a policy again where only a channel's
gate changed, over the fake drive store and over timber's store for a drive.
Its scenarios SHALL cite 61 and 63, and the one that reads a policy back
60 too.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy declaring `beta`, auto and requiring a verdict of `test` from `landing`, and `stable`, manual, bound to `beta`, requiring that verdict and naming the team `@release` as its approvers, is recorded, and the policies are asked
- **THEN** one policy is answered, each channel with its promotion policy, its claims in order and its approvers, as given

#### Scenario: A gate changed by a later landing

- **WHEN** a policy whose `stable` is manual with the team `@release` as its approvers is recorded, and then the same policy for a later revision with `stable` auto and no approver
- **THEN** the policies answer both, in that order, each with its own gate for `stable`

### Requirement: The publish group holds each channel's gate

The publish group SHALL hold publish, over the fakes and below its
marker, citing 61, 65 and 136, to handing the drive store each channel in
force with its promotion policy, the claims each version requires
followed by its own, and the teams it names as its approvers, and to answering a
channel's policy that cannot be read as the publish's policy while every
component is published.

#### Scenario: A landing's gates recorded

- **WHEN** a world's acceptance requires a verdict of `test` from `landing`, its `stable` is manual, requires a review from `qa` and names the team `@release` as its approvers, and the landed revision is published
- **THEN** the fake drive store records the policy before the version's publish, `beta` auto requiring the verdict, and `stable` manual requiring the verdict and then the review, naming `@release`

#### Scenario: A gate's policy that cannot be read

- **WHEN** the fake policy answers the next policy for an audience it is asked unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy
