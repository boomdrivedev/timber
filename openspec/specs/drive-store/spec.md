# drive-store Specification

## Purpose
timber's store for each drive: where every publish, promotion, apply
report and refusal of a drive is kept as an event, made with weir as
every tool's store is, on one host with no cloud and synced through the
cloud with one.

## Requirements

### Requirement: timber's store has one schema in timber's repository

timber's store SHALL have one schema, `schema/v1/` of timber's
repository in weir's form: one file for each event, `Published`,
`Promoted`, `Reported`, `Refused`, `Declared` and `PolicySigned`, each
naming its one permission in `x-permission`, and one
`shared.schema.json` of the definitions they share
(`a-stores-schema-holds-one-file-for-each-event-with-its-permission`).
Each format SHALL be one that both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: The schema's folder

- **WHEN** `schema/v1/` is listed
- **THEN** it holds `Published.schema.json`, `Promoted.schema.json`, `Reported.schema.json`, `Refused.schema.json`, `Declared.schema.json`, `PolicySigned.schema.json` and `shared.schema.json`, and weir's generator reads it with no refusal

### Requirement: The committed Rust is what weir writes from the schema

The Rust of timber's events SHALL be what weir's generator writes from
`schema/v1/`, and a task tagged `check-static` SHALL fail, naming each
file, where the committed Rust differs from it, is missing or names no
version, running no test and writing nothing in the tree
(`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/Refused.schema.json` and the generated Rust is left as it was
- **THEN** the task fails naming the generated file that differs

### Requirement: The store opens as the cloud speaks it

timber SHALL open each store with the versions it lists as spoken, apart
from those its schema holds, and the generated check, so a commit of an
event of a version not listed, or that fails its check, is refused whole
on the host before the store takes it
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).
Each listed version SHALL be one the schema holds.

#### Scenario: An event its check refuses

- **WHEN** a `Refused` event whose `act` names no act of the schema is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The spoken versions

- **WHEN** the versions timber lists as spoken are read beside the versions of the generated Rust
- **THEN** each spoken version is one of them

### Requirement: A command's drive is the one it names, else local

A command SHALL take its drive from `--drive`, else `TIMBER_DRIVE`, else
`local`. A drive that is not of a drive's form, letters, digits, `-` and
`_`, SHALL refuse the command naming it before anything is read.

#### Scenario: No drive named

- **WHEN** `timber publish` runs with no `--drive` and no `TIMBER_DRIVE`
- **THEN** its publish is recorded in the store `timber_local`

#### Scenario: A drive of no drive's form

- **WHEN** `timber status --drive 'a b'` runs
- **THEN** it is refused naming the drive, and no store is opened

### Requirement: A drive's store is a folder of timber's state

The store of a drive SHALL be named `timber_` and the drive's id, and
kept in `stores/timber_<drive>/` of timber's state folder,
`$XDG_STATE_HOME/timber`, else `~/.local/state/timber`
(`a-store-of-a-drive-is-named-by-its-store-and-its-drive`,
`a-tool-opens-its-store-for-a-drive-through-weir-resident`). The
store SHALL keep its events across an opening.

#### Scenario: A store opened again

- **WHEN** a publish is recorded in the store of `local`, and a later command opens it
- **THEN** the store is the folder `stores/timber_local/` of timber's state folder, and the later command reads the publish

### Requirement: A drive's store syncs while an account's host.toml names it

Outside a GitHub Actions job, the store of a drive SHALL sync with its
object while the `host.toml` of an account in flume's configuration
folder names the drive, the first account in id order whose file reads
and names it, and SHALL have no backend otherwise
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`). In a
job, the store SHALL sync as the capability `ci-job-sync` says, and no
`host.toml` SHALL be read. The drive `local` SHALL never sync.

#### Scenario: A host with no host.toml

- **WHEN** a host holds no account's `host.toml` and a publish is recorded for the drive `d1`
- **THEN** the store `timber_d1` opens with no backend and opens no connection

#### Scenario: A host.toml that names the drive

- **WHEN** an account's `host.toml` names the drive `d1` and the serving process leads `timber_d1`
- **THEN** the store's backend is the cloud at that file's `cloud_origin`

#### Scenario: A host.toml in a job

- **WHEN** in a GitHub Actions job, an account's `host.toml` names the drive `d1`, and `timber_d1` is opened
- **THEN** the store's backend is not the cloud at that file's `cloud_origin`, and the file is not read

### Requirement: The serving process leads timber's stores

The host's one serving process SHALL lead timber's store for each drive
that a command asks of it, and sync it. Outside a GitHub Actions job, a
command SHALL ask the serving process for each act on a store, and SHALL
open the store alone, with no backend, for its own length, only where no
serving process answers
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
In a job, a command SHALL hold the store as `ci-job-sync` says.

#### Scenario: Two commands and the serving process

- **WHEN** the serving process runs, and two commands record a publish each in `timber_local` at once
- **THEN** both are recorded through the serving process, and neither command opens the store

#### Scenario: No serving process

- **WHEN** no serving process answers and `timber status` runs
- **THEN** status opens the store alone with no backend, and starts no serving process

#### Scenario: A serving process in a job

- **WHEN** in a GitHub Actions job a serving process answers, and `timber status --drive d1` reads the chain of `beta`
- **THEN** status does not ask the serving process, and opens `timber_d1` alone with the job's sync

### Requirement: A command that opens the store alone waits its turn

A command that opens a store alone SHALL wait up to 30 seconds for the
store that another command holds, and then answer unreadable naming the
store. Only a write to a drive that a `host.toml` names SHALL start the
serving process, which then leads the store; a read SHALL start none.

#### Scenario: A store held past the wait

- **WHEN** one command holds `timber_local` alone for longer than 30 seconds and a second command asks it
- **THEN** the second answers unreadable naming `timber_local`

#### Scenario: A write to a synced drive

- **WHEN** no serving process answers, an account's `host.toml` names `d1`, and a publish is recorded for `d1`
- **THEN** the serving process is started, and it records the publish and syncs `timber_d1`

### Requirement: Each publish is a Published event

A publish whose version's name moved to its index SHALL be one
`Published` event naming the repository, the component, the version, its
tag, the revision, the branch, the index's digest, the store as the
host's bindings name it, where the index names notes, the last release
tag and the commits they were rendered from, and the publish's link,
its envelope whole as signed with its digest. It SHALL hold no
artifact's bytes and no credential.

#### Scenario: A publish recorded

- **WHEN** `0.2.0` of `lib` is published by the host signing as `main` from revision `4f2a9c1` on `main`
- **THEN** the store holds one `Published` event naming `lib`, `0.2.0`, its tag, `4f2a9c1`, `main`, the index's digest and the store, and a link whose envelope verifies under `main` and is byte for byte the link attached to `0.2.0`'s index

### Requirement: Each promotion is a Promoted event carrying its claim

Each promotion a move appends, the policy's (`timber follow`) or a
person's (`timber promote`), SHALL be one `Promoted` event naming the
repository, the channel and its component, and carrying the promotion's
envelope whole, as signed, with its digest and the digest of the claim
it names as predecessor, so a verify checks its signature as before.
A channel's chain SHALL be the order of its `Promoted` events.

#### Scenario: A promotion's event

- **WHEN** the host signing as `desk` promotes `stable` of `lib` to `0.2.0`
- **THEN** the store holds one `Promoted` event naming `stable` of `lib`, whose envelope verifies under `desk` and is byte for byte the claim attached to `0.2.0`'s index

#### Scenario: The policy's move's event

- **WHEN** `timber follow 0.2.0` signing as `main` moves `beta` of `lib`
- **THEN** the store holds one `Promoted` event naming `beta` of `lib`, whose envelope verifies under `main` and names `ci` as its asker's kind and the publish as its cause

### Requirement: Each report is a Reported event carrying its claim

Each report an apply signs SHALL be one `Reported` event naming the
repository, the installation, its component and its channel, the index
the report is about, and carrying the report's envelope whole, as
signed, with its digest.

#### Scenario: A report's event

- **WHEN** apply converges `srv` on `0.4.0`'s index and signs its report
- **THEN** the store holds one `Reported` event naming `srv`, the index, and the report's envelope as signed

### Requirement: An event names its repository by its remote

Each event SHALL name its repository as the owner and name of its
landing's remote, lowercased, the name the serving process gives it
(one-serving-process-answers-a-host). A landing with no remote, or a
remote that names no owner and name, SHALL make each act on the store
unreadable naming the landing's remote.

#### Scenario: Two repositories in one drive

- **WHEN** `acme/app` and `acme/site` each promote `beta` in the drive `local`
- **THEN** each chain of `beta` holds its own repository's claim alone

#### Scenario: A landing with no remote

- **WHEN** the landing a checkout is bound to has no remote, and status reads the chain of `beta`
- **THEN** the chain is unreadable naming the landing's remote, and no store is opened

### Requirement: The store holds records and digests alone

The store SHALL hold no artifact's bytes, no notes' text and no
credential. The artifacts and the claims beside them SHALL stay in the
store the host binds.

#### Scenario: The events of a publish and a promotion

- **WHEN** a version with two artifacts is published and promoted
- **THEN** no event names an artifact's digest or holds its bytes, and each claim beside each artifact is still in the bound store

### Requirement: No event of the store is removed or rewritten

timber SHALL never remove or rewrite an event of its store, and its
tables SHALL keep a row for each event, so a chain reads every
promotion appended to it, a move back among them
(`a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved`).

#### Scenario: A promotion back

- **WHEN** `stable` is promoted to `0.2.0` and then back to `0.1.0`
- **THEN** the store holds both `Promoted` events, and `stable`'s chain answers both in order

### Requirement: A read says whether it was read from the source

A store with no backend SHALL answer as read from the source. A synced
store SHALL answer from the source only while its sync is connected and
no event waits to go; else as last read, with the moment it was last
read so and its sync's words, and unreadable with those words where it
was never read so.

#### Scenario: The drive local

- **WHEN** the chain of `beta` is read from `timber_local`
- **THEN** it is answered as read from the source

#### Scenario: A synced store cut off

- **WHEN** `timber_d1` was read from the source at a moment, then its sync loses its connection, and the chain of `beta` is read
- **THEN** the chain is answered as last read at that moment, with the sync's words

### Requirement: Status shows the store's sync

Status SHALL answer the sync of the drive's store beside its channels:
no backend, or whether it is connected, how many events wait to go, its
last error, and the cloud's refusal of a push with the event and the
reason, never an argument (`a-refused-push-waits-on-its-copy-and-is-shown`).

#### Scenario: A push the cloud refuses

- **WHEN** the cloud refuses a push of `v1.Refused` for a reason
- **THEN** status shows the store connected, the events that wait, and the refusal naming `v1.Refused` and the reason

### Requirement: Each refused act is a Refused event

Each refusal that a publish, a move, an apply or a signed policy's
record answers SHALL be one `Refused` event naming the repository, the
act (`publish`, `promote`, `apply` or `policy`), and the branch, the
revision, the component, version, channel, installation and index where
the act names them, the refusing source, its words verbatim, and the
moment. The schema's act SHALL keep `accept` for events already written,
and nothing SHALL write it. An answer absent or unreadable SHALL record
none.

#### Scenario: A publish refused

- **WHEN** a publish is refused because an output no verdict names, with the landing's words
- **THEN** the store holds one `Refused` event of the act `publish` naming the revision, the source and its words verbatim

#### Scenario: The policy's move refused

- **WHEN** `timber follow` judges a version for `beta` whose artifact lacks a claim each version requires
- **THEN** the store holds one `Refused` event of the act `promote` naming `beta`, the component, the version, the artifact and the claim found wanting

#### Scenario: A refusal of the act accept already written

- **WHEN** a store holds a `Refused` event of the act `accept` that the gate wrote before
- **THEN** the store opens and reads the event as written, and no act records another of the act `accept`

#### Scenario: An apply unreadable

- **WHEN** apply cannot reach `srv`'s target
- **THEN** no `Refused` event is recorded

#### Scenario: A signed policy refused

- **WHEN** `timber policy --signed` is given a signed policy that a signer who is no counted approver signed
- **THEN** the store holds one `Refused` event of the act `policy` naming the branch, the revision the signed policy names and the refusal's words

### Requirement: The policy event takes the publish's permission

The `Declared` event SHALL name `timber.publish` in `x-permission`, the
permission of the `Published` event, since the publish of a landing
records both, and no other act records a policy.

#### Scenario: The event's permission

- **WHEN** `schema/v1/Declared.schema.json` and `schema/v1/Published.schema.json` are read
- **THEN** each names `timber.publish` in `x-permission`

### Requirement: Each policy event is a row of the policies table

The store's tables SHALL keep a row of `policies` for each `Declared`
event, by its sequence, naming the repository, the branch, the
revision, the installations and channels as the event holds them, and
the moment, so the repository's newest policy event is its row of the
greatest sequence.

#### Scenario: Two policies of one repository

- **WHEN** two policies that differ are recorded for `acme/app` in `timber_local`
- **THEN** `policies` holds two rows of `acme/app`, the second's sequence the greater, each as its event holds it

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

### Requirement: The publishes table keeps each link

The store's tables SHALL keep, in the row of `publishes` for each
`Published` event, the link's digest and its envelope as the event holds
them, or none where it holds no link, so a reader checks a version's
publish from timber's store alone.

#### Scenario: A publish's row

- **WHEN** a publish with its link and a publish with none are recorded in `timber_local`
- **THEN** `publishes` holds two rows, the first naming the link's digest and its envelope as its event holds them, the second naming neither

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

### Requirement: A Declared channel names its gate

Each channel of a `Declared` event SHALL name its gate in the gate's
words beside `bound_to` and `after`: `policy`, `auto` or `manual`;
`require`, each claim a move into it requires, the claims each version
requires first, each with its `kind`, its `check` or `installation`
where it names one, and its `signers` by the policy's names; and
`approvers`, the member id of each approver it names
(`a-stores-gate-records-use-the-gates-words`).

#### Scenario: A manual stable and an auto beta

- **WHEN** a policy whose acceptance requires a verdict of `set:boot` from `sluice`, whose `stable` is manual, bound to `beta`, requires a review from `qa` and names the approver `chuck`, listed as `mbr_7Q2@acme`, and whose `beta` writes no line, is recorded
- **THEN** its `Declared` event names `beta` with `policy` `"auto"`, `require` the verdict of `set:boot` by `sluice` and no `approvers`, and `stable` with `policy` `"manual"`, `require` that verdict and then the review by `qa`, and `approvers` `["mbr_7Q2"]`

#### Scenario: A manual channel that names no approver

- **WHEN** a policy whose `stable` is manual and names no approvers is recorded
- **THEN** its `Declared` event names `stable` with `policy` `"manual"` and no `approvers`, which reads as none named

#### Scenario: The channel a manual installation makes

- **WHEN** a policy whose installation `prod` follows `stable`, manual, with the approver `chuck`, listed as `mbr_7Q2@acme`, is recorded
- **THEN** its `Declared` event names `prod` following the channel `prod`, and the channel `prod`, bound to `stable`, with `policy` `"manual"` and `approvers` `["mbr_7Q2"]`

#### Scenario: A channel an after makes

- **WHEN** a policy whose `eu` comes after `us`, and whose signer `deployer` may claim a report, is recorded
- **THEN** its `Declared` event names `eu` with `policy` `"auto"`, and in `require` a report of `us` by `deployer`

#### Scenario: The policies table keeps each channel's gate

- **WHEN** a policy declaring `beta` auto and `stable` manual with the approver `mbr_7Q2` is recorded in `timber_local`
- **THEN** the row of `policies` holds the channels as the event holds them, each with its `policy`, its `require` and its `approvers`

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

### Requirement: The signed policy event takes the promotion's permission

The `PolicySigned` event SHALL name `timber.promote` in `x-permission`,
the permission of the `Promoted` event. Both record what a member signed
about who moves a channel, and a host that may record a person's move may
record the signed policy that decides who signs it.

#### Scenario: The event's permission

- **WHEN** `schema/v1/PolicySigned.schema.json` and `schema/v1/Promoted.schema.json` are read
- **THEN** each names `timber.promote` in `x-permission`

### Requirement: Each signed policy is a row of the signed_policies table

The store's tables SHALL keep one row of `signed_policies` for each
`PolicySigned` event, by its sequence. The row names the repository, the
branch, the revision, the policy's digest, the envelope's digest and the
envelope, as the event holds them.

#### Scenario: Two signed policies of one repository

- **WHEN** two signed policies are recorded for `acme/app` in `timber_local`
- **THEN** `signed_policies` holds two rows of `acme/app`, the second's sequence the greater, each as its event holds it

#### Scenario: A store made before the table

- **WHEN** a drive's store written before this change is opened
- **THEN** it opens with an empty `signed_policies` table, and its other events read as written
