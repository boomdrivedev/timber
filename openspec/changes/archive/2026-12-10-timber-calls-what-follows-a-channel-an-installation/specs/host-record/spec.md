## MODIFIED Requirements

### Requirement: The record is rebuilt from the store and git

A rebuild SHALL record from what the bound store and git hold: for each
component the policy file declares at a landed revision, each tag
carrying its prefix that names a revision the branch landed, and whose
name the store resolves to that component's index at that version, one
publish, the same a publish of it records, its link the first the store
holds beside that index made for the tag's revision, or none (61 to 63).

#### Scenario: S12, everything kept is deleted and rebuilt

- **WHEN** two components' versions are published and promoted, an installation reports, the drive's store `timber_local` is deleted, and the record is rebuilt
- **THEN** the keeper holds the same publishes, the notes' commits and the links among them, and the same reports as before the deletion, and no promotion is appended; status answers the same record as before, each promoted channel empty and each installation following one saying its channel is empty; and once the next move of each channel, the policy's or a person's, moves it again to the version it was at, bringing its chain from the claims attached in the store, status answers the same channels and installations as before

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

## REMOVED Requirements

### Requirement: A rebuild records the reports the store holds and appends no promotion

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A rebuild records each installation's reports the store holds and appends no promotion".

## ADDED Requirements

### Requirement: A rebuild records each installation's reports the store holds and appends no promotion

A rebuild SHALL, for each installation the policy declares at the landed
revision, record each report attached beside an index of its component
in the bound store that the keeper lacks, as signed. It SHALL append no
promotion, since only a move appends one, the policy's or a person's
(`the-ledger-is-a-signed-chain-held-behind-a-seam`).

#### Scenario: Reports rebuilt, the chain not

- **WHEN** `stable` was promoted to `0.2.0` and `srv` reported it, the drive's store is deleted, and the record is rebuilt
- **THEN** the keeper holds `srv`'s report byte for byte as attached, and `stable`'s chain is empty

#### Scenario: A keeper as last read

- **WHEN** the keeper answers as last read and the record is rebuilt
- **THEN** the rebuild is unreadable with the keeper's words, and nothing is recorded

#### Scenario: A keeper as last read under a policy of no installation

- **WHEN** the policy declares no installation, the keeper answers its read as last read, and the record is rebuilt
- **THEN** the rebuild is unreadable with the keeper's words, and no publish is recorded
