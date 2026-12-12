## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Each signed policy is a PolicySigned event carrying its claim

Each signed policy that the keeper holds SHALL be one `PolicySigned`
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
