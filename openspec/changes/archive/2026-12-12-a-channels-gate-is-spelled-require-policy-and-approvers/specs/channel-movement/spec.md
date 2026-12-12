## MODIFIED Requirements

### Requirement: Each channel says how it moves

The policy SHALL answer, of every channel it lists, how it moves: its
promotion policy, `auto` or `manual`; the channel of its component it is
bound to, where it is bound; the installations it comes after, where an
`after` makes it; and, for an auto channel bound to no other, whether it
takes prereleases as well as releases (37, 83, 125, 131,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).

#### Scenario: Three channels, three ways

- **WHEN** a repository's policy lists `beta` auto, `edge` manual and `stable` manual and bound to `beta`
- **THEN** the channels answer says so of each, and only `stable` names a channel it is bound to

#### Scenario: Four channels, four gates

- **WHEN** a repository's policy lists `beta` auto, `edge` manual, `stable` manual and bound to `beta`, and `next` auto and bound to `beta`
- **THEN** the channels answer says so of each, and only `stable` and `next` name a channel they are bound to

#### Scenario: A following channel that takes prereleases

- **WHEN** a repository's policy lists `beta` auto and `alpha` auto with prereleases
- **THEN** the channels answer says `alpha` takes prereleases and `beta` takes releases alone

#### Scenario: A following channel that is bound

- **WHEN** a policy file declares a channel naming `bound_to` and `prereleases = true`
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

#### Scenario: A channel spelled as before

- **WHEN** a policy file declares a channel with `on_each_publish = true`
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

### Requirement: One line switches a held given on

A repository SHALL switch on a channel the fragment holds by writing
that channel's table, `[channels.<name>]` or
`[channels.<component>.<name>]`, empty or with lines, since its keys
are already written beneath (C.10). Writing the table SHALL be the only
switch: no key switches a channel on or off, and nothing SHALL turn
`beta` or `stable` off. A held channel the repository does not write
SHALL not be listed, SHALL have no policy, and SHALL be named by no
binding or installation.

#### Scenario: alpha switched on

- **WHEN** the fragment holds `alpha` held, auto with prereleases, and the file declares no component and holds `[channels.alpha]` and nothing under it
- **THEN** the channels answer lists `alpha` auto with prereleases beside `beta` and `stable`, and the policy for `alpha` names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: lts of one component

- **WHEN** the fragment holds `lts` held, manual and bound to `stable`, and the file declares `lib` and `web` and holds `[channels.lib.lts]`
- **THEN** `lts` of `lib` is listed manual and bound to `stable` of `lib`, and no `lts` of `web` is listed

#### Scenario: A held channel not written

- **WHEN** the fragment holds `alpha` held, the file writes no `alpha`, and an installation names `channel = "alpha"`
- **THEN** the channels are unreadable naming the installation's table and `alpha`, and the policy for `alpha` alone is absent naming the channel

#### Scenario: A key that would switch a given off

- **WHEN** `[channels.beta]` names `on = false`
- **THEN** the channels are unreadable naming `[channels.beta]` and `on`, and saying that writing a channel's table is the switch and that `beta` and `stable` stay on

### Requirement: A held given is answered with the line that switches it on

The channels answer SHALL carry, apart from the channels in force,
every given the profile holds that the repository has not switched on,
for every component, marked held, with how it would move once switched
on and the line that would switch it on, read from the fragment:
`[channels.<name>]` where the repository declares no component and
`[channels.<component>.<name>]` where it declares components (C.10 as
amended at boomdrivedev/blueprints b1267d7, 131 as amended at 1ae1cc5).

#### Scenario: Nothing switched on

- **WHEN** the fragment holds `alpha`, auto with prereleases, and `lts`, manual and bound to `stable`, both held, and the policy file writes no channel and declares no component
- **THEN** the channels answer holds off `alpha`, auto with prereleases, with the line `[channels.alpha]`, and `lts`, manual and bound to `stable`, with the line `[channels.lts]`

#### Scenario: One component's alpha switched on

- **WHEN** the fragment holds `alpha` and `lts` held, and the file declares `lib` and `web` and holds `[channels.lib.alpha]`
- **THEN** the channels answer holds off `alpha` of `web` with the line `[channels.web.alpha]` and `lts` of each with its component's line, and carries `alpha` of `lib` among the channels in force alone

#### Scenario: Another fragment's held given

- **WHEN** the profile is given, in place of the shipped fragment, one holding `edge` auto and `canary` held, manual and bound to `edge`
- **THEN** the channels answer holds off `canary` with the line `[channels.canary]`, and its channels in force are `edge` alone

### Requirement: The same line overrides a given

A key the repository writes in a given channel's table SHALL replace
the fragment's key: `policy` its promotion policy; `bound_to` its
binding; `prereleases` whether an auto channel bound to no other takes
prereleases; `require` SHALL add claims, asked after those each version
requires; and `approvers` SHALL narrow who may sign a person's move of a
manual channel (C.10). No line SHALL widen who signs
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A line that adds a claim

- **WHEN** `[channels.stable]` requires a rebuild claim from `verifier`
- **THEN** the policy for `stable` requires the rebuild alone, which a check of a move asks after the claims each version requires, and `stable` is still manual and bound to `beta`

#### Scenario: stable bound to alpha

- **WHEN** `[channels.alpha]` is written and `[channels.stable]` names `bound_to = "alpha"`
- **THEN** `stable` is listed manual and bound to `alpha`, and its policy names `alpha` as the channel it is bound to

#### Scenario: beta made a promotion alone

- **WHEN** `[channels.beta]` names `policy = "manual"`
- **THEN** `beta` is listed manual, and no channel of the component is auto

#### Scenario: stable made auto

- **WHEN** `[channels.stable]` names `policy = "auto"`
- **THEN** `stable` is listed auto and still bound to `beta`

#### Scenario: beta taking prereleases

- **WHEN** `[channels.beta]` names `prereleases = true`
- **THEN** `beta` is listed auto with prereleases, and `stable` is still bound to `beta`

#### Scenario: A cycle of bindings

- **WHEN** `[channels.beta]` names `bound_to = "stable"` while `stable` is bound to `beta`
- **THEN** the channels are unreadable naming a table of the cycle

### Requirement: Who may ask for a channel

A manual channel SHALL move only by a person's move, signed by one of
its approvers, or by a member `[signers]` lets claim a promotion where
it names none. A person's move of an auto channel, the way a wrong move
is undone (34), SHALL be signed by a member `[signers]` lets claim a
promotion. A line SHALL narrow who may ask and never widen who signs
(C.10, `a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: stable narrowed to one asker

- **WHEN** `[signers.ops]` and `[signers.desk]` are members that may both claim a promotion, `[channels.stable]` names `approvers = ["ops"]`, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `desk` signed
- **THEN** the record is refused naming `desk` as the signer and `ops` as who may sign, and nothing is appended

#### Scenario: The approver asks

- **WHEN** the same policy, and `timber promote --signed` is given the same move signed by `ops`
- **THEN** `stable` moves, its claim the one `ops` signed, naming `person` as its asker's kind

#### Scenario: lts moves only at an asking

- **WHEN** the fragment holds `lts` held, manual and bound to `stable`, `[channels.lts]` is written, and `timber follow` runs on a published version
- **THEN** `beta` moves and `lts` does not, and `lts` moves only at a person's move of it

#### Scenario: stable waits on an approval

- **WHEN** the policy writes no line under `stable`, and `timber follow` runs on a published version
- **THEN** `beta` moves and `stable` does not, and `stable` moves only at a person's move of it

#### Scenario: beta moved back by a member

- **WHEN** `beta` moved from `0.1.0` to `0.2.0`, `[signers.chuck]` is a member that may claim a promotion, and `timber promote --signed` is given a move of `beta` back to `0.1.0`, which `chuck` signed
- **THEN** `beta` moves back to `0.1.0`, its claim the one `chuck` signed, naming `person` as its asker's kind

### Requirement: The core knows no channel's name

The core, the seams and the fakes SHALL treat no channel apart by its
name, and the policy file profile SHALL take every given's name and
how it moves from the fragment alone, no Rust source of it naming one;
the core SHALL know a channel only by its promotion policy, its binding
and the installations it comes after (C.10, 131).

#### Scenario: Channels of no given name

- **WHEN** the fake policy lists only `edge`, auto, and `next`, manual and bound to `edge`, and the policy's move runs on a published version
- **THEN** `edge` moves, and a person's move moves `next` to that version, as `beta` and `stable` would move

#### Scenario: A fragment of other names

- **WHEN** the policy file profile is given a fragment holding `nightly` auto and `release` manual and bound to it, and a file holding `[channels.release]` with a `require`
- **THEN** the channels answer `nightly` and `release` as the fragment and the line say, and the policy for `release` names the signers `[signers]` lets claim a promotion as its promoters

### Requirement: The given channels the fragment holds

The fragment SHALL hold `beta`, auto, taking releases alone, and
`stable`, manual and bound to `beta`, so a version reaches `stable` only
by a person's move, and SHALL hold no channel off (C.10,
`beta-takes-each-landing-and-stable-waits-where-others-take-it`).

#### Scenario: The shipped fragment's channels

- **WHEN** the revision's policy file declares no component and writes no channel
- **THEN** `beta` is auto with releases alone, `stable` is manual and bound to `beta`, and no given is held off

### Requirement: A given switched on joins the channels in force

A given the repository switches on SHALL leave the held givens and join
the channels in force, and one it does not SHALL never be among the
channels in force (C.10).

#### Scenario: alpha switched on

- **WHEN** the fragment holds `alpha` and `lts` held, and the file declares no component and holds `[channels.alpha]`
- **THEN** `alpha` is among the channels in force and not held, and `lts` alone is held

### Requirement: The policy's move and the ledger learn a channel through the answer

The policy's move SHALL find the auto channels it moves, and each move
the channel, its promotion policy, its binding and who may sign it,
only through the policy seam's channels answer and policy for each
channel, reading no key of the policy file themselves (131, core.1,
core.2).

#### Scenario: The policy's move over a fake policy

- **WHEN** `timber follow` runs on a published version over a fake policy that lists `edge` auto, and a repository whose history holds no policy file
- **THEN** `edge` moves, and nothing of the repository's history but its landed head and its tags is read

## ADDED Requirements

### Requirement: A made channel takes its installation's policy

A channel a manual installation makes SHALL be manual, moved by a
person's move alone, and one an `after` makes SHALL be auto, moved by
the policy's move on its installations' reports alone (41, 43, 97,
C.10).

#### Scenario: prod's channel is manual

- **WHEN** the installation `prod` names `stable` and `policy = "manual"`
- **THEN** the channels answer lists `prod` manual and bound to `stable`

#### Scenario: eu's channel is auto

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `eu` auto, bound to `us` and coming after `us`, and `us` manual and bound to `stable`
