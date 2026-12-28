## RENAMED Requirements

- FROM: `### Requirement: An approvers list naming no signer the file holds is unreadable`
- TO: `### Requirement: An approver that is no team is unreadable`

## MODIFIED Requirements

### Requirement: approvers names who may ask

A manual channel's table MAY name `approvers`, a list of teams of the
account, each `@<name>`, and the policy for the channel SHALL answer
them as its approvers; for a channel a manual installation makes, the
`approvers` its installation names (C.10,
`every-gate-names-its-approvers-as-members`). Where none is named, and
for every auto channel, the policy SHALL answer none named, with each
member `[signers]` lets claim a promotion as one that may sign a
person's move.

#### Scenario: Approvers under a given

- **WHEN** `[signers.ci]` names a workflow and `[signers.chuck]` and `[signers.dana]` each a member under `acme`, each with kinds `promotion`, and `[channels.stable]` names `approvers = ["@release"]`
- **THEN** the policy for `stable` names the team `@release` as its approvers and no member as one that may sign a person's move, and its promoters are `ci` alone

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

- **WHEN** `[channels.stable]` names `approvers = ["nobody"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `nobody`, saying approvers names teams of the account

### Requirement: An approver that is no team is unreadable

A name in `approvers` that is no team, `@` and a name of one character
or more holding no `@` and no white space, SHALL be unreadable naming
the table and the name, since a file names a gate's approvers as teams
and never a person (C.10, `every-gate-names-its-approvers-as-members`).
An empty list SHALL be unreadable naming the table, since it would read
as naming no one.

#### Scenario: An empty approvers list

- **WHEN** `[channels.stable]` names `approvers = []`
- **THEN** the channels are unreadable naming `[channels.stable]`

#### Scenario: A signer named as an approver

- **WHEN** `[signers.desk]` names a key and `kinds = ["promotion"]`, and `[channels.stable]` names `approvers = ["desk"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `desk`, saying it is no team

#### Scenario: A team of no name

- **WHEN** `[channels.stable]` names `approvers = ["@"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `@`

### Requirement: A line under a made channel naming approvers is unreadable

A line under a made channel naming `approvers` SHALL be unreadable
naming the table, saying that who may ask for it is written on the
installation, since the made channel takes its installation's (C.10, as
ruled at boomdrivedev/blueprints 088430c).

#### Scenario: Approvers under qa's channel

- **WHEN** the manual installation `qa` names `beta`, and `[channels.qa]` names `approvers = ["@release", "@ops"]`
- **THEN** the channels are unreadable naming `[channels.qa]`, saying who may ask for `qa` is written on `[installations.qa]`

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words, `runs` and `address`, and
no others: its `channel`, `policy` (`auto` or `manual`, `auto` where
unwritten), `after`, a list of installation names of the same component,
`target`, `runs`, what runs its apply (`an-apply-runs-wherever-the-operator-binds-it`),
`address`, and, where the installation is manual, `approvers`, the
teams whose members may say yes, read as a channel's `approvers` is
(C.10, as ruled at boomdrivedev/blueprints 088430c).

#### Scenario: An installation naming its target

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming what runs its apply

- **WHEN** `[installations.site]` names `channel = "stable"`, `target.nix_cache = { attic = "fleet:site" }` and `runs = { kind = "timber/apply" }`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming its address

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `address = "https://site.acme.example"`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation with a target's own key

- **WHEN** `[installations.site]` names `channel = "stable"` and `bucket = "example-site"`
- **THEN** the channels are unreadable naming `[installations.site]` and `bucket`, and saying a target's settings sit in the target's table

#### Scenario: A target naming two profiles

- **WHEN** `[installations.site]` names `channel = "stable"` and a `target` table with the keys `nix_cache` and `bucket`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: A target whose profile names no table

- **WHEN** `[installations.site]` names `target = { nix_cache = "fleet:site" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: Approvers in a manual installation's table

- **WHEN** `[signers.ci]` is declared and `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`
- **THEN** the channels answer lists `prod` bound to `stable`, and the policy for `prod` names the team `@release` as its approvers

#### Scenario: Approvers on an installation that moves on its own

- **WHEN** `[installations.site]` names `channel = "stable"` and `approvers = ["@release"]`, and no `policy`
- **THEN** the channels are unreadable naming `[installations.site]` and `approvers`

#### Scenario: An unknown policy word

- **WHEN** `[installations.prod]` names `policy = "sometimes"`
- **THEN** the channels are unreadable naming `[installations.prod]` and `sometimes`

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

- **WHEN** the manual installation `prod` names `stable`, and `[channels.prod]` names `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.prod]` and `approvers`, and saying who may ask for `prod` is written on `[installations.prod]`

#### Scenario: A manual installation named for a held given

- **WHEN** the fragment holds `lts` held, and `[installations.lts]` names `channel = "stable"` and `policy = "manual"`, and the file writes no `[channels.lts]`
- **THEN** the channels are unreadable naming `[installations.lts]`

### Requirement: The profile answers the installations the file declares

The policy file profile SHALL answer installations at a revision from the
file at that revision's tree and the table in force the channels are
read from, so the two never disagree (136, 65, rule core.22): each
installation, ordered by component and then name, the channel it follows,
the made one where it is manual or names `after`, whether it waits, its
`approvers` where manual, and its target's profile and settings, or
none.

#### Scenario: A cache installation in a component

- **WHEN** the file declares a component `swancloud-srv` and `[installations.swancloud-srv.cache]` names `channel = "beta"` and `target.nix_cache = { attic = "fleet:swancloud", closures = ["swancloud-srv"] }`
- **THEN** installations answers `cache` of `swancloud-srv`, following `beta` of `swancloud-srv`, not waiting, with the profile `nix_cache` and the settings `attic` and `closures` as written

#### Scenario: A manual installation follows its made channel

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`
- **THEN** installations answers `prod` following the channel `prod`, waiting on the team `@release`

#### Scenario: An installation with no target

- **WHEN** `[installations.prod]` names `channel = "stable"` and no `target`
- **THEN** installations answers `prod` with no target

#### Scenario: No installation declared

- **WHEN** the file at a revision declares no installation
- **THEN** installations answers an empty list

### Requirement: approvers under an auto channel is unreadable

`approvers` in the table in force of an auto channel SHALL be
unreadable naming the table and the key, saying that only a manual
channel waits for an approval, as on an installation whose policy is
`auto` (C.10,
`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).

#### Scenario: approvers under beta

- **WHEN** `[channels.beta]` names `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.beta]` and `approvers`, saying only a manual channel waits for an approval

#### Scenario: stable made auto, keeping its approvers

- **WHEN** `[channels.stable]` names `policy = "auto"` and `approvers = ["@release"]`
- **THEN** the channels are unreadable naming `[channels.stable]` and `approvers`

## REMOVED Requirements

### Requirement: An approver that is no member is unreadable

**Reason**: `approvers` names teams of the account, never a signer, so no approver is a signer's listing (`every-gate-names-its-approvers-as-members`).

**Migration**: Write each approver as a team, `@<name>`; a name that is no team is unreadable under `An approver that is no team is unreadable`.

### Requirement: An approver of a channel or a manual installation that may not claim a promotion is unreadable

**Reason**: `approvers` names teams of the account, never a signer, so no approver has kinds a `[signers]` table gives (`every-gate-names-its-approvers-as-members`).

**Migration**: Write each approver as a team, `@<name>`; a name that is no team is unreadable under `An approver that is no team is unreadable`.
