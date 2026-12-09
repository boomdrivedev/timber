## MODIFIED Requirements

### Requirement: timber's store has one schema in timber's repository

timber's store SHALL have one schema, `schema/v1/` of timber's
repository in weir's form: one file for each event, `Published`,
`Promoted`, `Reported`, `Refused` and `Declared`, each naming its one
permission in `x-permission`, and one `shared.schema.json` of the
definitions they share
(`a-stores-schema-holds-one-file-for-each-event-with-its-permission`).
Each format SHALL be one that both ends check
(`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: The schema's folder

- **WHEN** `schema/v1/` is listed
- **THEN** it holds `Published.schema.json`, `Promoted.schema.json`, `Reported.schema.json`, `Refused.schema.json`, `Declared.schema.json` and `shared.schema.json`, and weir's generator reads it with no refusal

## ADDED Requirements

### Requirement: Each policy a landing declares is a Declared event

Each policy the keeper writes SHALL be one `Declared` event naming the
repository, the branch, the landed revision, each environment with its
component, the channel it follows and what runs its apply or none, each
channel in force with its component, the channel it is bound to or none
and the environments it comes after, and the moment
(`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
hold no envelope and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the keeper a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
- **THEN** the store holds one `Declared` event naming `4f2a9c1`, `main`, `production` of `repository` following `stable` with `applied_by` `{ "by": "ci", "name": "github-actions" }`, and the channel `eu` of `repository` bound to `us` and coming after `us`, and no envelope and no target

#### Scenario: An environment that names nothing that runs its apply

- **WHEN** a policy whose `site` follows `beta` and writes no `runs` is recorded
- **THEN** its `Declared` event names `site` following `beta` with `applied_by` none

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
revision, the environments and channels as the event holds them, and
the moment, so the repository's newest policy event is its row of the
greatest sequence.

#### Scenario: Two policies of one repository

- **WHEN** two policies that differ are recorded for `acme/app` in `timber_local`
- **THEN** `policies` holds two rows of `acme/app`, the second's sequence the greater, each as its event holds it
