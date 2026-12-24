# Spec Delta

## ADDED Requirements

### Requirement: An index holds whether its version breaks something in its bytes

put-artifact SHALL write whether an index's version breaks something as
the annotation `io.github.agentplot.timber.breaking` of the OCI image
index, `true` or `false`, only where the index metadata says it, and read
SHALL answer it. An index that says nothing of it SHALL be written in the
same bytes as before the annotation existed
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: Yes and no read back

- **WHEN** an index that says yes and one that says no are put, and each is read by its digest
- **THEN** each read answers what was put, and the two digests differ

#### Scenario: An index that says nothing keeps its digest

- **WHEN** an index that says nothing of a breaking change is read, and put again
- **THEN** it has no such annotation, its read answers that it says nothing, and its digest is the one it had

### Requirement: An annotation that timber does not know refuses no index

read SHALL answer an index that carries an annotation it does not know as
it answers that index without it. A value of
`io.github.agentplot.timber.breaking` that is neither `true` nor `false`
SHALL read as saying nothing, and SHALL leave the index readable.

#### Scenario: A published timber reads the new word

- **WHEN** the reader of the newest timber published before this change reads an index that says yes, and the same index with no word
- **THEN** both reads answer the same component, version, artifacts, revision and repository

#### Scenario: A value of a later timber

- **WHEN** an index whose annotation `io.github.agentplot.timber.breaking` is `perhaps` is read
- **THEN** the index is answered, and it says nothing of a breaking change
