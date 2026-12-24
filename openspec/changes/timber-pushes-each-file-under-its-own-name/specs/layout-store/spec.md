# Spec Delta

## ADDED Requirements

### Requirement: What timber writes carries its own name and a version

Each media type and artifact type of timber's own in a manifest, an index
or an entry of `index.json` SHALL be `application/vnd.timber.<what>.v1`,
with `+json` where it is the media type of JSON bytes, and each annotation
of its own `dev.timber.<name>`. No new write SHALL use another name of its
own (`the-tool-is-named-timber-and-its-family-boomdrive`).

#### Scenario: The types of an artifact and an index

- **WHEN** an `npm` artifact and an index naming it are put
- **THEN** the artifact's type is `application/vnd.timber.artifact.npm.v1`, its config's media type `application/vnd.timber.meta.v1+json`, and the index's type `application/vnd.timber.index.v1`

#### Scenario: No name of before is written

- **WHEN** an index with every fact that an index can name, an attestation and a cache entry are written
- **THEN** none of the bytes written holds `vnd.agentplot.` or `io.github.agentplot.`

#### Scenario: An attestation's entry

- **WHEN** an attestation is attached in a layout
- **THEN** its entry's media type is `application/vnd.timber.envelope.v1+json`, and its annotation `dev.timber.subject` names the digest it is about

### Requirement: What was put under the names of before reads as made

read, claims-of and a name's resolve SHALL answer a manifest, an index and
an attestation under the names `application/vnd.agentplot.timber.…` and
`io.github.agentplot.timber.…` as made. One manifest SHALL be read by one
set of names, the set of its own type
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).

#### Scenario: A layout of a published timber

- **WHEN** a layout that a published timber wrote, with a version of two artifacts and an attestation on each, is opened and read
- **THEN** its index, both artifacts and each attestation are answered as put, and no file of the layout changes

#### Scenario: One index, both sets of names

- **WHEN** an index of the type `application/vnd.timber.index.v1` names its component only as `io.github.agentplot.timber.component`
- **THEN** it is unreadable, naming the annotation `dev.timber.component` that it lacks

#### Scenario: An attestation attached again

- **WHEN** an attestation that a layout holds under the names of before is attached again to its digest
- **THEN** it is answered held already, `index.json` does not change, and claims-of answers it once

## MODIFIED Requirements

### Requirement: An index holds its revision and repository in its bytes

put-artifact SHALL write an index's revision and its publishing
repository's owner and name as annotations of the OCI image index, each
only where the index metadata names it, and read SHALL answer them. An
index naming neither SHALL carry neither annotation (1, 5, 13, 138).

#### Scenario: An index read back with where it came from

- **WHEN** an index naming a revision and the repository `acme/site` is put and its digest is read
- **THEN** the read answers that revision and that repository, beside its component, version and artifacts

#### Scenario: An index naming neither keeps its digest

- **WHEN** an index naming no revision and no repository, put before indexes named them, is read and put as a copy
- **THEN** its image index carries no revision or repository annotation, and its digest is the one it had

### Requirement: An index holds whether its version breaks something in its bytes

put-artifact SHALL write whether an index's version breaks something as
the annotation `dev.timber.breaking` of the OCI image index, `true` or
`false`, only where the index metadata says it, and read SHALL answer it.
An index that says nothing of it SHALL carry no such annotation
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: Yes and no read back

- **WHEN** an index that says yes and one that says no are put, and each is read by its digest
- **THEN** each read answers what was put, and the two digests differ

#### Scenario: An index that says nothing keeps its digest

- **WHEN** an index that says nothing of a breaking change is read, and put as a copy
- **THEN** it has no such annotation, its read answers that it says nothing, and its digest is the one it had

### Requirement: An annotation that timber does not know refuses no index

read SHALL answer an index that carries an annotation it does not know as
it answers that index without it. A value of `dev.timber.breaking`, or of
its name of before, that is neither `true` nor `false` SHALL read as
saying nothing, and SHALL leave the index readable.

#### Scenario: A published timber reads the new word

- **WHEN** the reader of a timber published before indexes said this reads an index in the names of before that says yes, and the same index with no word
- **THEN** both reads answer the same component, version, artifacts, revision and repository

#### Scenario: A value of a later timber

- **WHEN** an index whose annotation `dev.timber.breaking` is `perhaps` is read
- **THEN** the index is answered, and it says nothing of a breaking change
