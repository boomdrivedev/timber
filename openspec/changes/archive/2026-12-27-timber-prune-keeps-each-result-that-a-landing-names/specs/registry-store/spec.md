# Spec Delta

## MODIFIED Requirements

### Requirement: A cache entry is removed by deleting its cache manifest

The registry store SHALL remove a cache entry by deleting, through the
distribution protocol, the cache manifest its tag names, only where that
manifest, read right before, has the layer and the push moment given. It
SHALL delete nothing outside the bound build profile's cache repository and
`cache/runs`, and no untagged manifest (145, 54, record 0039). It SHALL read
no mark and ask nothing of the repository's own (record 0042).

#### Scenario: An entry removed

- **WHEN** a cache entry is removed at the digest its name is at
- **THEN** the tag is gone, another entry of the same bytes still resolves, and an artifact holding those bytes still reads

#### Scenario: A registry that refuses the delete

- **WHEN** the registry answers the delete with a refusal
- **THEN** the removal is refused in the registry's words, and the tag still resolves

#### Scenario: A root marked moved

- **WHEN** a cache entry is removed from a root that holds the mark `moved`
- **THEN** it is removed, and the mark was not read

#### Scenario: An entry pushed again

- **WHEN** an entry is named again at the same bytes after it was listed, and then removed as it was listed
- **THEN** the removal is refused naming the new moment, no delete was sent, and the tag still resolves

#### Scenario: A signed result removed

- **WHEN** a signed result is removed as it was listed
- **THEN** its cache manifest in `cache/runs` is deleted, and the build profile's cache repository was asked nothing

## ADDED Requirements

### Requirement: The signed results are listed with the entries

The listing of cache entries SHALL read each tag of `cache/runs` after those
of the bound build profile's cache repository, page by page, as a signed
result under its tag's name with its bytes' digest and its moment. A tag
there that is not `sha256-` and 64 hex digits SHALL be listed unreadable,
naming it. Where the registry holds no such repository, there SHALL be no
result.

#### Scenario: Both repositories

- **WHEN** `cache/moon` holds one entry and `cache/runs` one result
- **THEN** the listing answers both, each with its digest and its moment

#### Scenario: No result was ever pushed

- **WHEN** the registry answers `404` for the tags of `cache/runs`
- **THEN** the listing answers the build's entries alone

#### Scenario: Another tag

- **WHEN** `cache/runs` holds the tag `latest`
- **THEN** it is listed unreadable, naming the tag, and the result beside it is listed as ever
