# Spec Delta

## ADDED Requirements

### Requirement: An attestation is found under either name

claims-of SHALL answer each envelope of timber's on a digest once, whether
its referrer has the type `application/vnd.timber.envelope.v1+json` or
`application/vnd.agentplot.timber.envelope.v1+json`, from the referrers API
and from the referrers tag alike. A copy of a name into another repository
SHALL carry both.

#### Scenario: A subject with both

- **WHEN** a digest has one attestation that a published timber pushed and one pushed under the new name, on a registry with a referrers API and on one with none
- **THEN** claims-of answers both, byte for byte, on each

#### Scenario: A registry that filters by the type asked

- **WHEN** a registry answers a referrers request that names an artifact type with that type's referrers alone
- **THEN** claims-of still answers the attestations of both types

#### Scenario: One envelope pushed under both names

- **WHEN** one envelope is held as two referrers of a digest, one under each name
- **THEN** claims-of answers it once

### Requirement: An attestation held under the name of before is not pushed again

attach SHALL answer held already where the subject has the envelope as a
referrer under the name of before, and SHALL push no second referrer for
it.

#### Scenario: Attached again by a newer timber

- **WHEN** an attestation that a published timber pushed is attached again to its digest
- **THEN** the answer is held already, no manifest is put, and the registry lists one referrer

### Requirement: A cache entry pushed before is a cache entry

resolve, the listing of cache entries and the removal of one SHALL read a
cache manifest of the type `application/vnd.agentplot.timber.cache.v1` as
one of `application/vnd.timber.cache.v1`.

#### Scenario: Entries of both names

- **WHEN** a cache repository holds one entry of each type, each with the moment it was put
- **THEN** resolve answers each entry's bytes' digest, and the listing answers both with their moments

#### Scenario: An entry of before removed

- **WHEN** a cache entry of the type of before is removed at the digest its name is at
- **THEN** its cache manifest is deleted, and the other entry still resolves

### Requirement: A version pushed before is listed and read

The listing of a name's versions SHALL answer each version whatever names
its index carries, and a read by digest SHALL answer an index and an
artifact of either set of names.

#### Scenario: One name, a version of each

- **WHEN** an artifact's name has the version 1.0.0 that a published timber pushed and 1.1.0 pushed under the new names
- **THEN** the listing answers both, and a read of each version's index by its digest answers its component, version and artifacts

#### Scenario: A claim on a version of before

- **WHEN** a claim is attached to an index that a published timber pushed
- **THEN** it is held in the component's repository and in each artifact name's repository, as for an index of the new names

## MODIFIED Requirements

### Requirement: A cache entry's bytes are named through a cache manifest

To name a digest held only as bytes, the registry store SHALL tag a
manifest of timber's cache-entry type whose one layer is those bytes,
annotated with the name it is made for and the moment it was put, and
every reading of that tag, by resolve, by name's check and read back,
and in a refusal, SHALL answer the bytes' digest (52, 70, 71, 100, 145,
C.1, ADR 0014). The cache manifest is no artifact: read SHALL never
answer it as one, and claims-of SHALL never list it (53, core.30).

#### Scenario: A cache entry named and resolved

- **WHEN** bytes are put and a name is made from nothing at their digest
- **THEN** resolve answers the bytes' digest, and the tag is at a manifest of the cache-entry type whose one layer is those bytes, annotated `dev.timber.store-name` with the name and `org.opencontainers.image.created` with the moment the store put it

#### Scenario: The same bytes named twice

- **WHEN** two names are made at the digest of the same bytes
- **THEN** both resolve to the bytes' digest, and each tag is at a cache manifest of its own naming it

#### Scenario: A cache entry's name moved

- **WHEN** a name at a cache entry's bytes is moved, with those bytes' digest as expected, to other bytes, and then moved with the first bytes' digest as expected
- **THEN** the first move succeeds and resolves to the other bytes' digest, and the second is refused naming the other bytes' digest

#### Scenario: The cache manifest is no artifact

- **WHEN** a name is made at bytes and the cache manifest's own digest is read, and claims-of is asked of the bytes' digest
- **THEN** read answers bytes and never an artifact, and claims-of lists no cache manifest

#### Scenario: Bytes not held

- **WHEN** a name is made at a digest the repository holds neither as a manifest nor as bytes
- **THEN** name is absent naming the digest, and no manifest or tag is put

#### Scenario: A name found held before the put

- **WHEN** a name is made from nothing at bytes and the name's check before the put finds it held
- **THEN** the answer names where it is, and no cache manifest is put

