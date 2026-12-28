# Spec Delta

## MODIFIED Requirements

### Requirement: Each publish is a Published event

A publish whose version's name moved to its index SHALL be one
`Published` event naming the repository, the component, the version, its
tag, the revision, the branch, the index's digest, the store the
version was published to, as its binding names it, where the index
names notes, the last release tag and the commits they were rendered
from, and the publish's link, its envelope whole as signed with its
digest. It SHALL hold no artifact's bytes and no credential.

#### Scenario: A publish recorded

- **WHEN** `0.2.0` of `lib` is published by the host signing as `main` from revision `4f2a9c1` on `main`
- **THEN** the store holds one `Published` event naming `lib`, `0.2.0`, its tag, `4f2a9c1`, `main`, the index's digest and the store, and a link whose envelope verifies under `main` and is byte for byte the link attached to `0.2.0`'s index

#### Scenario: A job's publish names its sign-in's registry

- **WHEN** a GitHub Actions job of the drive `d1`, whose trade answer names `localhost:5000/acme/shop`, publishes `0.2.0` of `lib`
- **THEN** the `Published` event names the store `registry localhost:5000/acme/shop` beside `0.2.0`'s index's digest

