## MODIFIED Requirements

### Requirement: The host keeps which versions it published from which revisions

After a publish moves a version's name to its index, the keeper SHALL
record one publish for that version naming its component, version, tag,
revision, branch, the index's digest and the store it was offered to,
the store as the host's bindings name it, where the index names notes,
the last release tag and the revisions of the commits its notes were
rendered from, and its link whole (61, 118, 134, 144, core.20).

#### Scenario: An entry after a publish

- **WHEN** a version is published
- **THEN** the keeper holds one publish for that component and version naming the revision, the branch, the index's digest, the store, the revisions its notes were rendered from and its link, and no other envelope, no artifact digest, no notes' text and no credential

#### Scenario: The store as the bindings name it

- **WHEN** the built binary publishes a version on a host whose bindings file names `[store] layout` with a path beginning `~/`, and status is asked with `--json`
- **THEN** the version's entry names the store as `layout` and that path with `~/` expanded

#### Scenario: Nothing kept of a refused publish

- **WHEN** a publish is refused or stops before its index
- **THEN** the keeper holds no publish for that version

#### Scenario: An entry written before notes

- **WHEN** a publish of a version whose index names no notes is recorded, and the same version is published again
- **THEN** the publish reads back naming no notes, the keeper answers each record of it held, and it is held once

### Requirement: The record is rebuilt from the store and git

A rebuild SHALL record from what the bound store and git hold: for each
component the policy file declares at a landed revision, each tag
carrying its prefix that names a revision the branch landed, and whose
name the store resolves to that component's index at that version, one
publish, the same a publish of it records, its link the first the store
holds beside that index made for the tag's revision, or none (61 to 63).

#### Scenario: S12, everything kept is deleted and rebuilt

- **WHEN** two components' versions are published and promoted, an environment reports, the drive's store `timber_local` is deleted, and the record is rebuilt
- **THEN** the keeper holds the same publishes, the notes' commits and the links among them, and the same reports as before the deletion, and no promotion is appended; status answers the same record as before, each promoted channel empty and each environment following one saying its channel is empty; and once the next move of each channel, the policy's or a person's, moves it again to the version it was at, bringing its chain from the claims attached in the store, status answers the same channels and environments as before

#### Scenario: A claimed version with no index

- **WHEN** a version's tag is claimed but the store names no index under it, and the record is rebuilt
- **THEN** the keeper holds no publish for that version, as a publish that stopped before its index records none

#### Scenario: A version another branch landed

- **WHEN** a tag carrying a component's prefix names a revision the branch asked for did not land, and the record is rebuilt for that branch
- **THEN** the keeper holds no publish for that tag

#### Scenario: A version published before notes

- **WHEN** a tag's index names no notes and the record is rebuilt
- **THEN** that version's publish names no notes' commits

#### Scenario: A version published before links

- **WHEN** a tag's index carries no link and the record is rebuilt
- **THEN** that version's publish holds no link

#### Scenario: A version two hosts published

- **WHEN** a tag's index carries a link by `laptop` and then a link by `main`, and the record is rebuilt
- **THEN** that version's publish holds `laptop`'s link, byte for byte as attached

### Requirement: A rebuild never rewrites what the record holds

A rebuild SHALL leave a record the keeper already holds with the same
content as it is and answer it held, a publish compared on every part
but its link, SHALL answer a publish held with other content refused
naming its component and version, leaving it as it is, and SHALL remove
nothing (63).

#### Scenario: A rebuild over a whole record

- **WHEN** the record is rebuilt while the keeper holds every publish and report already
- **THEN** every one is answered held, and the keeper records nothing

#### Scenario: An entry that disagrees

- **WHEN** the keeper holds a publish of a version naming another index than the store names for its tag, and the record is rebuilt
- **THEN** that publish is answered refused naming its component and version, it is unchanged, and every other version is rebuilt

#### Scenario: An entry held with no link

- **WHEN** the keeper holds a publish of a version with no link, as one recorded before this change, its index now carries a link, and the record is rebuilt
- **THEN** that publish is answered held, and it is unchanged

### Requirement: An entry keeps nothing the store or git holds besides

An entry SHALL keep nothing the store or git holds besides what it
names: no artifact, no claim but its link, no notes' text and no
credential (61, 64, core.20, core.21). Its link is the publish's record
of its landing, carried whole as every event of timber's store carries
its claim (`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: An entry of a version with notes and claims

- **WHEN** a version whose index names two artifacts, each with claims attached, and notes is published
- **THEN** its entry holds no artifact's bytes or digest, no envelope but its link, no notes' text and no credential
