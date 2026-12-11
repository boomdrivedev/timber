## ADDED Requirements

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
- **THEN** the event passes its check, and the keeper answers each of its installations with no address

#### Scenario: An address over http

- **WHEN** a `Declared` event whose installation names `address` `"http://site.acme.example"` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The policies table keeps each address

- **WHEN** a policy declaring `staging` at `https://staging.acme.example` and `prod` with no address is recorded in `timber_local`
- **THEN** the row of `policies` holds the installations as the event holds them, `staging` with its `address` and `prod` with none

## MODIFIED Requirements

### Requirement: Each policy a landing declares is a Declared event of its installations and channels

Each policy the keeper writes SHALL be one `Declared` event naming the
repository, the branch, the landed revision, each installation with its
component, the channel it follows, what runs its apply or none and its
address or none, each channel in force with its component, the channel
it is bound to or none and the installations it comes after, and the
moment (`timbers-records-are-events-of-its-store-for-each-drive`). It
SHALL hold no envelope and no target's settings.

#### Scenario: A policy recorded

- **WHEN** a publish of revision `4f2a9c1` on `main` in a repository that declares no component hands the keeper a policy whose `production` follows `stable` and is applied by `{ ci = "github-actions" }`, and whose `eu` comes after `us`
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
