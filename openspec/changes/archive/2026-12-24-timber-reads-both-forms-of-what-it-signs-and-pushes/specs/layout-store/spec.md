# Spec Delta

## ADDED Requirements

### Requirement: A manifest reads by the set of names of its own type

read, claims-of and a name's resolve SHALL answer a manifest, an index and
an attestation under the names `application/vnd.timber.…` and
`dev.timber.…` as they do under `application/vnd.agentplot.timber.…` and
`io.github.agentplot.timber.…`. One manifest SHALL be read by one set of
names, the set of its own type
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).

#### Scenario: A layout in each set of names

- **WHEN** a version of two artifacts, with an attestation on each, is held in one layout under the names of before and in another under the names that stay, and each is opened and read
- **THEN** each answers its index, both artifacts and each attestation as put, and no file of either layout changes

#### Scenario: One index, both sets of names

- **WHEN** an index of the type `application/vnd.timber.index.v1` names its component only as `io.github.agentplot.timber.component`
- **THEN** it is unreadable, naming the annotation `dev.timber.component` that it lacks

#### Scenario: An attestation attached again

- **WHEN** an attestation that a layout holds under either set of names is attached again to its digest
- **THEN** it is answered held already, `index.json` does not change, and claims-of answers it once

## MODIFIED Requirements

### Requirement: An annotation that timber does not know refuses no index

read SHALL answer an index that carries an annotation it does not know as
it answers that index without it. A value of
`io.github.agentplot.timber.breaking`, or of `dev.timber.breaking` in an
index of that set of names, that is neither `true` nor `false` SHALL read
as saying nothing, and SHALL leave the index readable.

#### Scenario: A published timber reads the new word

- **WHEN** the reader of the newest timber published before this change reads an index that says yes, and the same index with no word
- **THEN** both reads answer the same component, version, artifacts, revision and repository

#### Scenario: A value of a later timber

- **WHEN** an index of either set of names whose annotation for a breaking change is `perhaps` is read
- **THEN** the index is answered, and it says nothing of a breaking change
