## MODIFIED Requirements

### Requirement: Everything kept deleted answers the same

With the drive's store deleted, status SHALL answer the same record
once rebuilt from the store and git, each promoted channel empty and
each environment following one saying its channel is empty; and each
channel's same chain, and the same environments, once the gate has
brought that chain back from the claims attached in the store, at its
next act on that channel (63, S12).

#### Scenario: The record deleted

- **WHEN** the drive's store `timber_local` is deleted, the record is rebuilt, the gate then promotes `beta` to a new version, and status is asked again
- **THEN** the record equals the one answered before the deletion, and `beta`'s chain holds every claim it held before, then the new one

#### Scenario: The reports' copy deleted

- **WHEN** `stable` is promoted and `srv`, which follows it, reports, status is asked, the drive's store `timber_local` is deleted, the record is rebuilt, and status is asked again
- **THEN** `stable` is empty and `srv` says its channel is empty; and once the gate promotes `stable` again to the version it was at, bringing its chain, the environments' part of the answer equals the one answered before the deletion

### Requirement: Asking reaches no signer or target and writes nothing but the host's copy

Status SHALL ask the landing, the policy and the keeper, and SHALL ask
the bound store, no signer and no target anything (60, rule core.32).
It SHALL record nothing through the keeper, and write nothing but what
the drive's store keeps of its own copy on the host. With the bound
store unreachable it SHALL answer the same channels, chains,
environments and record (S10).

#### Scenario: The store unreachable

- **WHEN** every operation of the bound store is unreadable and status is asked
- **THEN** status answers the same channels, chains, environments and record it answered before, nothing is refused, no signer signs anything, and the targets record no call

#### Scenario: Nothing written but the copy

- **WHEN** status is asked
- **THEN** the keeper records no append, publish, report or refusal, and the store records no call

### Requirement: Every reader gets one answer as of when it read

Status SHALL say when it asked, in seconds since the Unix epoch and as
a person reads a time in UTC, and every reader of one drive's store
SHALL see one version per channel (36). Where the keeper answers a
chain as last read, status SHALL show that chain, saying when it was
read and carrying the store's own words verbatim, and SHALL never show
it as refused or as empty (36, 60, 61).

#### Scenario: Two machines, one answer

- **WHEN** one checkout promotes and a second checkout of the same repository on the drive, which never published, asks status
- **THEN** both answer the same version and chain for every channel

#### Scenario: The ledger's remote cannot be reached

- **WHEN** the landing answers the branch's head landed, and the keeper answers a chain as last read at a moment with its sync's words
- **THEN** the channel is shown at the version of the chain as last read, with that moment and those words, and nothing is shown refused

#### Scenario: The landing cannot be read

- **WHEN** the landing answers unreadable with its source's words
- **THEN** the channels' part is unreadable carrying those words verbatim, never refused, the record's part answers, and status exits 0

### Requirement: Status reads each channel from the ledger, and one component's when asked

A channel's version SHALL be read from the keeper alone, never from a
name in the store (101, 106). Asked for one component, status SHALL
show that component's channels alone.

#### Scenario: A name in the store behind the chain

- **WHEN** `stable`'s name in the store names 0.1.0's index while its chain's head moved it to 0.2.0
- **THEN** status shows `stable` at 0.2.0 and its index

#### Scenario: One component asked

- **WHEN** the repository declares `lib` and `web`, each with a channel `beta`, and status is asked for `lib`
- **THEN** status shows `lib`'s `beta` alone

## ADDED Requirements

### Requirement: Status answers the drive and its store's sync

Status SHALL name the drive it read and its store, and answer the
store's sync as the keeper gives it, beside the channels, on the command
line, in its JSON and on the host's page alike. A sync the keeper
cannot answer SHALL be its own unreadable part, and the rest SHALL
stand.

#### Scenario: The drive local

- **WHEN** status is asked with no drive named
- **THEN** its answer names the drive `local`, the store `timber_local`, and a sync of no backend

#### Scenario: A bindings file that cannot be read

- **WHEN** the host's bindings file cannot be read and status is asked with no drive named
- **THEN** the channels' part is unreadable naming the file, and the answer still names the drive `local` and the store `timber_local`, as text and in its JSON
