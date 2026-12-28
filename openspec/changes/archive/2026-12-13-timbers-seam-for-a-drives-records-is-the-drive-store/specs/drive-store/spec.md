## MODIFIED Requirements

### Requirement: A Published event's link may be left out

The `Published` event's `link` SHALL NOT be required, so an event
written before links were carried reads as written, and a publish with
no link, as a rebuild of an index that carries none records it, is
written with none. A `link` that is there SHALL name both its digest and
its envelope (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: An event written before links

- **WHEN** a store holds a `Published` event that names no `link`, as one written before this change, and the publishes are asked
- **THEN** the event passes its check, and the drive store answers its publish with no link

#### Scenario: A link with no digest

- **WHEN** a `Published` event whose `link` names an envelope and no digest is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

### Requirement: Each policy a landing declares is a Declared event of its installations and channels

Each policy the drive store writes SHALL be one `Declared` event naming the
repository, the branch, the landed revision, each installation with its
component, the channel it follows, what runs its apply or none and its
address or none, each channel in force with its component, the channel
it is bound to or none and the installations it comes after, and the
moment (`timbers-records-are-events-of-its-store-for-each-drive`). It
SHALL hold no envelope and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the drive store a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
- **THEN** the store holds one `Declared` event naming `4f2a9c1`, `main`, `production` of `repository` following `stable` with `applied_by` `{ "by": "ci", "name": "github-actions" }`, and the channel `eu` of `repository` bound to `us` and coming after `us`, and no envelope and no target

#### Scenario: An installation that names nothing that runs its apply

- **WHEN** a policy whose `site` follows `beta` and writes no `runs` is recorded
- **THEN** its `Declared` event names `site` following `beta` with `applied_by` none

#### Scenario: An installation at its address

- **WHEN** a policy whose `production` follows `stable` at the address `https://acme.example` is recorded
- **THEN** its `Declared` event names `production` following `stable` with `address` `"https://acme.example"`

#### Scenario: An installation the policy gives no address

- **WHEN** a policy whose `site` follows `beta` and gives no address is recorded
- **THEN** its `Declared` event names `site` following `beta` and holds no `address` for it

### Requirement: Version 1 names what follows a channel an installation

Each event of version 1 that names what follows a channel SHALL name it
`installation`, `Declared` SHALL hold its list as `installations`, and
a channel's `after` SHALL list installations. Only beta releases carry
version 1, so it SHALL change in place
(`a-released-schema-version-never-changes`), and an event a store holds
under the key of before SHALL be cleaned up by hand, never read by a
key of its own.

#### Scenario: A report's event names its installation

- **WHEN** apply converges `srv` and the drive store records its report
- **THEN** the store's `Reported` event names `srv` under `installation`

#### Scenario: An event under the key of before

- **WHEN** a `v1.Reported` event naming its installation under `environment` is checked against version 1's file <!-- boom: allow environment -->
- **THEN** the check refuses it, as any event its version's file does not hold

### Requirement: A Declared installation's address may be left out

A `Declared` event's installation SHALL NOT require `address`, so an
event written before addresses reads as written and an installation with
no address is written with none. An `address` that is there SHALL be
text that starts `https://` and holds no space, a limit both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`). Version 1 SHALL
take it in place, on the user's answer for this bolt, as no store holds
an event of version 1.

#### Scenario: An event written before addresses

- **WHEN** a store holds a `Declared` event whose installations name no `address`, as one written before this change, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each of its installations with no address

#### Scenario: An address over http

- **WHEN** a `Declared` event whose installation names `address` `"http://site.acme.example"` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The policies table keeps each address

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` and `prod` with no address is recorded in `timber_local`
- **THEN** the row of `policies` holds the installations as the event holds them, `staging` with its `address` and `prod` with none

### Requirement: A Declared channel's gate may be left out

Version 1 SHALL take `policy`, `require` and `approvers` in place, none
of them required, so an event written before them reads as written,
each of its channels naming no promotion policy, no claim and no
approver (`a-released-schema-version-never-changes`).

#### Scenario: An event written before the gate's words

- **WHEN** a store holds a `Declared` event whose channels name no `policy`, `require` or `approvers`, as one written before this change, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each of its channels with no promotion policy, no claim and no approver

### Requirement: A Declared channel's gate holds to limits both ends check

A `Declared` channel's `policy` SHALL be `auto` or `manual`, each
`kind` in its `require` the name of one of timber's claim kinds, and
each check, installation, signer and member id text of one character
or more, limits that both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: A promotion policy there is not

- **WHEN** a `Declared` event whose channel names `policy` `"sometimes"` is checked against version 1
- **THEN** version 1 refuses it naming the event, and timber's event for version 1 has no word for it to write

#### Scenario: A claim kind there is not

- **WHEN** a `Declared` event whose channel's `require` names the kind `"vibe"` is checked against version 1
- **THEN** version 1 refuses it naming the event, and timber's event for version 1 has no word for it to write

#### Scenario: Every claim kind written and read back

- **WHEN** a policy whose channel requires one claim of each of timber's claim kinds is recorded, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each claim with its kind as given

#### Scenario: An approver of no characters

- **WHEN** a `Declared` event whose channel names `approvers` `[""]` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

### Requirement: Each signed policy is a PolicySigned event carrying its claim

Each signed policy that the drive store holds SHALL be one `PolicySigned`
event. The event names the repository, the branch, the landed revision
and the policy's digest. It carries the envelope whole, as the member
signed it, with its digest, so a verify checks its signature as it checks
a move's. The signed policies SHALL be the `PolicySigned` events in their
order.

#### Scenario: A signed policy's event

- **WHEN** `chuck` signs the policy at revision `4f2a9c1` on `main`, and it is recorded
- **THEN** the store holds one `PolicySigned` event naming `4f2a9c1`, `main` and the policy's digest, whose envelope is byte for byte the one `chuck` signed
