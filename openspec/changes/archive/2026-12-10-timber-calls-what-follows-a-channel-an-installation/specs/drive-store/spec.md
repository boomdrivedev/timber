## MODIFIED Requirements

### Requirement: Each report is a Reported event carrying its claim

Each report an apply signs SHALL be one `Reported` event naming the
repository, the installation, its component and its channel, the index
the report is about, and carrying the report's envelope whole, as
signed, with its digest.

#### Scenario: A report's event

- **WHEN** apply converges `srv` on `0.4.0`'s index and signs its report
- **THEN** the store holds one `Reported` event naming `srv`, the index, and the report's envelope as signed

### Requirement: Each refused act is a Refused event

Each refusal that a publish, a move, the policy's or a person's, or an
apply answers SHALL be one `Refused` event naming the repository, the
act (`publish`, `promote` or `apply`), and the branch, the revision, the
component, version, channel, installation and index where the act names
them, the refusing source, its words verbatim, and the moment. The
schema's act SHALL keep `accept` for events already written, and
nothing SHALL write it. An answer that is absent or unreadable SHALL
record none.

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

### Requirement: Each policy event is a row of the policies table

The store's tables SHALL keep a row of `policies` for each `Declared`
event, by its sequence, naming the repository, the branch, the
revision, the installations and channels as the event holds them, and
the moment, so the repository's newest policy event is its row of the
greatest sequence.

#### Scenario: Two policies of one repository

- **WHEN** two policies that differ are recorded for `acme/app` in `timber_local`
- **THEN** `policies` holds two rows of `acme/app`, the second's sequence the greater, each as its event holds it

## REMOVED Requirements

### Requirement: Each policy a landing declares is a Declared event

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Each policy a landing declares is a Declared event of its installations and channels".

## ADDED Requirements

### Requirement: Each policy a landing declares is a Declared event of its installations and channels

Each policy the keeper writes SHALL be one `Declared` event naming the
repository, the branch, the landed revision, each installation with its
component, the channel it follows and what runs its apply or none, each
channel in force with its component, the channel it is bound to or none
and the installations it comes after, and the moment
(`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
hold no envelope and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the keeper a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
- **THEN** the store holds one `Declared` event naming `4f2a9c1`, `main`, `production` of `repository` following `stable` with `applied_by` `{ "by": "ci", "name": "github-actions" }`, and the channel `eu` of `repository` bound to `us` and coming after `us`, and no envelope and no target

#### Scenario: An installation that names nothing that runs its apply

- **WHEN** a policy whose `site` follows `beta` and writes no `runs` is recorded
- **THEN** its `Declared` event names `site` following `beta` with `applied_by` none

### Requirement: Version 1 names what follows a channel an installation

Each event of version 1 that names what follows a channel SHALL name it
`installation`, `Declared` SHALL hold its list as `installations`, and
a channel's `after` SHALL list installations. Only beta releases carry
version 1, so it SHALL change in place
(`a-released-schema-version-never-changes`), and an event a store holds
under the key of before SHALL be cleaned up by hand, never read by a
key of its own.

#### Scenario: A report's event names its installation

- **WHEN** apply converges `srv` and the keeper records its report
- **THEN** the store's `Reported` event names `srv` under `installation`

#### Scenario: An event under the key of before

- **WHEN** a `v1.Reported` event naming its installation under `environment` is checked against version 1's file <!-- boom: allow environment -->
- **THEN** the check refuses it, as any event its version's file does not hold
