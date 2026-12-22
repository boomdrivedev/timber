# Spec Delta

## ADDED Requirements

### Requirement: A place is the event's number once its object took it

timber's store SHALL answer an envelope's place by the number of the event
that holds it, only while nothing of the store waits for its object and
the copy has caught up. Otherwise it SHALL answer the envelope as held
with no place yet. A store with no backend SHALL answer the number at
once.

#### Scenario: A write not yet taken

- **WHEN** a host records a promotion while its store's object cannot be reached, and its place is asked
- **THEN** it is held with no place yet, and has a place once the object took it

#### Scenario: A store with no backend

- **WHEN** a promotion is recorded in the drive `local` as the store's third event, and its place is asked
- **THEN** the place is number 3 of the store `timber` in the drive `local`

## MODIFIED Requirements

### Requirement: The store opens as the cloud speaks it

timber SHALL open each store speaking each event of the pinned schema
set, and keep no list of events of its own, with the generated check, so
a commit of an event that the set does not hold, or that fails its check,
is refused whole on the host before the store takes it
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`,
`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: An event its check refuses

- **WHEN** a `Refused` event whose `words` are empty is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The spoken versions

- **WHEN** the events timber speaks are read beside the events of the generated Rust
- **THEN** they are the same
