## MODIFIED Requirements

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words, `runs`, `address` and
`agents`, and no others: its `channel`, `policy` (`auto` or `manual`,
`auto` where unwritten), `after`, installations of the same component,
`target`, `runs`, what runs its apply (`an-apply-runs-wherever-the-operator-binds-it`),
`address`, `agents`, and, where the installation is manual, `approvers`,
the teams whose members may say yes, read as a channel's `approvers` is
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

#### Scenario: An installation naming its rules for agents' acts

- **WHEN** `[installations.site]` names `channel = "stable"`, and `[installations.site.agents]` names `policy = "auto"`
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

### Requirement: An installation's words outside C.10 are unreadable

Any `policy` but `auto` or `manual`, or a `channel` the file does not
declare, give or make, SHALL be unreadable naming the table.
`approvers` on an installation that is not manual SHALL be unreadable
naming the table and the key, since no one says yes to it. Any key but
`channel`, `policy`, `after`, `target`, `runs`, `address`, `agents` and
`approvers` SHALL be unreadable naming the table and the key, since a
target's own settings sit in the target's table and nowhere else (C.10).

#### Scenario: A channel the file does not give

- **WHEN** `[installations.site]` names `channel = "nightly"`, which the file neither declares, gives nor makes
- **THEN** the channels are unreadable naming `[installations.site]`

#### Scenario: A workflow named beside the installation's words

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `workflow = "deploy.yml"`
- **THEN** the channels are unreadable naming `[installations.site]` and `workflow`

#### Scenario: A domain named beside the installation's address

- **WHEN** `[installations.site]` names `channel = "stable"`, `address = "https://site.acme.example"` and `domain = "site.acme.example"`
- **THEN** the channels are unreadable naming `[installations.site]` and `domain`

#### Scenario: A key of the agents' rules written on the installation

- **WHEN** `[installations.site]` names `channel = "stable"` and `access = "1h"`
- **THEN** the channels are unreadable naming `[installations.site]` and `access`

## ADDED Requirements

### Requirement: An installation's `agents` holds its rules for agents' acts

An installation's table MAY hold `agents`, a table of its rules for an
agent's act through a connection that names the installation, in the
gate's words: `policy`, `auto` or `manual`, and, where manual,
`approvers`, teams read as an installation's are, and `access`, the
longest temporary access a yes may grant. The profile SHALL answer them
with the installation, and they SHALL change nothing of its channel
(`an-agents-act-passes-its-installations-rules`).

#### Scenario: Staging's acts go at once

- **WHEN** the file declares `control-plane`, `[installations.control-plane.staging]` names `channel = "beta"`, and `[installations.control-plane.staging.agents]` names `policy = "auto"`
- **THEN** installations answers `staging` of `control-plane` following `beta`, its agents' acts `auto`, naming no approver and no access

#### Scenario: Production's acts wait on a team of their own

- **WHEN** `[installations.control-plane.production]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`, and its `agents` table names `policy = "manual"`, `approvers = ["@ops"]` and `access = "1h"`
- **THEN** installations answers `production` waiting on `@release`, its agents' acts `manual`, waiting on `@ops`, with the access `1h`

#### Scenario: Rules written inline

- **WHEN** `[installations.site]` names `channel = "stable"` and `agents = { policy = "auto" }`
- **THEN** installations answers `site`, its agents' acts `auto`, as when the rules are written as a table of their own

#### Scenario: Acts that wait on an installation that moves on its own

- **WHEN** `[installations.site]` names `channel = "beta"`, and `[installations.site.agents]` names `policy = "manual"` and `approvers = ["@ops"]`
- **THEN** installations answers `site` following `beta`, not waiting, and `site` makes no channel, its agents' acts `manual`, waiting on `@ops`

### Requirement: An installation that writes no rules for agents' acts waits as manual does

An installation that writes no `agents`, or whose `agents` writes no
`policy`, SHALL answer its agents' acts `manual`. Where its `agents`
names no `approvers`, the profile SHALL answer the installation's own
`approvers`, or none named where it names none, so one set of approvers
serves its promotions and its agents' acts
(`an-agents-act-passes-its-installations-rules`).

#### Scenario: A manual installation that writes no rules

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`, and no `agents`
- **THEN** installations answers `prod`, its agents' acts `manual`, waiting on `@release`, with no access

#### Scenario: An installation that moves on its own and writes no rules

- **WHEN** `[installations.site]` names `channel = "beta"`, and no `agents`
- **THEN** installations answers `site`, its agents' acts `manual`, naming no approver, with no access

#### Scenario: Rules that write no policy

- **WHEN** `[installations.site.agents]` names `access = "30m"` alone
- **THEN** installations answers `site`, its agents' acts `manual`, naming no approver, with the access `30m`

#### Scenario: Rules that name no approver of their own

- **WHEN** `[installations.prod]` names `channel = "stable"`, `policy = "manual"` and `approvers = ["@release"]`, and `[installations.prod.agents]` names `policy = "manual"` and `access = "15m"`
- **THEN** installations answers `prod`, its agents' acts `manual`, waiting on `@release`, with the access `15m`

### Requirement: An `access` is one hour or less, carried as written

An `access` SHALL be text in the form of a soak's `soak_time`
(`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`): a
whole number from 1 with no leading zero, then `m` or `h`, naming at
most one hour, since a yes grants temporary access for at most one hour
(`a-yes-grants-temporary-access-for-one-task`). The profile SHALL carry
it as written, and answer none where it is unwritten, which reads as one
hour.

#### Scenario: Thirty minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "30m"`
- **THEN** installations answers `prod` with the access `30m`, as written

#### Scenario: Sixty minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "60m"`
- **THEN** installations answers `prod` with the access `60m`, as written, never `1h`

#### Scenario: No access written

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` alone
- **THEN** installations answers `prod` with no access, which reads as one hour

#### Scenario: Two hours

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "2h"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: Sixty-one minutes

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "61m"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying a yes grants temporary access for at most one hour

#### Scenario: A day

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "1d"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying an access is a whole number and `m` or `h`

#### Scenario: A number

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = 60`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`, saying an access is a whole number and `m` or `h`

#### Scenario: No time

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `access = "0m"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `access`

### Requirement: Rules for agents' acts outside their form are unreadable

An `agents` that is no table, a `policy` but `auto` or `manual`,
`approvers` or `access` under `auto`, an empty `approvers` or one naming
no team, and any key but `policy`, `approvers` and `access` SHALL make
the channels and the installations unreadable, naming the installation's
`agents` table and the key. A `require` SHALL be refused saying an
agent's act carries no artifact that a claim is required of.

#### Scenario: Rules that are no table

- **WHEN** `[installations.site]` names `channel = "stable"` and `agents = "auto"`
- **THEN** the channels and the installations are unreadable naming `[installations.site.agents]`, saying it is a table of `policy`, `approvers` and `access`

#### Scenario: A policy word there is not

- **WHEN** `[installations.prod.agents]` names `policy = "sometimes"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `sometimes`

#### Scenario: Approvers of acts that go at once

- **WHEN** `[installations.site.agents]` names `policy = "auto"` and `approvers = ["@ops"]`
- **THEN** the channels and the installations are unreadable naming `[installations.site.agents]` and `approvers`, saying only a manual act waits for a yes

#### Scenario: An access for acts that go at once

- **WHEN** `[installations.site.agents]` names `policy = "auto"` and `access = "1h"`
- **THEN** the channels and the installations are unreadable naming `[installations.site.agents]` and `access`, saying only a manual act waits for a yes

#### Scenario: A person named as an approver

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `approvers = ["chuck"]`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `chuck`, saying approvers names teams of the account

#### Scenario: An empty approvers list

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `approvers = []`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]`

#### Scenario: A required claim for an act

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `require = [{ kind = "review", signers = ["qa"] }]`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `require`, saying an agent's act carries no artifact that a claim is required of

#### Scenario: Another key

- **WHEN** `[installations.prod.agents]` names `policy = "manual"` and `ttl = "1h"`
- **THEN** the channels and the installations are unreadable naming `[installations.prod.agents]` and `ttl`, saying the rules hold `policy`, `approvers` and `access`
