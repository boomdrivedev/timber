## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: A Published event's link may be left out

The `Published` event's `link` SHALL NOT be required, so an event
written before links were carried reads as written, and a publish with
no link, as a rebuild of an index that carries none records it, is
written with none. A `link` that is there SHALL name both its digest and
its envelope (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: An event written before links

- **WHEN** a store holds a `Published` event that names no `link`, as one written before this change, and the publishes are asked
- **THEN** the event passes its check, and the keeper answers its publish with no link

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
