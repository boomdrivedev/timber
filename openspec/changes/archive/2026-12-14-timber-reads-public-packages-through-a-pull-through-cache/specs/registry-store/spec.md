## RENAMED Requirements

- FROM: `### Requirement: Three spaces under the root`
- TO: `### Requirement: Four spaces under the root`
- FROM: `### Requirement: A store bound for no repository reads the artifact space alone`
- TO: `### Requirement: A store bound for no repository reads the artifact and upstream spaces alone`

## MODIFIED Requirements

### Requirement: Four spaces under the root

Four spaces SHALL be held under the root: a declared component's
versions and channels, tags of its own repository under the
repository's own; each cache entry, a tag of its build profile's cache
repository under the repository's own; each artifact's name, a tag of a
repository of its own under the root and no repository's own; and each
public package's upstream name, a tag of a repository of its own under
the root and no repository's own (C.1; record 0040).

#### Scenario: A component's version, an artifact's name and a cache entry

- **WHEN** a store bound for the repository `acme/site` puts a declared component's version, an artifact's name and a cache entry
- **THEN** the version's tag is held in `<root>/acme/site/<component>`, the cache entry's in `<root>/acme/site/cache/<build>`, and the artifact's name in `<root>/artifact/<ecosystem>/<name>`

#### Scenario: Two repositories' components of one name

- **WHEN** `acme/site` and `acme/app`, each declaring the component `lib`, each make `lib:lib-v1.0.0` at an index of its own in one store
- **THEN** `<root>/acme/site/lib` and `<root>/acme/app/lib` each hold the tag at its own index, and a store bound for either resolves its own

#### Scenario: A public package beside an artifact of one name

- **WHEN** a store makes `artifact/npm/left-pad@1.3.0` at an index and `upstream/npm/left-pad@1.3.0` at an artifact
- **THEN** the first is held in `<root>/artifact/npm/left-pad` and the second in `<root>/upstream/npm/left-pad`, and each resolves to its own

### Requirement: A store bound for no repository reads the artifact and upstream spaces alone

Where the binding gives the store no repository, as where the landing
names no remote or its address ends in no owner and name, every write,
and every name of the repository's own spaces, SHALL answer as the
binding answered the repository, absent or unreadable naming the
remote, and write nothing; an artifact's name, a public package's
upstream name, a name's versions and the digests they reach SHALL be
read as for a repository (49, 58, 138).

#### Scenario: A consumer with no remote

- **WHEN** a store bound for no repository resolves `artifact/eco/site@1.3.0`, reads its index, the artifact and its bytes, and asks the claims on the index and the artifact
- **THEN** each is answered from `<root>/artifact/eco/site`

#### Scenario: A write with no remote

- **WHEN** the same store puts bytes, or makes the name `v1.2.0`
- **THEN** each is answered absent naming the landing's remote, and nothing is written

#### Scenario: A kept package read with no remote

- **WHEN** a store bound for no repository resolves `upstream/npm/left-pad@1.3.0`, reads the artifact and its bytes, and asks the claims on the artifact
- **THEN** each is answered from `<root>/upstream/npm/left-pad`, and a make of an upstream name is answered absent naming the landing's remote

### Requirement: A repository's own root is its remote's owner and name

A store bound for a repository SHALL hold that repository's components
and cache entries under `<root>/<owner>/<name>`, the repository's own,
the owner and name its landing's remote gives, each lowercased and
escaped into one path component (114, 138, C.1). An owner written
`artifact` or `upstream` SHALL be refused naming it and the space,
`<root>/artifact/` or `<root>/upstream/`, which it would share, and
nothing written.

#### Scenario: An owner and a name lowercased

- **WHEN** a store bound to `<host>/store` for the repository `Acme/Site` makes `lib:lib-v1.2.0` at an index
- **THEN** the tag `lib-v1.2.0` is held in `store/acme/site/lib`, and `store/acme/site` holds the index

#### Scenario: An owner named artifact

- **WHEN** a store bound for the repository `artifact/npm` puts bytes, or makes a version's name
- **THEN** each is refused naming the owner `artifact` and the artifact space, and nothing is written

#### Scenario: An owner named upstream

- **WHEN** a store bound for the repository `upstream/npm` puts bytes, or makes a version's name
- **THEN** each is refused naming the owner `upstream` and the upstream space, and nothing is written

## ADDED Requirements

### Requirement: A public package's upstream name is a tag of a repository of its own

The registry SHALL hold the name `upstream/<ecosystem>/<name>@<version>`
as the tag `<version>` of the repository
`<root>/upstream/<ecosystem>/<name>`, under no repository's own, escaped
as an artifact's name is; and before the tag is put, the artifact it
names, its blobs and each attestation on it SHALL be held there, mounted
or, where the registry declines the mount, uploaded (3, 8, C.1).

#### Scenario: A kept package named

- **WHEN** a store bound for `acme/app` puts `left-pad` 1.3.0's bytes and artifact, attaches a fetch claim to the artifact, and makes `upstream/npm/left-pad@1.3.0` at it
- **THEN** `<root>/upstream/npm/left-pad` holds the tag `1.3.0` at the artifact, its config and layer blobs and the fetch claim, and a store bound for `acme/site` resolves the name and reads each from there
