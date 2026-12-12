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

- **WHEN** the channels are asked at a revision declaring the components `lib` and `web`, `edge` of `lib` manual, `nightly` of `web` auto and `next` of `lib` manual and bound to `edge`
- **THEN** the answer is those three channels and the ones the profile gives `lib` and `web`, once each by name and then component, each with its component and how it moves, and the policy for `next` names `edge` as the channel it is bound to

#### Scenario: One component has every channel

- **WHEN** the channels `edge` and `next` are declared, at one revision declaring no component and at another declaring the one component `lib`
- **THEN** both are of no declared component, spelled by name alone, at the first, and of `lib` at the second, and so is every channel the profile gives

#### Scenario: A policy declaring no channel

- **WHEN** the channels are asked at a revision whose policy declares acceptance and no channel
- **THEN** the answer is the channels the profile gives the one component, an empty list where it gives none, and not an absence

#### Scenario: Each way a channel moves

- **WHEN** the channels are asked at a revision declaring an auto channel bound to no other, a manual one bound to no other, a manual one bound to another, an auto one bound to another, and a second auto channel bound to no other with prereleases
- **THEN** the answer says each as declared, its policy and its binding, prereleases of the second auto channel alone, and policy-for of each agrees on the channel it is bound to

#### Scenario: The givens held off

- **WHEN** the channels are asked at a revision declaring the components `lib` and `web` and the channel `edge` of `lib`
- **THEN** the answer's held givens are what the rig says its profile holds off for `lib` and `web`, an empty list where it holds none, each with how it would move and a line, and none of them is among the answer's channels in force

#### Scenario: The channels of a policy that cannot be reached

- **WHEN** the rig makes the policy unreachable and the channels are asked
- **THEN** the answer is unreadable naming the policy, with its words unchanged, and not an empty list

### Requirement: The policy's group holds the channels a policy declares

The policy's group SHALL hold the channels the policy declares, each
with the one component it belongs to and how it moves: its promotion
policy, `auto` or `manual`; its binding within its component; and, for
an auto channel bound to no other, releases alone or prereleases too.
One component SHALL hold every channel where the repository declares one
or none (125, 37), listed beside the channels the profile gives with
nothing declared and like them (131).

#### Scenario: A declared channel beside the given ones

- **WHEN** the channels are asked at a revision declaring no component and the channel `edge`, manual
- **THEN** the answer lists `edge`, manual, beside the channels the profile gives, each of the one component

### Requirement: The policy's group names no given channel

The policy's group SHALL hold a profile to a channel's promotion policy
and its binding, and SHALL name no channel a profile gives, its declared
channels bearing names no profile gives, so a profile whose givens bear
other names passes alike (C.10).

#### Scenario: A profile whose givens bear other names

- **WHEN** the policy group runs over a profile whose only given channel is `canary`, a name none of the group's declared channels bears
- **THEN** each scenario passes or is not applicable as over a profile giving `beta` and `stable`, and none names `canary`

### Requirement: A move's signer and where it moves from over the fakes

The checks' group SHALL hold over the fakes each move's signer to the
list its kind names: a `ci` move to the channel's promoters with a cause
that fits how the channel moves; a `person` move to its approvers, or
where it names none to the signers the policy lets claim a promotion;
a move naming no asker to none; and each move to start where its
predecessor moved to (9, 32, 35, 105,
`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).

#### Scenario: Each kind counted through its own list

- **WHEN** the policy for `beta`, which follows each publish, names `ci` as its promoter and `desk` as the one member that may sign a person's move of it, and five heads of `beta` are each checked: signed by `ci` asking `ci` for a publish, by `desk` asking `person`, by `ci` naming no asker, by `ci` asking `person`, and by `desk` asking `ci` for a publish
- **THEN** the first two count, the third is refused naming its claim, `ci` and that it names no asker's kind, and the last two are each refused naming the signer and the list its kind names

#### Scenario: A move that does not fit how the channel moves

- **WHEN** a head of `beta`, which follows each publish, is signed by `ci` asking `ci` for the reports, and a head of `second`, which an `after` makes, is signed by one of its promoters asking `person`
- **THEN** the first is refused naming its cause and how `beta` moves, and the second naming its signer and `second`

#### Scenario: The policy's move of a manual channel

- **WHEN** a head of `stable`, manual, is signed by one of its promoters asking `ci` for a publish
- **THEN** it is refused naming its cause and that `stable` is manual

#### Scenario: Where a move moves from

- **WHEN** a head of `stable` names an index it moves from other than the one its predecessor moved to, and the first move of another chain names an index it moves from
- **THEN** each is refused naming the index it should move from, or none, and the one it names

### Requirement: The channels the policy gives and makes, over the fakes

The policy's move's and the ledger's groups SHALL hold the core to the
channels the policy gives and makes: `timber follow` moving each auto
channel of the published component alone, one bound to another only to
what its bound channel held and after it, reading no channel from the
policy file, a prerelease moving only those that take prereleases (125,
131); and a person's
move counted through the approvers, or with none named the signers that
may claim a promotion (32, 33).

#### Scenario: beta of one component

- **WHEN** the fake policy lists `beta` of `lib` and of `web`, both auto, and `timber follow` is run for a version of `lib` a publish offered
- **THEN** `beta` of `lib` moves and `beta` of `web` does not, and the ledger holds one chain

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
