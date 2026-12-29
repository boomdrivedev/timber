# host-record Specification

## Purpose
What a host keeps of the versions it published, readable with a file
reader and no timber process, and `timber status` answered from it
alone, reaching no store, signer or target and writing nothing.

## Requirements

### Requirement: The host keeps which versions it published from which revisions

After a publish moves a version's name to its index, the drive store SHALL
record one publish for that version naming its component, version, tag,
revision, branch, the index's digest and the store it was offered to,
as its binding names it, each output the index names, where the index names
notes, their text and digest with the last release tag and the revisions of
the commits they were rendered from, and its link whole (61, 118, 134, 144, core.20).

#### Scenario: An entry after a publish

- **WHEN** a version is published
- **THEN** the drive store holds one publish for that component and version naming the revision, the branch, the index's digest, the store, each output with its digest, its notes with the revisions they were rendered from, and its link, and no other envelope and no credential

#### Scenario: The store as the bindings name it

- **WHEN** the built binary publishes a version on a host whose bindings file names `[store] layout` with a path beginning `~/`, and status is asked with `--json`
- **THEN** the version's entry names the store as `layout` and that path with `~/` expanded

#### Scenario: Nothing kept of a refused publish

- **WHEN** a publish is refused or stops before its index
- **THEN** the drive store holds no publish for that version

#### Scenario: An entry of a version with no notes

- **WHEN** a publish of a version whose index names no notes is recorded, and the same version is published again
- **THEN** the publish reads back naming no notes, the drive store answers each record of it held, and it is held once

### Requirement: Status answers from the record alone

`timber status` SHALL answer, as the record's part of its answer and
beside the channels, for each component, the versions the drive's store
holds of the repository, each with its revision, branch, index's digest
and store, and its notes where its publish names them, from the drive store
and the repository's own history alone, ordered by the version rules
(23), and SHALL reach no bound store, signer or target and record
nothing (60, 132, core.32).

#### Scenario: Status after a publish

- **WHEN** a version is published and status is asked
- **THEN** the record's part answers that component's version, revision, index's digest and notes, and the fake store, signer and targets record no call made by status

#### Scenario: Status writes nothing

- **WHEN** status is asked
- **THEN** the drive store records no publish, promotion, report or refusal, and the fake store records no call

#### Scenario: Which version a revision became

- **WHEN** status is asked for one revision this host published
- **THEN** the record's part answers the version each component took at that revision, and no other

### Requirement: Status keeps absent and unreadable apart

The record's part of status SHALL answer absent when the drive's store
holds no publish of the repository, and unreadable naming the store,
with its words, when the drive store cannot read it; it SHALL never answer an
unreadable record as absent or as an empty list (58, 59, core.19). An
absent or unreadable record SHALL leave the channels' part answered as
it is, and status SHALL exit 0 with both parts.

#### Scenario: Nothing kept

- **WHEN** status is asked in a repository the drive's store holds no publish of
- **THEN** the record's part is absent, naming the store it looked in, and the channels are shown

#### Scenario: An entry that cannot be read

- **WHEN** the drive store's publishes are faulted unreadable with the words `database disk image is malformed`
- **THEN** the record's part is unreadable naming the store with those words verbatim

### Requirement: The record is rebuilt from the store and git

A rebuild SHALL record from what the bound store and git hold: for each
component the policy file declares at a landed revision, each tag
carrying its prefix that names a revision the branch landed, and whose
name the store resolves to that component's index at that version, one
publish, the same a publish of it records, its notes read from their
artifact and its link the first the store holds beside that index made for
the tag's revision, or none (61 to 63).

#### Scenario: S12, everything kept is deleted and rebuilt

- **WHEN** two components' versions are published and promoted, an installation reports, the drive's store `timber_local` is deleted, and the record is rebuilt
- **THEN** the drive store holds the same publishes, the notes' commits and the links among them, and the same reports as before the deletion, and no promotion is appended; status answers the same record as before, each promoted channel empty and each installation following one saying its channel is empty; and once the next move of each channel, the policy's or a person's, moves it again to the version it was at, bringing its chain from the claims attached in the store, status answers the same channels and installations as before

#### Scenario: A claimed version with no index

- **WHEN** a version's tag is claimed but the store names no index under it, and the record is rebuilt
- **THEN** the drive store holds no publish for that version, as a publish that stopped before its index records none

#### Scenario: A publish held already

- **WHEN** the drive store holds a version's publish that differs from the rebuilt one in its link or its notes' text alone, which the notes' digest names
- **THEN** the rebuild answers it held and writes nothing of it

#### Scenario: A version another branch landed

- **WHEN** a tag carrying a component's prefix names a revision the branch asked for did not land, and the record is rebuilt for that branch
- **THEN** the drive store holds no publish for that tag

#### Scenario: A version with no notes

- **WHEN** a tag's index names no notes and the record is rebuilt
- **THEN** that version's publish names no notes' commits

#### Scenario: A version with no link

- **WHEN** a tag's index carries no link and the record is rebuilt
- **THEN** that version's publish holds no link

#### Scenario: A version two hosts published

- **WHEN** a tag's index carries a link by `laptop` and then a link by `main`, and the record is rebuilt
- **THEN** that version's publish holds `laptop`'s link, byte for byte as attached

### Requirement: A rebuild writes only the record

A rebuild SHALL ask the landing first and refuse a revision its branch
has not landed before anything else is read; it SHALL ask the bound
store only to resolve names and read digests, sign nothing, and write
nothing but the drive store's publishes and reports, appending no promotion
(60, 63).

#### Scenario: Nothing written to the store

- **WHEN** the record is rebuilt
- **THEN** the store was asked only to resolve and read, and the signer was asked nothing

#### Scenario: A rebuild of a revision not landed

- **WHEN** a rebuild is asked for a revision its branch has not landed
- **THEN** it is refused naming the branch and the revision, and the store and the drive store are asked nothing

### Requirement: A rebuild never rewrites what the record holds

A rebuild SHALL leave a record the drive store already holds with the same
content as it is and answer it held, a publish compared on every part
but its link, SHALL answer a publish held with other content refused
naming its component and version, leaving it as it is, and SHALL remove
nothing (63).

#### Scenario: A rebuild over a whole record

- **WHEN** the record is rebuilt while the drive store holds every publish and report already
- **THEN** every one is answered held, and the drive store records nothing

#### Scenario: An entry that disagrees

- **WHEN** the drive store holds a publish of a version naming another index than the store names for its tag, and the record is rebuilt
- **THEN** that publish is answered refused naming its component and version, it is unchanged, and every other version is rebuilt

#### Scenario: An entry held with no link

- **WHEN** the drive store holds a publish of a version with no link, its index now carries a link, and the record is rebuilt
- **THEN** that publish is answered held, and it is unchanged

### Requirement: A rebuild that cannot read is unreadable, and writes nothing

A rebuild SHALL answer unreadable, recording nothing, when the bound
store, the shared history or the drive store cannot be read, or when a tag's
name resolves to a digest that holds no index of that component at that
version, naming what could not be read with the source's own words (58,
59, rule core.19).

#### Scenario: The store unreachable

- **WHEN** the store's resolve is unreadable with the words `connection refused` and the record is rebuilt
- **THEN** the answer is unreadable carrying `connection refused` verbatim, and the drive store records nothing

#### Scenario: A name at something else

- **WHEN** a version's tag name in the store resolves to a digest that holds bytes rather than that component's index
- **THEN** the answer is unreadable naming the tag and the digest, and the drive store records nothing

### Requirement: Status shows each version's notes from git

For each version whose entry names the commits its notes were rendered
from, status SHALL render those commits again from the repository's own
history with the rule's tool and the same form a publish renders, and
show them beside the version. A version whose entry names none SHALL
show no notes; a commit the history no longer holds SHALL make that
version's notes unreadable naming the commit, and the rest of the
answer SHALL stand (58, 60, 132, 134, core.19).

#### Scenario: The notes status shows are the notes carried

- **WHEN** a version is published and status is asked
- **THEN** the notes status shows are byte for byte the bytes of the `notes` artifact the version's index names in the fake store

#### Scenario: No notes, and notes that cannot be read

- **WHEN** status is asked with one entry naming no notes and another naming a commit the history does not hold
- **THEN** the first version is answered with no notes, the second with its notes unreadable naming that commit, and both versions are answered with their revision and index

#### Scenario: Notes on the command line

- **WHEN** `timber status` is asked as text and with `--json` after a publish
- **THEN** the text prints the notes indented beneath the version's line, and the JSON carries the notes beside the version in the one answer form, `answer` naming `ok` with the text

### Requirement: An entry keeps nothing the store or git holds besides

An entry SHALL keep nothing the store or git holds besides what it
names: no artifact's bytes, no claim but its link and no credential
(61, 64, core.20, core.21). It names each output and its digest as the
index does, and keeps the notes' text as far as the event takes it. Its
link is the publish's record of its landing, carried whole as every event
of timber's store carries its claim (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: An entry of a version with notes and claims

- **WHEN** a version whose index names two artifacts, each with claims attached, and notes is published
- **THEN** its entry names the two artifacts by their digests and holds the notes' text, and holds no artifact's bytes, no envelope but its link and no credential

### Requirement: A rebuilt entry's notes are derived again at the tag's revision

Where the index of a rebuilt entry names notes, the entry's commits
SHALL be those the version rule derives the version from again at the
tag's revision, under the policy file at that revision (21, 63, 134).

#### Scenario: A version with notes rebuilt

- **WHEN** a version whose index names notes is published, and the record is deleted and rebuilt
- **THEN** the rebuilt entry names the commits the version rule derives at the tag's revision, the same commits the publish's entry named

### Requirement: Every checkout of a drive reads one record

The record SHALL be the drive's, read alike by every checkout of the
repository on the host and by every host whose store of the drive
syncs, whichever published the version.

#### Scenario: Two checkouts, one record

- **WHEN** a version is published from one worktree of a repository and status is asked in another worktree of it on the same host, both with the drive `local`
- **THEN** status answers that version

### Requirement: A rebuild records the reports of each installation that the store holds and appends no promotion

A rebuild SHALL, for each installation the policy declares at the landed
revision, record each report attached beside an index of its component
in the bound store that the drive store lacks, as signed. It SHALL append no
promotion, since only a move appends one, the policy's or a person's
(`the-ledger-is-a-signed-chain-held-behind-a-seam`).

#### Scenario: Reports rebuilt, the chain not

- **WHEN** `stable` was promoted to `0.2.0` and `srv` reported it, the drive's store is deleted, and the record is rebuilt
- **THEN** the drive store holds `srv`'s report byte for byte as attached, and `stable`'s chain is empty

#### Scenario: A drive store as last read

- **WHEN** the drive store answers as last read and the record is rebuilt
- **THEN** the rebuild is unreadable with the drive store's words, and nothing is recorded

#### Scenario: A drive store as last read under a policy of no installation

- **WHEN** the policy declares no installation, the drive store answers its read as last read, and the record is rebuilt
- **THEN** the rebuild is unreadable with the drive store's words, and no publish is recorded
