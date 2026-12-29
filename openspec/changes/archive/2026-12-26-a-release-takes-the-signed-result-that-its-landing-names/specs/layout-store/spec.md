# Spec Delta

## ADDED Requirements

### Requirement: The layout holds a signed result by its name

The layout SHALL hold a signed result as an index entry whose ref name is
`cache/runs/sha256-` and the 64 hex digits of its bytes' digest, with the
moment it was named, and SHALL leave it out of the listing of its cache
entries.

#### Scenario: A result in a layout

- **WHEN** a signed result and one build's entry are named in a layout
- **THEN** the result's bytes read back by its name, and the listing has the build's entry alone

### Requirement: The layout stamps an entry named again

A name under `cache/` that is made at the digest it is at already SHALL
have the moment of that make on its index entry, and the blob and every
other entry SHALL stay as they are.

#### Scenario: An entry named twice

- **WHEN** a cache entry is named at a digest, and an hour later named at it again
- **THEN** its index entry has the later moment, and `index.json` has one entry of that name
