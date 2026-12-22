## RENAMED Requirements

- FROM: `### Requirement: timber's store has one schema in timber's repository`
- TO: `### Requirement: timber's store is built from the published schema set the shell pins`

## MODIFIED Requirements

### Requirement: timber's store is built from the published schema set the shell pins

timber's store SHALL be built from `stores/timber` of one commit of `boomdrivedev/schemas` that `devenv.yaml` pins, as the cloud publishes it, every version byte for byte; the shell SHALL name its folder in `TIMBER_PUBLISHED_SCHEMAS`, and the repository SHALL keep no schema of its own (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `weir-pins-the-published-schemas-as-an-input-of-its-shell`).

#### Scenario: The schema's folder

- **WHEN** the repository is listed, and `stores/timber` of the folder `TIMBER_PUBLISHED_SCHEMAS` names is read
- **THEN** the repository holds no `schema/`, and the pinned folder holds versions 1, 2 and 3, which weir's generator reads with no refusal

### Requirement: The committed Rust is what weir writes from the schema

The Rust of timber's events SHALL be what weir's generator writes from
`stores/timber` of the pinned schema set, and a task tagged
`check-static` SHALL fail, naming each file, where the committed Rust
differs from it, is missing or names no version, running no test and
writing nothing in the tree
(`each-stores-events-have-one-schema-and-one-generator`). So no version
changes in timber's tree but by a move of the pin.

#### Scenario: A schema changed and its Rust not

- **WHEN** one byte of the committed Rust of version 1 is changed
- **THEN** the task fails naming the generated file that differs

### Requirement: The store opens as the cloud speaks it

timber SHALL open each store speaking each version of the pinned schema
set, and keep no list of versions of its own, with the generated check,
so a commit of an event of a version the set does not hold, or that
fails its check, is refused whole on the host before the store takes it
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`,
`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: An event its check refuses

- **WHEN** a `Refused` event whose `words` are empty is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The spoken versions

- **WHEN** the versions timber speaks are read beside the versions of the generated Rust
- **THEN** they are the same

### Requirement: Each refused act is a Refused event

Each refusal that a publish, a move, an apply or a signed policy's
record answers SHALL be one `v3.Refused` event naming the repository,
the act (`publish`, `promote`, `apply` or `policy`), and the branch, the
revision, the component, version, channel, installation and index where
the act names them, the refusing source, its words verbatim, and the
moment. `accept` SHALL stay for events already written, and nothing
SHALL write it. An answer absent or unreadable SHALL record none.

#### Scenario: A publish refused

- **WHEN** a publish is refused because an output no verdict names, with the landing's words
- **THEN** the store holds one `v3.Refused` event of the act `publish` naming the revision, the source and its words verbatim

#### Scenario: The policy's move refused

- **WHEN** `timber follow` judges a version for `beta` whose artifact lacks a claim each version requires
- **THEN** the store holds one `v3.Refused` event of the act `promote` naming `beta`, the component, the version, the artifact and the claim found wanting

#### Scenario: A refusal of the act accept already written

- **WHEN** a store holds a `v1.Refused` event of the act `accept` that the gate wrote before
- **THEN** the store opens and reads the event as written, and no act records another of the act `accept`

#### Scenario: An apply unreadable

- **WHEN** apply cannot reach `srv`'s target
- **THEN** no `Refused` event is recorded

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed` is given a signed policy that a signer who is no counted approver signed
- **THEN** the store holds one `v3.Refused` event of the act `policy` naming the branch, the revision the signed policy names and the refusal's words

### Requirement: The policy event takes the publish's permission

The `Declared` event SHALL name `timber.publish` in `x-permission`, at
version 1 and at version 3, the permission of the `Published` event,
since the publish of a landing records both, and no other act records a
policy.

#### Scenario: The event's permission

- **WHEN** `v1/Declared.schema.json`, `v3/Declared.schema.json` and `v1/Published.schema.json` of the pinned set are read
- **THEN** each names `timber.publish` in `x-permission`

### Requirement: Each policy a landing declares is a Declared event of its installations and channels

Each policy the drive store writes SHALL be one `v3.Declared` event
naming the repository, the branch, the landed revision, each
installation with its component, the channel it follows, what runs its
apply or none and its address or none, each channel in force with its
component, the channel it is bound to or none and the installations it
comes after, and the moment
(`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
hold no envelope and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the drive store a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
- **THEN** the store holds one `v3.Declared` event naming `4f2a9c1`, `main`, `production` of `repository` following `stable` with `applied_by` `{ "by": "ci", "name": "github-actions" }`, and the channel `eu` of `repository` bound to `us` and coming after `us`, and no envelope and no target

#### Scenario: An installation that names nothing that runs its apply

- **WHEN** a policy whose `site` follows `beta` and writes no `runs` is recorded
- **THEN** its `v3.Declared` event names `site` following `beta` with `applied_by` none

#### Scenario: An installation at its address

- **WHEN** a policy whose `production` follows `stable` at the address `https://acme.example` is recorded
- **THEN** its `v3.Declared` event names `production` following `stable` with `address` `"https://acme.example"`

#### Scenario: An installation the policy gives no address

- **WHEN** a policy whose `site` follows `beta` and gives no address is recorded
- **THEN** its `v3.Declared` event names `site` following `beta` and holds no `address` for it

### Requirement: Version 1 names what follows a channel an installation

Each event of version 1 that names what follows a channel SHALL name it
`installation`, `Declared` SHALL hold its list as `installations`, and
a channel's `after` SHALL list installations. A stable set holds version
1, so it SHALL never change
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

A `Declared` event's installation SHALL NOT require `address`, at
version 1 or version 3, so an event written before addresses reads as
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

Each channel of a `v3.Declared` event SHALL name its gate in the gate's
words beside `bound_to` and `after`: `policy`, `auto` or `manual`;
`require`, each claim a move into it requires, the claims each version
requires first, each with its `kind`, its `check` or `installation`
where it names one, and its `signers` by the policy's names; and
`approvers`, each team its policy names, `@<name>`
(`a-stores-gate-records-use-the-gates-words`).

#### Scenario: A manual stable and an auto beta

- **WHEN** a policy whose acceptance requires a verdict of `set:boot` from `sluice`, whose `stable` is manual, bound to `beta`, requires a review from `qa` and names the team `@release` as its approvers, and whose `beta` writes no line, is recorded
- **THEN** its `v3.Declared` event names `beta` with `policy` `"auto"`, `require` the verdict of `set:boot` by `sluice` and no `approvers`, and `stable` with `policy` `"manual"`, `require` that verdict and then the review by `qa`, and `approvers` `["@release"]`

#### Scenario: A manual channel that names no approver

- **WHEN** a policy whose `stable` is manual and names no approvers is recorded
- **THEN** its `v3.Declared` event names `stable` with `policy` `"manual"` and no `approvers`, which reads as none named

#### Scenario: The channel a manual installation makes

- **WHEN** a policy whose installation `prod` follows `stable`, manual, naming the team `@release` as its approvers, is recorded
- **THEN** its `v3.Declared` event names `prod` following the channel `prod`, and the channel `prod`, bound to `stable`, with `policy` `"manual"` and `approvers` `["@release"]`

#### Scenario: A channel an after makes

- **WHEN** a policy whose `eu` comes after `us`, and whose signer `deployer` may claim a report, is recorded
- **THEN** its `v3.Declared` event names `eu` with `policy` `"auto"`, and in `require` a report of `us` by `deployer`

#### Scenario: The policies table keeps each channel's gate

- **WHEN** a policy declaring `beta` auto and `stable` manual naming `@release` is recorded in `timber_local`
- **THEN** the row of `policies` holds the channels as the event holds them, each with its `policy`, its `require` and its `approvers`

### Requirement: A Declared channel's gate may be left out

Version 3 SHALL hold `policy`, `require` and `approvers`, none of them
required, and version 1 holds none of them, so a `v1.Declared` reads
with each of its channels naming no promotion policy, no claim and no
approver (`a-released-schema-version-never-changes`).

#### Scenario: An event written before the gate's words

- **WHEN** a store holds a `v1.Declared` event whose channels name no `policy`, `require` or `approvers`, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each of its channels with no promotion policy, no claim and no approver

### Requirement: A Declared channel's gate holds to limits both ends check

A `v3.Declared` channel's `policy` SHALL be `auto` or `manual`, each
`kind` in its `require` the name of one of timber's claim kinds, each
check, installation and signer text of one character or more, and each
approver `@` and a name with no `@` and no white space, limits that
both ends check (`a-stores-schema-gives-only-limits-both-ends-check`).
Version 1 SHALL refuse a channel's gate.

#### Scenario: A promotion policy there is not

- **WHEN** a `v3.Declared` event whose channel names `policy` `"sometimes"` is checked against version 3
- **THEN** version 3 refuses it naming the event, and timber's event for version 3 has no word for it to write

#### Scenario: A claim kind there is not

- **WHEN** a `v3.Declared` event whose channel's `require` names the kind `"vibe"` is checked against version 3
- **THEN** version 3 refuses it naming the event, and timber's event for version 3 has no word for it to write

#### Scenario: Every claim kind written and read back

- **WHEN** a policy whose channel requires one claim of each of timber's claim kinds is recorded, and the policies are asked
- **THEN** the event passes its check, and the drive store answers each claim with its kind as given

#### Scenario: An approver of no characters

- **WHEN** a `v3.Declared` event whose channel names `approvers` `[""]`, `["@"]` or `["mbr_7Q2"]` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

### Requirement: Each signed policy is a PolicySigned event carrying its claim

Each signed policy that the drive store holds SHALL be one
`v3.PolicySigned` event. The event names the repository, the branch,
the landed revision and the policy's digest. It carries the envelope
whole, as the member signed it, with its digest, so a verify checks its
signature as it checks a move's. The signed policies SHALL be the
`PolicySigned` events in their order.

#### Scenario: A signed policy's event

- **WHEN** `chuck` signs the policy at revision `4f2a9c1` on `main`, and it is recorded
- **THEN** the store holds one `v3.PolicySigned` event naming `4f2a9c1`, `main` and the policy's digest, whose envelope is byte for byte the one `chuck` signed

### Requirement: The signed policy event takes the promotion's permission

The `PolicySigned` event SHALL name `timber.promote` in `x-permission`,
the permission of the `Promoted` event. Both record what a member signed
about who moves a channel, and a host that may record a person's move may
record the signed policy that decides who signs it.

#### Scenario: The event's permission

- **WHEN** `v3/PolicySigned.schema.json` and `v1/Promoted.schema.json` of the pinned set are read
- **THEN** each names `timber.promote` in `x-permission`

## ADDED Requirements

### Requirement: A start of an apply is held and is no row of timber's

The store SHALL hold each `v2.ApplyStarted` event, a start of an apply
that the cloud or timber's command line writes, and its materializer
SHALL write no row, since timber reads no start of an apply from its
store (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A start of an apply committed

- **WHEN** the first example of `v2.ApplyStarted` is committed with a publish, a policy and a refusal
- **THEN** the commit is taken, and the tables hold the rows of the publish, the policy and the refusal alone
