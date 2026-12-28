# layout-store Specification

## Purpose
The store seam bound to an OCI image layout on disk, read and written
with no server: where a layout holds bytes, artifacts, indexes,
attestations and names, what each store operation writes and answers,
and how a layout that cannot be read is told apart from a digest it
does not hold (B.1, C.2).

## Requirements

### Requirement: A layout is a directory in the OCI image layout

The layout store SHALL hold everything in one directory laid out as the
OCI image layout specification says: an `oci-layout` file naming its
layout version, an `index.json` that is an OCI image index, and every
blob under `blobs/sha256/` at the hex of its own digest (C.2, ADR 0003).
A layout SHALL be made only when asked to make one, never by an
operation that finds it missing.

#### Scenario: A layout made

- **WHEN** a layout is made in an empty directory
- **THEN** the directory holds an `oci-layout` file whose `imageLayoutVersion` is `1.0.0`, an `index.json` that is an image index naming no manifest, and an empty `blobs/sha256/` directory

#### Scenario: A layout is never made by an operation

- **WHEN** a layout's directory has been removed and bytes are put
- **THEN** the put is answered unreadable, and no directory, `oci-layout` file or blob is written

#### Scenario: A layout another tool wrote

- **WHEN** a layout is opened whose `index.json` holds entries of media types the store does not write, and blobs no entry names
- **THEN** every operation answers as it would without them, and none of them is changed or removed

### Requirement: A layout is made whole or not at all

A layout SHALL be read as one only once its `oci-layout` is there, which
is written last, and each file of it SHALL appear whole and only where
there is none. A process that makes a layout which another is making, or
left half made, SHALL finish it, and one that finds it made SHALL open it,
so no name of either is lost. A directory that holds anything else and no
`oci-layout` SHALL be refused, naming what it holds, and left as it is.

#### Scenario: Two first publishes make one layout at once

- **WHEN** a process has begun a layout and, before any one of its writes, another makes the same layout whole and names a version in it, and the first then goes on and names a version of its own
- **THEN** the layout holds both names

#### Scenario: A layout left half made

- **WHEN** a process ended before it wrote a layout's `oci-layout`, and a publish asks that layout
- **THEN** a read of it before the publish is unreadable, and the publish finishes it and writes to it

#### Scenario: A directory of another hand

- **WHEN** a layout is asked for in a directory that holds an `index.json` or blobs that timber did not make, and no `oci-layout`
- **THEN** it is refused naming them, and they are unchanged

### Requirement: Bytes are written under their own digest, once

put-bytes SHALL write bytes only to the path their own digest names
and answer that digest (66, core.5). Bytes the layout holds already
SHALL be answered held already and SHALL NOT be written again (5). A
blob SHALL appear at its path whole or not at all, so no reader finds
part of one.

#### Scenario: The same bytes put twice

- **WHEN** the same bytes are put twice
- **THEN** both puts answer the bytes' digest, the second answers held already, and the blob's file is unchanged by the second put

#### Scenario: Where bytes are held

- **WHEN** bytes are put
- **THEN** a file at `blobs/sha256/<hex>` holds exactly those bytes, where `<hex>` is the hex of their digest, and no other file under `blobs/` holds them

### Requirement: Bytes on disk are never rewritten

The layout store SHALL never rewrite or remove a blob it holds (73,
core.5). Where a blob's bytes on disk are not those its digest names,
a put or a read of that digest SHALL be refused naming the digest
expected and the digest of the bytes found, and the blob SHALL be left
as found (2).

#### Scenario: A blob altered on disk is read

- **WHEN** a blob's file is changed on disk after it was put, and its digest is read
- **THEN** the read is refused naming the digest asked for and the digest of the bytes found, and the file is left as it is

#### Scenario: A blob altered on disk is put again

- **WHEN** a blob's file is changed on disk after it was put, and the same bytes are put again
- **THEN** the put is refused naming both digests, and the file is not overwritten

### Requirement: An artifact is an OCI manifest held under its digest

put-artifact SHALL write an artifact as an OCI image manifest whose
artifact type names the ecosystem, whose config is the artifact's
metadata and whose layers are its bytes, and an index as an OCI image
index naming each artifact with its metadata, each under its own
digest, and answer that digest (4, 6, 67). The same manifest SHALL
always write the same bytes, so a second put answers the same digest,
held already (5). read SHALL answer what was put (72).

#### Scenario: An artifact read back

- **WHEN** an artifact is put and its digest is read
- **THEN** the read answers the artifact's ecosystem, name and version, and the digests of its bytes in the order they were given

#### Scenario: An index read back

- **WHEN** an index naming two artifacts is put and its digest is read
- **THEN** the read answers the index's component, its version, and each artifact by digest and metadata in the order they were given

#### Scenario: The same artifact on two hosts

- **WHEN** the same artifact is put into two layouts in two directories
- **THEN** both answer the same digest, and the manifest's file holds the same bytes in each

#### Scenario: An artifact a registry can read

- **WHEN** an artifact is put
- **THEN** its manifest's file is an OCI image manifest whose media type is the image manifest's, whose `artifactType` names the artifact's ecosystem, whose config and layers each name a blob the layout holds by digest and size, and `index.json` holds one entry naming the manifest by digest, media type and size

#### Scenario: An artifact naming bytes not held

- **WHEN** an artifact or an index is put naming a digest the layout does not hold
- **THEN** the put is answered absent naming that digest, and nothing is written

### Requirement: An attestation is an index entry with a subject annotation

attach SHALL write the attestation under its own digest and add one
entry naming it to `index.json`, annotated with the digest it is about,
and answer the attestation's digest (68, C.2). claims-of SHALL answer
every attestation whose entry names that digest, as attached, in the
order attached (69). An attestation SHALL NOT be held for a digest the
layout does not hold (8, core.27).

#### Scenario: Two attestations on one digest

- **WHEN** two attestations are attached to one artifact
- **THEN** claims-of answers both, byte for byte as attached, in the order attached, and `index.json` holds one entry for each, annotated with the artifact's digest

#### Scenario: The same attestation attached twice

- **WHEN** one attestation is attached to one digest twice
- **THEN** the second attach answers the same digest, held already, and claims-of answers it once

#### Scenario: An attestation for a digest not held

- **WHEN** an attestation is attached to a digest the layout does not hold
- **THEN** the attach is answered absent naming that digest, and no blob or entry is written

#### Scenario: Claims of a digest not held

- **WHEN** claims-of is asked for a digest the layout does not hold
- **THEN** the answer is absent naming the digest, never an empty list

#### Scenario: Attestations travel with a copy of the layout

- **WHEN** a layout's directory is copied to another path and opened there
- **THEN** claims-of answers in the copy every attestation it answers in the original

### Requirement: A name is moved only from the digest it is expected at

name SHALL move a name, held as the ref name of an entry in
`index.json`, to a digest only when the name is at the expected digest,
or names nothing when nothing is expected; otherwise it SHALL refuse
naming the digest the name is at, and leave the name where it is (70,
core.6). resolve SHALL answer the digest a name names, or absent (71).

#### Scenario: A name made and moved

- **WHEN** a name is made from nothing and then moved from the digest it is at
- **THEN** resolve answers the digest it was moved to, and `index.json` holds exactly one entry with that ref name

#### Scenario: A name moved from where it is not

- **WHEN** a name is moved from a digest it is not at, or from nothing when it names a digest
- **THEN** the move is refused naming the digest the name is at, and resolve still answers that digest

#### Scenario: Two writers move one name

- **WHEN** two handles on one layout, in two threads at once, each move one name to a different digest, both expecting the digest it is at
- **THEN** exactly one move succeeds, the other is refused naming the digest the first moved it to, and the name is where the first moved it

#### Scenario: A name moved to a digest not held

- **WHEN** a name is moved to a digest the layout does not hold
- **THEN** the move is answered absent naming that digest, and the name does not move

#### Scenario: A name naming nothing

- **WHEN** resolve is asked for a name never made
- **THEN** the answer is absent naming the name

### Requirement: Absent and unreadable are kept apart

A digest or a name the layout does not hold SHALL be answered absent.
A layout whose directory is gone, whose files cannot be read, or whose
`oci-layout` or `index.json` cannot be parsed SHALL be answered
unreadable, naming the file and carrying the operating system's or the
parser's words verbatim (58, 59, core.19). Every answer SHALL name the
store seam and the layout's profile with its path.

#### Scenario: A digest not held

- **WHEN** read is asked for a digest never put
- **THEN** the answer is absent naming the digest, from the store, naming the layout

#### Scenario: A layout that cannot be reached

- **WHEN** a layout's directory is removed and each operation is asked
- **THEN** each answers unreadable from the store, carrying the operating system's words for the missing `oci-layout` file unchanged

#### Scenario: A malformed index

- **WHEN** a layout's `index.json` holds text that is not an image index, and a name is resolved
- **THEN** the answer is unreadable naming `index.json` and carrying the parser's words, and the file is left as it is

### Requirement: The layout keeps the store's contract in the conformance suite

The layout store SHALL pass every scenario of the conformance suite's
store group, each on a fresh layout in a temporary directory, in the
profile's own tests, in `check-fast` (93, core.33).

#### Scenario: The store group over a layout

- **WHEN** the suite's store group runs over the layout store, a new layout in a temporary directory for each scenario
- **THEN** the report names the layout's profile and every scenario passes

### Requirement: An index holds its revision and repository in its bytes

put-artifact SHALL write an index's revision and its publishing
repository's owner and name as annotations of the OCI image index, each
only where the index metadata names it, and read SHALL answer them. An
index naming neither SHALL be written in the same bytes as before they
existed, so its digest does not change (1, 5, 13, 138).

#### Scenario: An index read back with where it came from

- **WHEN** an index naming a revision and the repository `acme/site` is put and its digest is read
- **THEN** the read answers that revision and that repository, beside its component, version and artifacts

#### Scenario: An index naming neither keeps its digest

- **WHEN** an index naming no revision and no repository is put
- **THEN** its image index carries no revision or repository annotation, and its digest is the one the same index had before indexes named them

### Requirement: A name's versions are the index's names

The layout store SHALL answer the listing of an ecosystem and a name
from the ref names of its `index.json` that read back as that
ecosystem's and that name's store names, answering each one's version,
and the empty list where none does (138).

#### Scenario: Versions listed from the index's names

- **WHEN** a layout store names `artifact/npm/@acme/site@1.0.0`, `artifact/npm/@acme/site@1.1.0+b.1`, `artifact/npm/@acme/site-cli@1.0.0` and `site-v1.0.0`, and the versions of `npm` `@acme/site` are asked
- **THEN** the answer is 1.0.0 and 1.1.0+b.1 and no other

#### Scenario: A name the layout does not hold

- **WHEN** the versions of a name the layout store names at no version are asked
- **THEN** the answer is the empty list, and nothing is written

### Requirement: A name made at bytes says when it was made

The layout SHALL stamp the index entry of each name it makes or moves
at bytes with `org.opencontainers.image.created`, the moment it was
written, beside its ref name (145, C.2).

#### Scenario: A cache entry's index entry

- **WHEN** a name `cache/b7e1` is made at bytes
- **THEN** its entry in `index.json` carries the ref name and the moment it was made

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
`io.github.agentplot.timber.breaking`, or of `dev.timber.breaking` in an
index of that set of names, that is neither `true` nor `false` SHALL read
as saying nothing, and SHALL leave the index readable.

#### Scenario: A published timber reads the new word

- **WHEN** the reader of the newest timber published before this change reads an index that says yes, and the same index with no word
- **THEN** both reads answer the same component, version, artifacts, revision and repository

#### Scenario: A value of a later timber

- **WHEN** an index of either set of names whose annotation for a breaking change is `perhaps` is read
- **THEN** the index is answered, and it says nothing of a breaking change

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

### Requirement: The layout holds a signed result by its name

The layout SHALL hold a signed result as an index entry whose ref name is
`cache/runs/sha256-` and the 64 hex digits of its bytes' digest, with the
moment it was named, and SHALL list it among its cache entries under that
name without `cache/`.

#### Scenario: A result in a layout

- **WHEN** a signed result and one build's entry are named in a layout
- **THEN** the result's bytes read back by its name, and the listing has the build's entry and the result, each with its moment

### Requirement: The layout stamps an entry named again

A name under `cache/` that is made at the digest it is at already SHALL
have the moment of that make on its index entry, and the blob and every
other entry SHALL stay as they are.

#### Scenario: An entry named twice

- **WHEN** a cache entry is named at a digest, and an hour later named at it again
- **THEN** its index entry has the later moment, and `index.json` has one entry of that name
