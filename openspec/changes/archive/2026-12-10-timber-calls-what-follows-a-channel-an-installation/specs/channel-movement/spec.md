## RENAMED Requirements

- FROM: `### Requirement: An environment's channel is read as any channel`
- TO: `### Requirement: An installation's channel is read as any channel`

- FROM: `### Requirement: Who may ask for a manual environment's channel is named on the environment`
- TO: `### Requirement: Who may ask for a manual installation's channel is named on the installation`

- FROM: `### Requirement: A line under an environment's channel names no approvers`
- TO: `### Requirement: A line under an installation's channel names no approvers`

## MODIFIED Requirements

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

- **WHEN** the file declares no component and holds `[channels.alpha]` and nothing under it
- **THEN** the channels answer lists `alpha` moving on each publish with prereleases beside `beta` and `stable`, and the policy for `alpha` names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: lts of one component

- **WHEN** the file declares `lib` and `web` and holds `[channels.lib.lts]`
- **THEN** `lts` of `lib` is listed bound to `stable` of `lib`, and no `lts` of `web` is listed

#### Scenario: A held channel not written

- **WHEN** the file writes no `alpha`, and an installation names `channel = "alpha"`
- **THEN** the channels are unreadable naming the installation's table and `alpha`, and the policy for `alpha` alone is absent naming the channel

#### Scenario: A key that would switch a given off

- **WHEN** `[channels.beta]` names `on = false`
- **THEN** the channels are unreadable naming `[channels.beta]` and `on`, and saying that writing a channel's table is the switch and that `beta` and `stable` stay on

### Requirement: Who may ask for a channel

A channel moved by an asking, one that moves by a promotion alone, is
bound, or is made by a manual installation, SHALL be moved by a person's
move signed by any signer `[signers]` lets claim a promotion, a key
standing for the person, unless its table names `approvers`, signers
the policy names, and then only by one of them (C.10). The same key
under a given SHALL narrow who may ask for it, and SHALL never widen
who signs (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: stable narrowed to one asker

- **WHEN** `[signers.ops]` and `[signers.desk]` may both claim a promotion, `[channels.stable]` names `approvers = ["ops"]`, and the host signing as `desk` promotes to `stable` a version `beta` has held
- **THEN** the promotion is refused naming `desk` as the asker and `ops` as who may ask, and nothing is signed or appended

#### Scenario: The approver asks

- **WHEN** the same policy, and the host signing as `ops` promotes to `stable` a version `beta` has held
- **THEN** `stable` moves, its claim made by `ops`, naming `ops` as who asked and `person` as its asker's kind

#### Scenario: lts moves only at an asking

- **WHEN** `[channels.lts]` is written, and `timber follow` runs on a published version
- **THEN** `beta` moves and `lts` does not, and `lts` moves only at a person's move of it

### Requirement: An installation's channel is read as any channel

A channel an installation's words make SHALL be listed, judged and moved
like a given channel: its policy requires the claims its line adds,
then, for one an `after` makes, a report of each installation it comes
after, and its promoters are the signers `[signers]` lets claim a
promotion (131, C.10). A line under it naming another way it moves
SHALL be unreadable naming its table, since the installation's words say
how it moves (C.10).

#### Scenario: Promoting prod

- **WHEN** `prod` is made by a manual installation bound to `stable`, and the host signing as a signer `[signers]` lets claim a promotion promotes to `prod` a version `stable` has held
- **THEN** `prod` moves, and its chain holds the promotion

#### Scenario: The policy of a channel an after makes

- **WHEN** `us` names `stable` with `policy = "manual"`, `eu` names `stable` with `after = ["us"]`, and the policy for `eu` is asked
- **THEN** it requires a report of `us` and no acceptance, and names the signers `[signers]` lets claim a promotion as its promoters

#### Scenario: A line under prod that rebinds it

- **WHEN** `[channels.prod]` names `bound_to = "beta"` while the manual installation `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

### Requirement: Who may ask for a manual installation's channel is named on the installation

Who may ask for a manual installation's channel SHALL be named by
`approvers` on the installation, `[installations.<installation>]`, which
the made channel takes as its own; never under the made channel, which
the repository does not write approvers on (C.10, as ruled at
boomdrivedev/blueprints 088430c).

#### Scenario: Two approvers on prod

- **WHEN** the manual installation `prod` names `stable` and `approvers = ["ci", "ops"]`
- **THEN** the channel `prod` takes `ci` and `ops` as the signers that may ask for it

### Requirement: A line under an installation's channel names no approvers

A line under a channel an installation's words make that names
`approvers` SHALL be unreadable naming its table, since who may ask for
it is written on the installation (C.10).

#### Scenario: A line under prod naming approvers

- **WHEN** `[channels.prod]` names `approvers = ["ci"]` while the manual installation `prod` names `stable`
- **THEN** the channels are unreadable naming `[channels.prod]`

## REMOVED Requirements

### Requirement: A manual environment has a channel of its own

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A manual installation has a channel of its own".

### Requirement: An after environment has a channel bound to theirs

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "An after installation has a channel bound to theirs".

## ADDED Requirements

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

- **WHEN** the manual installation `prod` names `stable` and `approvers = ["ci"]`
- **THEN** `prod` is listed bound to `stable`, and its policy names `ci` as the one signer that may ask for it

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
