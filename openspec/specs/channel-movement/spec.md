# channel-movement Specification

## Purpose
How each channel of a repository moves, which channels every component
is given and which an installation's words make, who may ask for each to
move and who signs its promotion, as the policy seam answers them and
the gate and the ledger read them.

## Requirements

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

- **WHEN** a policy file declares a channel naming `promotes_from` and `prereleases = true`
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

#### Scenario: A channel spelled as before

- **WHEN** a policy file declares a channel with `on_each_publish = true`
- **THEN** the channels answer is unreadable naming the channel's table, and no channel of it is listed

### Requirement: A channel is its component and its name

A channel SHALL be known everywhere by its component and its name
together: two components' channels of one name SHALL be two channels,
with two chains, two store names and two policies (125). In a
repository that declares no component a channel SHALL be spelled by its
name alone, and in one that declares components by its component, a
slash and its name.

#### Scenario: Two components' `beta`

- **WHEN** a repository declares `lib` and `web` and both components' `beta` are promoted
- **THEN** the drive store holds two chains and the store two names, `channel/lib/beta` and `channel/web/beta`, and neither chain holds the other's claims

#### Scenario: No component declared

- **WHEN** a repository declares no component and its `beta` is promoted
- **THEN** the chain and the store name are spelled `beta` and `channel/beta`, as before components were spelled

### Requirement: The givens are a fragment beneath the file

The given channels SHALL be a policy fragment in the policy file's own
form, shipped with timber as data in the policy profile's directory
and laid beneath the repository's file, the two read as one table in
force by every answer the profile gives (C.10). The fragment SHALL hold
the channels "The given channels the fragment holds" names, and declare
those "Every component has the givens not held, with no line written"
names.

#### Scenario: A repository that writes no channel

- **WHEN** the policy file at a revision declares the components `lib` and `web` and no channel
- **THEN** the channels answer is `beta` of `lib` and of `web`, each moving on each publish, and `stable` of each, bound to its component's `beta`, and neither `alpha` nor `lts`

#### Scenario: A given's policy with no line written

- **WHEN** the policy file writes no channel and names `main` as a signer that may claim a promotion, and the policy for `beta` and for `stable` is asked
- **THEN** each answers no claim of its own, with `main` as its promoter, `stable` naming `beta` as the channel it is bound to, and neither is absent

#### Scenario: A repository with no policy file

- **WHEN** the revision holds no policy file
- **THEN** the channels answer is `beta` and `stable` of the one component, `stable` bound to `beta`

#### Scenario: Another fragment

- **WHEN** the profile is given, in place of the shipped fragment, one holding only `edge` moving on each publish, and the revision holds no policy file
- **THEN** the channels answer is `edge` alone, and the policy's move moves `edge` on a publish with nothing else changed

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
the fragment's key: `policy` its promotion policy; `promotes_from` its
binding; `prereleases` whether an auto channel bound to no other takes
prereleases; `require` SHALL add claims, asked after those each version
requires; and `approvers` SHALL narrow who may sign a person's move of a
manual channel (C.10). No line SHALL widen who signs
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A line that adds a claim

- **WHEN** `[channels.stable]` requires a rebuild claim from `verifier`
- **THEN** the policy for `stable` requires the rebuild alone, which a check of a move asks after the claims each version requires, and `stable` is still manual and bound to `beta`

#### Scenario: stable bound to alpha

- **WHEN** `[channels.alpha]` is written and `[channels.stable]` names `promotes_from = "alpha"`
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

- **WHEN** `[channels.beta]` names `promotes_from = "stable"` while `stable` is bound to `beta`
- **THEN** the channels are unreadable naming a table of the cycle

### Requirement: Who may ask for a channel

A manual channel SHALL move only by a person's move, signed by a member
`[signers]` lets claim a promotion where it names no approvers. Where it
names teams, timber reads no team's members, so the move SHALL be
refused naming them (`a-gate-counts-an-approval-only-from-its-teams`). A
person's move of an auto channel (34) SHALL be signed by such a member.
A line SHALL narrow who may ask and never widen who signs (C.10,
`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: stable narrowed to one asker

- **WHEN** `[signers.ops]` and `[signers.desk]` are members that may both claim a promotion, `[channels.stable]` names `approvers = ["@release"]`, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `desk` signed
- **THEN** the record is refused naming `stable` and the team `@release`, and nothing is appended

#### Scenario: The approver asks

- **WHEN** the same policy, and `timber promote --signed` is given the same move signed by `ops`, a member of `@release` in the account
- **THEN** the record is refused naming `stable` and `@release`, since timber reads no team's members, and nothing is appended

#### Scenario: A member asks where stable names no approvers

- **WHEN** `[signers.ops]` is the one member that may claim a promotion, `[channels.stable]` names no approvers, and `timber promote --signed` is given the same move signed by `ops`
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

### Requirement: An installation's channel is read as any channel

A channel an installation's words make SHALL be listed, judged and moved
like a given channel: its policy requires the claims its installation's
`require` and its line add, then, for one an `after` makes, a report of
each installation it comes after, a soak where its installation names
`soak_time`, and its promoters are the signers `[signers]` lets claim a
promotion (131, C.10). A line under it naming another way it moves
SHALL be unreadable naming its table (C.10).

#### Scenario: Promoting prod

- **WHEN** `prod` is made by a manual installation bound to `stable`, and the host signing as a signer `[signers]` lets claim a promotion promotes to `prod` a version `stable` has held
- **THEN** `prod` moves, and its chain holds the promotion

#### Scenario: The policy of a channel an after makes

- **WHEN** `us` names `stable` with `policy = "manual"`, `eu` names `stable` with `after = ["us"]`, and the policy for `eu` is asked
- **THEN** it requires a report of `us` and no acceptance, and names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: A line under prod that rebinds it

- **WHEN** `[channels.prod]` names `promotes_from = "beta"` while the manual installation `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

#### Scenario: The policy of a channel an after makes that soaks

- **WHEN** `us` names `stable`, `eu` names `stable` with `after = ["us"]` and `soak_time = "1h"`, and the policy for `eu` is asked
- **THEN** it requires a soak of `us` for `1h`, and names the signers `[signers]` lets claim a promotion as its promoters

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

### Requirement: Every component has the givens not held, with no line written

The givens that are not held SHALL be declared, by the fragment: every
component SHALL have `beta` and `stable` with no line written, listed
like a channel declared by hand, with the policy for each answering
like any channel's, and never answered as not declared (C.10).

#### Scenario: A given's policy with no line, of one of two components

- **WHEN** the file declares `lib` and `web` and writes no channel, and the policy for `stable` of `lib` is asked
- **THEN** it answers as the policy of a channel declared by hand would, and not as a channel not declared

### Requirement: A repository that declares no channel still has the givens

A repository that declares no channel, as 102 lets it, SHALL be one
that writes no channel line: its versions are offered and accepted as
102 says, and it still has the givens, which the fragment declares (as
ruled at boomdrivedev/blueprints b64d367).

#### Scenario: A repository that declares no channel publishes

- **WHEN** a repository whose policy file writes no channel line publishes a version that carries every claim each version requires
- **THEN** the version is offered and accepted as 102 says, and `beta` and `stable` of its component are listed

### Requirement: A given switched on joins the channels in force

A given the repository switches on SHALL leave the held givens and join
the channels in force, and one it does not SHALL never be among the
channels in force (C.10).

#### Scenario: alpha switched on

- **WHEN** the fragment holds `alpha` and `lts` held, and the file declares no component and holds `[channels.alpha]`
- **THEN** `alpha` is among the channels in force and not held, and `lts` alone is held

### Requirement: Who may ask for a manual installation's channel is named on the installation

Who may ask for a manual installation's channel SHALL be named by
`approvers` on the installation, `[installations.<installation>]`, which
the made channel takes as its own; never under the made channel, which
the repository does not write approvers on (C.10, as ruled at
boomdrivedev/blueprints 088430c).

#### Scenario: Two approvers on prod

- **WHEN** the manual installation `prod` names `stable` and `approvers = ["@release", "@ops"]`
- **THEN** the channel `prod` takes the teams `@release` and `@ops` as its approvers

### Requirement: A line under an installation's channel names no approvers

A line under a channel an installation's words make that names
`approvers` SHALL be unreadable naming its table, since who may ask for
it is written on the installation (C.10).

#### Scenario: A line under prod naming approvers

- **WHEN** `[channels.prod]` names `approvers = ["@release"]` while the manual installation `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

### Requirement: A given channel's promoters sign the policy's moves of it

The policy for a channel the givens hold and the table in force lists SHALL
name as its promoters, who sign the policy's moves of it, the signers
`[signers]` lets claim a promotion, a computer's key among them as a
workflow's identity is (`a-channel-move-is-signed-by-whoever-makes-it`),
whatever a line under the channel names. A policy's move of it signed by any
other signer SHALL be refused naming the promotion and those signers (9, 116).

#### Scenario: Main's CI job moves beta

- **WHEN** the policy file names `main` with kinds `promotion` alone and writes no channel, and `timber follow` signing as `main` runs on a published version
- **THEN** `beta` moves, and its promotion claim is made by `main`, naming `ci` as its asker's kind

#### Scenario: A line naming another signer

- **WHEN** `[signers]` lets `main` alone claim a promotion, `[channels.beta]` requires a verdict signed by `laptop`, and `timber follow` signing as `laptop` runs on a published version
- **THEN** `beta`'s move is refused naming the promotion and `main`, and nothing is appended

#### Scenario: A computer's key moves beta

- **WHEN** the policy file names `studio` by its host key with kinds `provenance` and `promotion` and writes no channel, and `timber follow` signing as `studio` runs on a version that `studio` published
- **THEN** `beta` moves, and its promotion claim is made by `studio`, naming `ci` as its asker's kind

### Requirement: The policy's move and the drive store learn a channel through the answer

The policy's move SHALL find the auto channels it moves, and each move
the channel, its promotion policy, its binding and who may sign it,
only through the policy seam's channels answer and policy for each
channel, reading no key of the policy file themselves (131, core.1,
core.2).

#### Scenario: The policy's move over a fake policy

- **WHEN** `timber follow` runs on a published version over a fake policy that lists `edge` auto, and a repository whose history holds no policy file
- **THEN** `edge` moves, and nothing of the repository's history but its landed head and its tags is read

### Requirement: A manual installation has a channel of its own

An installation whose `policy` is `manual` SHALL give it a channel of
its own, named for the installation, in the component of the channel it
names and bound to that channel, moved only at an asking (41, 97,
C.10). An installation whose `policy` is `auto`, or unwritten, SHALL
make no channel.

#### Scenario: prod waits on stable

- **WHEN** the installation `prod` names the channel `stable` and `policy = "manual"`
- **THEN** the channels answer lists `prod`, bound to `stable`, beside `beta` and `stable`

#### Scenario: An installation that moves on its own

- **WHEN** the installation `site` names the channel `stable` and writes no `policy`
- **THEN** no channel named `site` is listed

#### Scenario: Who may say yes to prod

- **WHEN** the manual installation `prod` names `stable` and `approvers = ["@release"]`
- **THEN** `prod` is listed bound to `stable`, and its policy names the team `@release` as its approvers

### Requirement: An after installation has a channel bound to theirs

An installation that names `after` SHALL be given a channel of its own,
named for it and bound to the channel the installations it names follow:
the channel of its own where one has one, and the channel it names
otherwise (37, C.10). Installations named that follow different
channels, an installation not declared, or one that names itself again
through `after` SHALL make the channels unreadable naming the table.

#### Scenario: eu after us

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `us` bound to `stable` and `eu` bound to `us`

#### Scenario: Two installations named that follow two channels

- **WHEN** `eu` names `after = ["us", "asia"]`, and `us` follows `stable` while `asia` follows `beta`
- **THEN** the channels are unreadable naming `eu`'s table, `us` and `asia`

### Requirement: A made channel takes its installation's policy

A channel a manual installation makes SHALL be manual, moved by a
person's move alone, and one an `after` makes SHALL be auto, moved by
the policy's move alone: on its installations' reports, or, where its
installation names `soak_time`, on its requirements, its installations'
soaks among them (41, 43, 97, C.10).

#### Scenario: prod's channel is manual

- **WHEN** the installation `prod` names `stable` and `policy = "manual"`
- **THEN** the channels answer lists `prod` manual and bound to `stable`

#### Scenario: eu's channel is auto

- **WHEN** `us` names `stable` with `policy = "manual"`, and `eu` names `stable` with `after = ["us"]`
- **THEN** the channels answer lists `eu` auto, bound to `us` and coming after `us`, and `us` manual and bound to `stable`
