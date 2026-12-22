## MODIFIED Requirements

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
