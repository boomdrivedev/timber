## MODIFIED Requirements

### Requirement: Each audience lists the claims it requires, in order

`[acceptance]` and `[layout]` SHALL each hold `require`, a list of
claims in the order the verdict reads them, each with its `kind`, its
`check` where it is a verdict, and the `signers` by their names in
`[signers]` (82). A channel's table SHALL hold such a list in
`require` or leave it out, requiring nothing of its own, and MAY name
`policy`, `approvers`, `bound_to` or `prereleases` (83, 37, C.10).
The acceptance and layout tables SHALL name no channel.

#### Scenario: Acceptance requires two claims

- **WHEN** `[acceptance]` requires provenance from `laptop`, then a verdict of the check `cli:test` from `box`
- **THEN** the acceptance policy, the claims each version requires, answers those two claims in that order, each with its signers as `[signers]` names them

#### Scenario: A bound channel

- **WHEN** `[channels.next]` names `bound_to = "edge"` and `[channels.edge]` is declared
- **THEN** the policy for the channel `next` names `edge` as the channel it is bound to

#### Scenario: Acceptance naming a channel

- **WHEN** `[acceptance]` names `bound_to`
- **THEN** the answer is unreadable, naming the file and the table

#### Scenario: A signer no table names

- **WHEN** a required claim names a signer `[signers]` does not hold
- **THEN** the answer is unreadable, naming the file, the revision and the signer

### Requirement: The profile lists the channels the file declares

The profile SHALL answer channels with every channel the table in force
lists, the givens of every component among them, and each channel an
installation's words make, once each, ordered by name and then
component, each with its component and how it moves (131, C.10). Where
the revision holds no policy file the answer SHALL be the givens the
fragment declares, of the one component.

#### Scenario: Two components' channels

- **WHEN** the file declares `lib` and `web`, `[channels.lib.next]` names `bound_to = "beta"` and `policy = "manual"`, and `[channels.web.edge]` names `policy = "auto"`
- **THEN** the channels answer `beta` of `lib` and of `web` auto, `edge` of `web` auto, `next` of `lib` manual and bound to `beta`, and `stable` of each manual and bound to its `beta`, in that order

#### Scenario: No channel declared

- **WHEN** the file at the revision holds `[acceptance]` and no `[channels]` or `[installations]`, or the revision holds no policy file
- **THEN** the channels answer `beta` auto and `stable` manual and bound to `beta`

#### Scenario: A checkout's channel is not read

- **WHEN** the working tree's policy file declares a channel the file at the revision does not
- **THEN** the channels at that revision do not list it (65, core.22)

### Requirement: How a declared channel moves is read from its table

A channel's table in force SHALL name its promotion policy in `policy`,
`auto` or `manual`, and be read as `auto` where it writes none, as an
installation's is; and SHALL be bound where it names `bound_to`
(`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`,
37, 131). Any other `policy` word SHALL be unreadable naming the table
and the word.

#### Scenario: A hand-declared following channel

- **WHEN** `[channels.edge]` names `policy = "auto"`
- **THEN** `edge` is listed auto and bound to no channel

#### Scenario: A channel of neither key

- **WHEN** `[channels.edge]` names only `require`
- **THEN** `edge` is listed auto and bound to no channel

#### Scenario: A manual channel bound to another

- **WHEN** `[channels.next]` names `policy = "manual"` and `bound_to = "beta"`
- **THEN** `next` is listed manual and bound to `beta`

#### Scenario: An auto channel bound to another

- **WHEN** `[channels.next]` names `bound_to = "beta"` and no `policy`
- **THEN** `next` is listed auto and bound to `beta`

#### Scenario: A policy word there is not

- **WHEN** `[channels.edge]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[channels.edge]` and `sometimes`

### Requirement: A following channel's prereleases are read from its table

An auto channel bound to no other SHALL take releases alone unless its
table in force names `prereleases = true`, and then prereleases too
(C.10). `prereleases` in the table in force of a manual channel, or of
one bound to another, SHALL be unreadable naming the table and the key,
since such a channel takes no version from a publish of its own choosing
(37).

#### Scenario: A hand-declared channel taking prereleases

- **WHEN** `[channels.edge]` names `policy = "auto"` and `prereleases = true`
- **THEN** `edge` is listed auto with prereleases

#### Scenario: prereleases on a bound channel

- **WHEN** `[channels.stable]` names `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.stable]` and `prereleases`

#### Scenario: prereleases on a manual channel bound to none

- **WHEN** `[channels.edge]` names `policy = "manual"` and `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.edge]` and `prereleases`

#### Scenario: prereleases on a bound auto channel

- **WHEN** `[channels.next]` names `bound_to = "beta"`, `policy = "auto"` and `prereleases = true`
- **THEN** the channels are unreadable naming `[channels.next]` and `prereleases`

### Requirement: approvers names who may ask

A manual channel's table MAY name `approvers`, a list of members by
their names in `[signers]`, and the policy for the channel SHALL answer
them as the signers that may sign a person's move of it; for a channel
a manual installation makes, the `approvers` its installation names.
Where none is named, and for every auto channel, the policy SHALL answer
none named, with each member `[signers]` lets claim a promotion as one
that may sign a person's move (C.10).

#### Scenario: Approvers under a given

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names `approvers = ["chuck"]`
- **THEN** the policy for `stable` names `chuck` as the one signer that may sign a person's move, and its promoters are `ci` alone

#### Scenario: No approvers named

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names no `approvers`
- **THEN** the policy for `stable` answers that it names no approvers, and `chuck` and `dana` as the signers that may sign a person's move, never `ci` and never as approvers it names

#### Scenario: An auto channel's person's move

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and the file writes no line under `beta`
- **THEN** the policy for `beta` answers that it names no approvers, and `chuck` and `dana` as the signers that may sign a person's move

#### Scenario: No member listed

- **WHEN** `[signers.ci]` names kinds `promotion` and the file lists no member
- **THEN** the policy for `stable` answers that it names no approvers, and no signer that may sign a person's move

#### Scenario: An approver no table names

- **WHEN** `[channels.stable]` names `approvers = ["nobody"]` and `[signers]` holds no `nobody`
- **THEN** the channels are unreadable naming `[channels.stable]` and `nobody`

### Requirement: The table in force lays the fragment beneath the file

The profile SHALL read every answer from one table in force: the
repository's file as written, with the fragment's table of each channel
it holds laid beneath the repository's table of that channel in every
component, as `[channels.<name>]` where no component is declared and
`[channels.<component>.<name>]` where components are (C.10, 125).

#### Scenario: A line under one component's given

- **WHEN** the file declares `lib` and `web` and `[channels.lib.stable]` requires a rebuild from `verifier`
- **THEN** the policy for `stable` of `lib` requires the rebuild, and the policy for `stable` of `web` requires no claim, both manual and bound to their component's `beta`

#### Scenario: A line that restates how a given moves

- **WHEN** `[channels.stable]` names `policy = "manual"`, `bound_to = "beta"` and a `require`
- **THEN** `stable` is listed manual and bound to `beta`, and its policy requires the line's claims

#### Scenario: A fragment that does not parse

- **WHEN** the profile is given a fragment that is not well formed, and the channels or any policy are asked
- **THEN** the answer is unreadable naming the givens, with the parser's words verbatim

#### Scenario: The shipped fragment

- **WHEN** the shipped fragment is read
- **THEN** it parses, declares `beta` auto with releases alone and `stable` manual and bound to `beta`, gives thirty days' keeping, and holds no channel off

### Requirement: A key the repository writes replaces the fragment's

A key the repository writes SHALL replace the fragment's key alone. The
fragment's `prereleases` SHALL be left out where the repository's
`policy` makes the channel manual or its `bound_to` binds it, unless the
repository writes its own `prereleases` (C.10).

#### Scenario: stable made to move on each publish

- **WHEN** `[channels.stable]` names `policy = "auto"`
- **THEN** `stable` is listed auto and still bound to `beta`, so it moves at each `timber follow` that moves `beta`

#### Scenario: beta made manual

- **WHEN** `[channels.beta]` names `policy = "manual"`
- **THEN** `beta` is listed manual and bound to no channel

#### Scenario: A given that takes prereleases, bound by the repository

- **WHEN** the fragment holds `canary`, auto with `prereleases = true`, and `[channels.canary]` names `bound_to = "beta"`
- **THEN** `canary` is listed auto and bound to `beta`, and the channels are read

### Requirement: An installation's channel is named for it

The channel a manual or after installation is given SHALL take the
installation's name, in its component, and a line under it SHALL add the
claims it names (C.10). A channel so made that shares a name with a
channel the fragment holds, held or not, or with another made channel,
or a line under it naming another binding, a `policy` other than the one
its installation gives it, or `prereleases`, SHALL be unreadable naming
the table (C.10).

#### Scenario: A manual installation named beta

- **WHEN** `[installations.beta]` names `channel = "stable"` and `policy = "manual"`
- **THEN** the channels are unreadable naming `[installations.beta]`

#### Scenario: A line that restates prod's binding

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `bound_to = "stable"`, `policy = "manual"` and a `require`
- **THEN** `prod` is listed manual and bound to `stable`, and its policy requires the line's claims

#### Scenario: A line that makes prod auto

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `policy = "auto"`
- **THEN** the channels are unreadable naming `[channels.prod]` and `policy`

#### Scenario: Approvers under a made channel

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `approvers = ["ci"]`
- **THEN** the channels are unreadable naming `[channels.prod]` and `approvers`, and saying who may ask for `prod` is written on `[installations.prod]`

#### Scenario: A manual installation named for a held given

- **WHEN** the fragment holds `lts` held, and `[installations.lts]` names `channel = "stable"` and `policy = "manual"`, and the file writes no `[channels.lts]`
- **THEN** the channels are unreadable naming `[installations.lts]`

## ADDED Requirements

### Requirement: on_each_publish is unreadable, naming policy

`on_each_publish` in a channel's table of the repository's file SHALL
be unreadable naming the table and the key, and saying that `policy`
takes its place: `auto` for a channel that takes each publish whose
required checks pass, and `manual` for one that waits for an approval
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).

#### Scenario: beta's line of before

- **WHEN** `[channels.beta]` names `on_each_publish = true`
- **THEN** the channels are unreadable naming `[channels.beta]` and `on_each_publish`, and saying that `policy` takes its place, `auto` or `manual`

#### Scenario: A channel moved by a person alone, spelled as before

- **WHEN** `[channels.edge]` names `on_each_publish = false` and a `require`
- **THEN** the channels are unreadable naming `[channels.edge]` and `on_each_publish`, and so is the policy for `edge`

### Requirement: approvers under an auto channel is unreadable

`approvers` in the table in force of an auto channel SHALL be
unreadable naming the table and the key, saying that only a manual
channel waits for an approval, as on an installation whose policy is
`auto` (C.10,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).

#### Scenario: approvers under beta

- **WHEN** `[signers.chuck]` is a member that may claim a promotion, and `[channels.beta]` names `approvers = ["chuck"]`
- **THEN** the channels are unreadable naming `[channels.beta]` and `approvers`, saying only a manual channel waits for an approval

#### Scenario: stable made auto, keeping its approvers

- **WHEN** `[channels.stable]` names `policy = "auto"` and `approvers = ["chuck"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `approvers`
