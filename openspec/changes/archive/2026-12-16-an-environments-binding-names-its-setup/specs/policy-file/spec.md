# Spec Delta

## ADDED Requirements

### Requirement: An installation applied in CI names its setup

An installation whose `runs` is a `ci` binding MAY name its setup with
`setup`: one name, or a list of names in the order of their install.
The profile SHALL answer the installation with each name in that order,
as written, and SHALL judge no name but for its form: the action that
installs a setup knows which it installs
(`an-installation-applied-in-ci-names-its-setup`).

#### Scenario: One setup

- **WHEN** `[installations.control-plane.staging]` names `channel = "beta"`, `runs = { ci = "github-actions" }` and `setup = "proto"`
- **THEN** the installations answer `staging` of `control-plane`, applied by the CI service `github-actions`, with the setup `proto`

#### Scenario: Two setups in the order of their install

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ["mise", "proto"]`
- **THEN** the installations answer `site` with the setup `mise` and then `proto`

#### Scenario: A name the profile does not know

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = "acme-tools"`
- **THEN** the installations answer `site` with the setup `acme-tools`, as written

### Requirement: An installation that writes no `setup` names none

An installation whose table writes no `setup`, or writes `setup = []`,
SHALL be answered naming no setup, never a setup the profile chose for
it.

#### Scenario: A file from before `setup`

- **WHEN** `[installations.site]` names `channel = "stable"` and `runs = { ci = "github-actions" }`, and no `setup`
- **THEN** the installations answer `site` applied by the CI service `github-actions`, naming no setup

#### Scenario: An empty list

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = []`
- **THEN** the installations answer `site` naming no setup

### Requirement: A `setup` outside its form is unreadable

A `setup` that is neither a name nor a list, an empty name, a list
holding anything but names, or a list naming one setup twice SHALL make
the channels and the installations unreadable, naming the
installation's table and `setup`, and saying that a setup is one name
or a list of names in the order of their install, each named once.

#### Scenario: A setup that is a number

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = 1`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`, saying a setup is one name or a list of names, each named once

#### Scenario: A setup given a table

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = { proto = "0.63.1" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A setup of no name

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ""`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A list holding a number

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ["proto", 1]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: One setup named twice

- **WHEN** `[installations.site]` names `runs = { ci = "github-actions" }` and `setup = ["proto", "proto"]`
- **THEN** the channels and the installations are unreadable naming `[installations.site]`, `setup` and `proto`

### Requirement: Only an installation applied in CI names a setup

A `setup` that names a setup, on an installation whose `runs` is a
`kind` or a `schedule` binding or that writes no `runs`, SHALL make the
channels and the installations unreadable, naming the installation's
table and `setup`, and saying that only an installation whose `runs`
names `ci` names a setup: a kind's host and a scheduler's machine keep
their own tools (`an-installation-applied-in-ci-names-its-setup`).

#### Scenario: A kind's installation naming a setup

- **WHEN** `[installations.cache]` names `runs = { kind = "timber/apply" }` and `setup = "proto"`
- **THEN** the channels and the installations are unreadable naming `[installations.cache]` and `setup`, saying only an installation whose `runs` names `ci` names a setup

#### Scenario: An installation naming a setup and no `runs`

- **WHEN** `[installations.site]` names `channel = "stable"` and `setup = "proto"`, and no `runs`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A scheduler's installation naming no setup

- **WHEN** `[installations.close]` names `runs = { schedule = "dagu" }` and `setup = []`
- **THEN** the installations answer `close` applied by the scheduler `dagu`, naming no setup

## MODIFIED Requirements

### Requirement: The installations' words are read

An installation's keys SHALL be C.10's words, `runs`, `setup`, `address`
and `agents`, and no others: its `channel`, `policy` (`auto` or
`manual`, `auto` where unwritten), `after`, installations of the same
component, `target`, `runs`, what runs its apply (`an-apply-runs-wherever-the-operator-binds-it`),
`setup`, `address`, `agents`, and, where it is manual, `approvers`, the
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

#### Scenario: An installation naming its rules for agents' acts

- **WHEN** `[installations.site]` names `channel = "stable"`, and `[installations.site.agents]` names `policy = "auto"`
- **THEN** the channels answer is read, and `site` makes no channel

#### Scenario: An installation naming its setup

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }` and `setup = "proto"`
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
`channel`, `policy`, `after`, `target`, `runs`, `setup`, `address`,
`agents` and `approvers` SHALL be unreadable naming the table and the
key, since a target's own settings sit in the target's table and
nowhere else (C.10).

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

#### Scenario: A toolchain named beside the installation's setup

- **WHEN** `[installations.site]` names `channel = "stable"`, `runs = { ci = "github-actions" }`, `setup = "proto"` and `toolchain = "devenv"`
- **THEN** the channels are unreadable naming `[installations.site]` and `toolchain`
