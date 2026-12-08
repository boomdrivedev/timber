## ADDED Requirements

### Requirement: Each refused act is a Refused event

Each refusal that a publish, a move, the policy's or a person's, or an
apply answers SHALL be one `Refused` event naming the repository, the
act (`publish`, `promote` or `apply`), and the branch, the revision, the
component, version, channel, environment and index where the act names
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

## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: Each refusal is a Refused event

**Reason**: No act accepts, so no refusal is of the act `accept`; a
refused policy's move is of the act `promote`, and the requirement's
scenario of the gate's refusal goes with the gate.

**Migration**: `drive-store`, "Each refused act is a Refused event";
`policy-moves`, "A refused policy's move is recorded".
