# Spec Delta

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

