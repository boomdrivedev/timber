# Spec Delta

## ADDED Requirements

### Requirement: An attestation is found under either name

claims-of SHALL answer each envelope of timber's on a digest once, whether
its referrer has the type `application/vnd.timber.envelope.v1+json` or
`application/vnd.agentplot.timber.envelope.v1+json`, from the referrers API
and from the referrers tag alike. A copy of a name into another repository
SHALL carry both.

#### Scenario: A subject with both

- **WHEN** a digest has one attestation pushed under each name, on a registry with a referrers API and on one with none
- **THEN** claims-of answers both, byte for byte, on each

#### Scenario: A registry that filters by the type asked

- **WHEN** a registry answers a referrers request that names an artifact type with that type's referrers alone
- **THEN** claims-of still answers the attestations of both types

#### Scenario: One envelope pushed under both names

- **WHEN** one envelope is held as two referrers of a digest, one under each name
- **THEN** claims-of answers it once

### Requirement: An attestation held under either name is not pushed again

attach SHALL answer held already where the subject has the envelope as a
referrer under either name, and SHALL push no second referrer for it.

#### Scenario: Attached again by another timber

- **WHEN** an attestation pushed under one name is attached again to its digest, for each of the two names
- **THEN** the answer is held already, no manifest is put, and the registry lists one referrer

### Requirement: A cache entry is read under either type

resolve, the listing of cache entries and the removal of one SHALL read a
cache manifest of the type `application/vnd.timber.cache.v1` as one of
`application/vnd.agentplot.timber.cache.v1`.

#### Scenario: Entries of both types

- **WHEN** a cache repository holds one entry of each type, each with the moment it was put
- **THEN** resolve answers each entry's bytes' digest, and the listing answers both with their moments

#### Scenario: An entry removed

- **WHEN** the cache entry of either type is removed at the digest its name is at
- **THEN** its cache manifest is deleted, and the other entry still resolves

### Requirement: A version is listed and read under either set of names

The listing of a name's versions SHALL answer each version whatever names
its index carries, and a read by digest SHALL answer an index and an
artifact of either set of names.

#### Scenario: One name, a version of each

- **WHEN** an artifact's name has the version 1.0.0 pushed under the names of before and 1.1.0 pushed under the names that stay
- **THEN** the listing answers both, and a read of each version's index by its digest answers its component, version and artifacts

#### Scenario: A claim on a version of each

- **WHEN** a claim is attached to the index of each of the two versions
- **THEN** it is held in the component's repository and in each artifact name's repository, for both
