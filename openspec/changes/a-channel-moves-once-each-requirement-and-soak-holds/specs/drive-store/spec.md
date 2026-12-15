## MODIFIED Requirements

### Requirement: The policy event takes the publish's permission

The `Declared` event SHALL name `timber.publish` in `x-permission`, at
versions 1, 3 and 4, the permission of the `Published` event, since the
publish of a landing records both, and no other act records a policy.

#### Scenario: The event's permission

- **WHEN** `v1/Declared.schema.json`, `v3/Declared.schema.json`, `v4/Declared.schema.json` and `v1/Published.schema.json` of the pinned set are read
- **THEN** each names `timber.publish` in `x-permission`

### Requirement: Each policy a landing declares is a Declared event of its installations and channels

Each policy the drive store writes SHALL be one `v4.Declared` event
naming the repository, the branch, the landed revision, each
installation with its component, the channel it follows, what runs its
apply or none and its address or none, each channel in force with its
component, the channel it is bound to or none and the installations it
comes after, and the moment
(`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
hold no envelope and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the drive store a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
- **THEN** the store holds one `v4.Declared` event naming `4f2a9c1`, `main`, `production` of `repository` following `stable` with `applied_by` `{ "by": "ci", "name": "github-actions" }`, and the channel `eu` of `repository` bound to `us` and coming after `us`, and no envelope and no target

#### Scenario: An installation that names nothing that runs its apply

- **WHEN** a policy whose `site` follows `beta` and writes no `runs` is recorded
- **THEN** its `v4.Declared` event names `site` following `beta` with `applied_by` none

#### Scenario: An installation at its address

- **WHEN** a policy whose `production` follows `stable` at the address `https://acme.example` is recorded
- **THEN** its `v4.Declared` event names `production` following `stable` with `address` `"https://acme.example"`

#### Scenario: An installation the policy gives no address

- **WHEN** a policy whose `site` follows `beta` and gives no address is recorded
- **THEN** its `v4.Declared` event names `site` following `beta` and holds no `address` for it

### Requirement: A Declared installation's address may be left out

A `Declared` event's installation SHALL NOT require `address`, at
version 1, 3 or 4, so an event written before addresses reads as
written and an installation with no address is written with none. An
`address` that is there SHALL be text that starts `https://` and holds
no space, a limit both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: An event written before addresses

- **WHEN** a store holds a `v1.Declared` event whose installations name no `address`, as one written before addresses, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each of its installations with no address

#### Scenario: An address over http

- **WHEN** a `Declared` event whose installation names `address` `"http://site.acme.example"` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The policies table keeps each address

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` and `prod` with no address is recorded in `timber_local`
- **THEN** the row of `policies` holds the installations as the event holds them, `staging` with its `address` and `prod` with none

### Requirement: A Declared channel names its gate

Each channel of a `v4.Declared` event SHALL name its gate in the gate's
words beside `bound_to` and `after`: `policy`, `auto` or `manual`;
`require`, each claim a move into it requires, the claims each version
requires first, each tagged by its `kind` with its `signers` by the
policy's names and only the fields its kind takes; and `approvers`,
each team its policy names, `@<name>`
(`a-stores-gate-records-use-the-gates-words`).

#### Scenario: A manual stable and an auto beta

- **WHEN** a policy whose acceptance requires a verdict of `set:boot` from `sluice`, whose `stable` is manual, bound to `beta`, requires a review from `qa` and names the team `@release` as its approvers, and whose `beta` writes no line, is recorded
- **THEN** its `v4.Declared` event names `beta` with `policy` `"auto"`, `require` the verdict of `set:boot` by `sluice` and no `approvers`, and `stable` with `policy` `"manual"`, `require` that verdict and then the review by `qa`, and `approvers` `["@release"]`

#### Scenario: A manual channel that names no approver

- **WHEN** a policy whose `stable` is manual and names no approvers is recorded
- **THEN** its `v4.Declared` event names `stable` with `policy` `"manual"` and no `approvers`, which reads as none named

#### Scenario: The channel a manual installation makes

- **WHEN** a policy whose installation `prod` follows `stable`, manual, naming the team `@release` as its approvers, is recorded
- **THEN** its `v4.Declared` event names `prod` following the channel `prod`, and the channel `prod`, bound to `stable`, with `policy` `"manual"` and `approvers` `["@release"]`

#### Scenario: A channel an after makes

- **WHEN** a policy whose `eu` comes after `us`, and whose signer `deployer` may claim a report, is recorded
- **THEN** its `v4.Declared` event names `eu` with `policy` `"auto"`, and in `require` a report of `us` by `deployer`

#### Scenario: The policies table keeps each channel's gate

- **WHEN** a policy declaring `beta` auto and `stable` manual naming `@release` is recorded in `timber_local`
- **THEN** the row of `policies` holds the channels as the event holds them, each with its `policy`, its `require` and its `approvers`

#### Scenario: A suite and a soak before stable

- **WHEN** a policy whose `stable` requires a test of the suite `e2e` on `staging` by `qa` and then a soak of `staging` for `48h` by `deployer` is recorded
- **THEN** its `v4.Declared` event names in `stable`'s `require` `{ "kind": "test", "suite": "e2e", "installation": "staging", "signers": ["qa"] }` and then `{ "kind": "report", "installation": "staging", "soak_time": "48h", "signers": ["deployer"] }`

#### Scenario: A canary's soak

- **WHEN** a policy whose `eu` comes after `us` and names `soak_time = "1h"`, and whose signer `deployer` may claim a report, is recorded
- **THEN** its `v4.Declared` event names in `eu`'s `require` a report of `us` with `soak_time` `"1h"` by `deployer`

### Requirement: A Declared channel's gate may be left out

Versions 3 and 4 SHALL hold `policy`, `require` and `approvers`, none of
them required, and version 1 holds none of them, so a `v1.Declared`
reads with each of its channels naming no promotion policy, no claim and
no approver (`a-released-schema-version-never-changes`).

#### Scenario: An event written before the gate's words

- **WHEN** a store holds a `v1.Declared` event whose channels name no `policy`, `require` or `approvers`, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each of its channels with no promotion policy, no claim and no approver

### Requirement: A Declared channel's gate holds to limits both ends check

A `v4.Declared` channel's `policy` SHALL be `auto` or `manual`; each
claim of its `require` one of timber's kinds, a verdict alone naming a
check, a test alone a suite, a test or a report alone an installation,
every report one, and a report alone a soak time matching
`^[1-9][0-9]*[mhd]$`; each check, suite, installation and signer text of
one character or more; each approver `@` and a name with no `@` and no
white space: limits both ends check. Version 1 SHALL refuse a gate.

#### Scenario: A promotion policy there is not

- **WHEN** a `v4.Declared` event whose channel names `policy` `"sometimes"` is checked against version 4
- **THEN** version 4 refuses it naming the event, and timber's event for version 4 has no word for it to write

#### Scenario: A claim kind there is not

- **WHEN** a `v4.Declared` event whose channel's `require` names the kind `"vibe"` is checked against version 4
- **THEN** version 4 refuses it naming the event, and timber's event for version 4 has no word for it to write

#### Scenario: Every claim kind written and read back

- **WHEN** a policy whose channel requires one claim of each of timber's claim kinds that a channel may require, its report naming its installation, is recorded, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each claim with its kind as given

#### Scenario: An approver of no characters

- **WHEN** a `v3.Declared` event whose channel names `approvers` `[""]`, `["@"]` or `["mbr_7Q2"]` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: A soak with no installation

- **WHEN** a `v4.Declared` event whose channel requires `{ "kind": "report", "soak_time": "48h", "signers": ["deployer"] }` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: A soak time of a week

- **WHEN** a `v4.Declared` event whose channel requires a report of `staging` with `soak_time` `"1w"` is committed
- **THEN** the commit is refused naming the event and the reason

## ADDED Requirements

### Requirement: The policies table keeps each claim's suite and soak time

The store's tables SHALL write the row of `policies` for each
`v4.Declared` event as for a `v3.Declared`, each required claim with
its kind, its check, its suite, its installation, its soak time and its
signers, each none where the claim names none, and each claim of a
`v1.Declared` or `v3.Declared` with no suite and no soak time, so the
drive store answers every policy it holds through one reading.

#### Scenario: A soaked policy's row

- **WHEN** a policy whose `stable` requires a soak of `staging` for `48h` by `deployer` is recorded in `timber_local`, and the policies are asked
- **THEN** the row of `policies` holds that claim with the installation `staging` and the soak time `48h`, and the drive store answers it as recorded

#### Scenario: A v3 policy read with a v4 one

- **WHEN** a store holds a `v3.Declared` event, and a `v4.Declared` event recorded after it, and the policies are asked
- **THEN** the drive store answers both, the first's claims with no suite and no soak time
