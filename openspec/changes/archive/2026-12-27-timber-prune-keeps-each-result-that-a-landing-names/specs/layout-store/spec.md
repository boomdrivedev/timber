# Spec Delta

## MODIFIED Requirements

### Requirement: The layout lists its cache entries and removes a name alone

The layout SHALL list each index entry whose ref name begins `cache/`, a
signed result's among them, with the digest it names and its moment, none
where it has none; and SHALL remove one such entry under the index's lock,
only where it names the digest and has the moment given, leaving the bytes
on disk (145, 54, 100).

#### Scenario: An entry removed and its bytes kept

- **WHEN** a cache entry is removed at the digest it names
- **THEN** its index entry is gone, the blob is still on disk, and an artifact holding those bytes still reads

#### Scenario: An entry from before

- **WHEN** a layout holds a `cache/` entry with no moment
- **THEN** the listing answers it with none

#### Scenario: An entry pushed again

- **WHEN** an entry is named again at the same bytes after it was listed, and then removed as it was listed
- **THEN** the removal is refused naming the new moment, and the index entry is there

### Requirement: The layout holds a signed result by its name

The layout SHALL hold a signed result as an index entry whose ref name is
`cache/runs/sha256-` and the 64 hex digits of its bytes' digest, with the
moment it was named, and SHALL list it among its cache entries under that
name without `cache/`.

#### Scenario: A result in a layout

- **WHEN** a signed result and one build's entry are named in a layout
- **THEN** the result's bytes read back by its name, and the listing has the build's entry and the result, each with its moment
