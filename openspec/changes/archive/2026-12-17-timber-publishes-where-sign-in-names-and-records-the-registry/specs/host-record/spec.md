# Spec Delta

## MODIFIED Requirements

### Requirement: The host keeps which versions it published from which revisions

After a publish moves a version's name to its index, the drive store SHALL
record one publish for that version naming its component, version, tag,
revision, branch, the index's digest and the store it was offered to,
as its binding names it, where the index names notes,
the last release tag and the revisions of the commits its notes were
rendered from, and its link whole (61, 118, 134, 144, core.20).

#### Scenario: An entry after a publish

- **WHEN** a version is published
- **THEN** the drive store holds one publish for that component and version naming the revision, the branch, the index's digest, the store, the revisions its notes were rendered from and its link, and no other envelope, no artifact digest, no notes' text and no credential

#### Scenario: The store as the bindings name it

- **WHEN** the built binary publishes a version on a host whose bindings file names `[store] layout` with a path beginning `~/`, and status is asked with `--json`
- **THEN** the version's entry names the store as `layout` and that path with `~/` expanded

#### Scenario: Nothing kept of a refused publish

- **WHEN** a publish is refused or stops before its index
- **THEN** the drive store holds no publish for that version

#### Scenario: An entry written before notes

- **WHEN** a publish of a version whose index names no notes is recorded, and the same version is published again
- **THEN** the publish reads back naming no notes, the drive store answers each record of it held, and it is held once

