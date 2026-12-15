## RENAMED Requirements

- FROM: `### Requirement: A require names no report`
- TO: `### Requirement: A require names a report only as a soak`

## MODIFIED Requirements

### Requirement: A require names a report only as a soak

A `require` entry of kind `report` that names no `soak_time` SHALL make
the file unreadable naming its table: a report is required of an
installation as a soak, naming the installation and its soak time, or
by the channel an `after` makes, of the installations it names (C.10,
`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`).

#### Scenario: A report a require names

- **WHEN** `[channels.us]` writes `require = [{ kind = "report", signers = ["deployer"] }]`
- **THEN** the policy file is unreadable naming `[channels.us]` and the report

#### Scenario: A report of an installation with no soak time

- **WHEN** `[channels.stable]` writes `require = [{ kind = "report", installation = "staging", signers = ["deployer"] }]`
- **THEN** the policy file is unreadable naming `[channels.stable]`, the report and `soak_time`

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words, `runs` and `address`:
its `channel`, `policy` (`auto` where unwritten), `after`, installations
of its component, `target`, `runs` (`an-apply-runs-wherever-the-operator-binds-it`),
`address`, `approvers` where it is manual, read as a channel's are,
`require` where it makes a channel, and `soak_time` where it names
`after`
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).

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

#### Scenario: A canary's second installation

- **WHEN** `[installations.us]` names `channel = "stable"`, and `[installations.eu]` names `channel = "stable"`, `after = ["us"]`, `soak_time = "1h"` and `require = [{ kind = "test", suite = "smoke", installation = "us", signers = ["deployer"] }]`
- **THEN** the channels answer is read, listing `eu` auto, bound to `stable` and coming after `us`

### Requirement: An installation's words outside C.10 are unreadable

Any `policy` but `auto` or `manual`, or a `channel` the file does not
declare, give or make, SHALL be unreadable naming the table.
`approvers` on an installation that is not manual SHALL be unreadable
naming the table and the key. Any key but `channel`, `policy`, `after`,
`target`, `runs`, `address`, `approvers`, `require` and `soak_time`
SHALL be unreadable naming the table and the key, since a target's own
settings sit in the target's table and nowhere else (C.10).

#### Scenario: A channel the file does not give

- **WHEN** `[installations.site]` names `channel = "nightly"`, which the file neither declares, gives nor makes
- **THEN** the channels are unreadable naming `[installations.site]`

#### Scenario: A workflow named beside the installation's words

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `workflow = "deploy.yml"`
- **THEN** the channels are unreadable naming `[installations.site]` and `workflow`

#### Scenario: A domain named beside the installation's address

- **WHEN** `[installations.site]` names `channel = "stable"`, `address = "https://site.acme.example"` and `domain = "site.acme.example"`
- **THEN** the channels are unreadable naming `[installations.site]` and `domain`

### Requirement: A given or made channel's policy is its line, promoted by the file's promoters

The policy for a given or made channel in force SHALL require the
claims its installation's `require` names, then those a line under it
names, in order, then, for one an `after` makes, its installations'
reports or soaks, and nothing else; and SHALL name as its promoters
every signer but a member that `[signers]` lets claim a promotion,
whatever the line names (C.10). A hand-declared channel's promoters
SHALL be the signers but members its `require` names that may claim
one.

#### Scenario: beta with no line

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.laptop]` kinds `provenance`, and no `[channels]`
- **THEN** the policy for `beta` requires no claim and names `ci` as its one promoter

#### Scenario: A member is no promoter

- **WHEN** `[signers.ci]` names kinds `promotion`, and `[signers.chuck]` lists a member under `acme` with kinds `promotion`
- **THEN** the policy for `beta` names `ci` as its one promoter, and `chuck` as one that may sign a person's move of `stable`

#### Scenario: A hand-declared channel's promoters

- **WHEN** `[channels.edge]` requires a provenance from `laptop`, a signer of kinds `provenance`, and `[signers.release]` with kinds `promotion` is named in its `require`
- **THEN** the policy for `edge` names `release` as its one promoter

#### Scenario: A given's line naming another signer

- **WHEN** `[signers.ci]` names kinds `promotion`, `[signers.box]` kinds `rebuild` alone, and `[channels.stable]` requires a rebuild from `box`
- **THEN** the policy for `stable` requires that rebuild alone, and names `ci` alone as its promoter

#### Scenario: A made channel's promoters

- **WHEN** `[signers.ci]` and `[signers.desk]` each name a key and kinds `promotion`, and the manual installation `prod` names `stable`
- **THEN** the policy for `prod` requires no claim and names `ci` and `desk` as its promoters

#### Scenario: An installation's require before its line's

- **WHEN** the manual installation `prod` names `require = [{ kind = "review", signers = ["qa"] }]`, and `[channels.prod]` requires a rebuild from `box`
- **THEN** the policy for `prod` requires the review by `qa`, then the rebuild by `box`

## ADDED Requirements

### Requirement: A test in a channel's require names its suite and its installation

A `require` entry of kind `test` in a channel's table, or an
installation's, MAY name `suite`, the suite it is of by the name the
policy gives it, text of one character or more, and `installation`, the
installation the suite passed on, and the policy for the channel SHALL
answer both
(`stable-moves-once-every-requirement-of-its-policy-holds`). An entry of
`[acceptance]`, `[layout]` or `[upstream]` naming either SHALL be
unreadable naming the table and the key.

#### Scenario: stable's suite on staging

- **WHEN** `[installations.staging]` follows `beta`, and `[channels.stable]` requires `{ kind = "test", suite = "e2e", installation = "staging", signers = ["qa"] }`
- **THEN** the policy for `stable` requires a test of the suite `e2e` on `staging` by `qa`

#### Scenario: A suite of no characters

- **WHEN** `[channels.stable]` requires `{ kind = "test", suite = "", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]` and `suite`

#### Scenario: A suite the claims each version requires name

- **WHEN** `[acceptance]` requires `{ kind = "test", suite = "e2e", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[acceptance]` and `suite`

### Requirement: A soak in a channel's require names its installation and its soak time

A `require` entry of kind `report` naming `installation` and `soak_time`
SHALL be a soak: that the installation ran the version, or a later one,
for the soak time with no failed apply and no move back
(`soak@8dc7f78bd4a9`,
`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`). The
policy for the channel SHALL answer it as a required report of that
installation with that soak time, by the signers it names.

#### Scenario: stable waits on staging's soak

- **WHEN** `[signers.deployer]` may claim a report, `[installations.staging]` follows `beta`, and `[channels.stable]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["deployer"] }`
- **THEN** the policy for `stable` requires a soak of `staging` for `48h` by `deployer`

#### Scenario: A soak in acceptance

- **WHEN** `[acceptance]` requires `{ kind = "report", installation = "staging", soak_time = "48h", signers = ["deployer"] }`
- **THEN** the policy file is unreadable naming `[acceptance]`

### Requirement: A soak time is a whole number of minutes, hours or days

A `soak_time` SHALL be text of a whole number from 1 and `m`, `h` or
`d`, such as `"30m"`, `"48h"` or `"2d"`, a day 24 hours, matching
`^[1-9][0-9]*[mhd]$`, the form the cloud's version 4 of timber's store
checks too; the profile SHALL answer it as written. Any other value
SHALL be unreadable naming the table and the value (58).

#### Scenario: Two days

- **WHEN** a soak names `soak_time = "2d"`
- **THEN** the policy answers the soak time `2d`, which is 172800 seconds

#### Scenario: A soak time of no unit

- **WHEN** a soak names `soak_time = "48"`
- **THEN** the policy file is unreadable naming the table and `48`

#### Scenario: A soak time of zero

- **WHEN** a soak names `soak_time = "0h"`
- **THEN** the policy file is unreadable naming the table and `0h`

### Requirement: A suite's or a soak's installation is one of the channel's component

The `installation` a test or a soak names SHALL be one the file
declares in the channel's component, whichever channel it follows. An
installation the file does not declare there SHALL make the channels
and the policy for the channel unreadable, naming the table and the
installation.

#### Scenario: A soak of an installation not declared

- **WHEN** `[channels.stable]` requires a soak of `qa`, and the file declares no installation `qa`
- **THEN** the policy file is unreadable naming `[channels.stable]` and `qa`

### Requirement: A channel that takes each publish requires nothing of an installation

A test naming an installation, or a soak, in the table in force of an
auto channel bound to no other SHALL be unreadable naming the table,
since that channel takes each publish at once and no installation runs
a version before a channel names it (C.10). A manual channel, or one
bound to another, MAY require either.

#### Scenario: beta waiting on a soak

- **WHEN** `[channels.beta]` requires a soak of `staging` for `1h`
- **THEN** the policy file is unreadable naming `[channels.beta]` and the soak

#### Scenario: A manual channel's soak

- **WHEN** `[channels.stable]`, manual and bound to `beta`, requires a soak of `staging` for `48h`
- **THEN** the policy for `stable` requires that soak

### Requirement: A check is named on a verdict alone

A `require` entry naming `check` SHALL be of kind `verdict`; one of any
other kind naming `check` SHALL be unreadable naming the table, the
kind and `check`, since a check is the landing's name of a verdict, and
version 4 of timber's store holds a check on a verdict alone.

#### Scenario: A review naming a check

- **WHEN** `[channels.stable]` requires `{ kind = "review", check = "cli:test", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]`, `review` and `check`

### Requirement: An installation's require is its channel's own claims

An installation that makes a channel, manual or naming `after`, MAY
name `require`, a list of entries in a channel's form, and its channel
SHALL require them first among its own claims. `require` on an
installation that makes no channel SHALL be unreadable naming the table
and the key, saying that the channel it follows names what a move into
it requires
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).

#### Scenario: eu waits for the smoke check on us

- **WHEN** `[installations.eu]` names `after = ["us"]` and `require = [{ kind = "test", suite = "smoke", installation = "us", signers = ["deployer"] }]`
- **THEN** the policy for `eu` requires the test of `smoke` on `us` by `deployer`, then a report of `us`

#### Scenario: require on an installation that makes no channel

- **WHEN** `[installations.site]` names `channel = "stable"` and `require = [{ kind = "review", signers = ["qa"] }]`
- **THEN** the channels are unreadable naming `[installations.site]` and `require`

### Requirement: An after installation's soak time makes each of its reports a soak

An installation naming `after` MAY name `soak_time`, in a soak time's
form, and the channel it makes SHALL require, in place of a report of
each installation it comes after, a soak of each for that time, by the
signers `[signers]` lets claim a report
(`a-canary-waits-for-the-first-installations-smoke-check-and-soak`).
`soak_time` on an installation naming no `after` SHALL be unreadable
naming the table and the key.

#### Scenario: eu soaks on us

- **WHEN** `[signers.deployer]` may claim a report, and `[installations.eu]` names `after = ["us"]` and `soak_time = "1h"`
- **THEN** the policy for `eu` requires a soak of `us` for `1h` by `deployer`

#### Scenario: A soak time with no after

- **WHEN** `[installations.site]` names `channel = "stable"` and `soak_time = "1h"`
- **THEN** the channels are unreadable naming `[installations.site]` and `soak_time`
