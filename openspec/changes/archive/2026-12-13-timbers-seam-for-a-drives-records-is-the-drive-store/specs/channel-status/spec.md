## MODIFIED Requirements

### Requirement: Status shows every channel the policy declares

Status SHALL answer, for the branch asked (by default `main`), the
landed revision at the branch's head that its policy was read at, and
every channel the policy at that revision declares, as the policy seam
lists them (131): each with the component it belongs to (125), how it
moves, and the channel it is bound to where it is one (37, 83), and
either the one version its chain's head moved it to, by version and
index, or that it is empty (31, 101).

#### Scenario: Two channels, one promoted

- **WHEN** the policy declares `beta` and `stable` of one component, and the drive store holds two promotions of `stable` and none of `beta`
- **THEN** status names both, `beta` empty and `stable` at the version and index of its second promotion, each with its component and how it moves

#### Scenario: A host that never published

- **WHEN** status is asked on a host whose record holds nothing, of a repository whose promotion chain holds a promotion
- **THEN** the channel is shown at its version, and the record's part of the answer is absent naming the record, apart from the channels

#### Scenario: A policy that declares no channel

- **WHEN** the policy at the landed head declares no channel
- **THEN** status answers an empty list of channels, never absent

#### Scenario: A head not landed

- **WHEN** the local branch's head is a revision the landing has not landed
- **THEN** the channels' part is refused naming the branch and the revision, and the record's part still answers

### Requirement: Every reader gets one answer as of when it read

Status SHALL say when it asked, in seconds since the Unix epoch and as
a person reads a time in UTC, and every reader of one drive's store
SHALL see one version per channel (36). Where the drive store answers a
chain as last read, status SHALL show that chain, saying when it was
read and carrying the store's own words verbatim, and SHALL never show
it as refused or as empty (36, 60, 61).

#### Scenario: Two machines, one answer

- **WHEN** one checkout promotes and a second checkout of the same repository on the drive, which never published, asks status
- **THEN** both answer the same version and chain for every channel

#### Scenario: The ledger's remote cannot be reached

- **WHEN** the landing answers the branch's head landed, and the drive store answers a chain as last read at a moment with its sync's words
- **THEN** the channel is shown at the version of the chain as last read, with that moment and those words, and nothing is shown refused

#### Scenario: The landing cannot be read

- **WHEN** the landing answers unreadable with its source's words
- **THEN** the channels' part is unreadable carrying those words verbatim, never refused, the record's part answers, and status exits 0

### Requirement: Each channel's answer is its own

Status SHALL answer each channel apart: a chain the drive store cannot read
SHALL be that channel's unreadable answer with the drive store's words, a
fork the drive store refuses that channel's refusal naming the claims, and a
channel never promoted empty, and SHALL never answer one as another
(58, 59, 105, core.19). One channel's answer SHALL leave every other
channel shown as it is.

#### Scenario: One chain cannot be read

- **WHEN** the drive store answers `beta`'s chain unreadable with the words `fatal: unable to access` and `stable`'s chain as held
- **THEN** `beta` is shown unreadable carrying those words verbatim, `stable` is shown at its version, and status exits 0

#### Scenario: A forked chain

- **WHEN** the drive store refuses `stable`'s chain as a fork
- **THEN** `stable` is shown refused naming both claims, and never empty

### Requirement: Asking reaches no signer or target and writes nothing but the host's copy

Status SHALL ask the landing, the policy and the drive store, and SHALL ask
the bound store, no signer and no target anything (60, rule core.32).
It SHALL record nothing through the drive store, and write nothing but what
the drive's store keeps of its own copy on the host. With the bound
store unreachable it SHALL answer the same channels, chains,
installations and record (S10).

#### Scenario: The store unreachable

- **WHEN** every operation of the bound store is unreadable and status is asked
- **THEN** status answers the same channels, chains, installations and record it answered before, nothing is refused, no signer signs anything, and the targets record no call

#### Scenario: Nothing written but the copy

- **WHEN** status is asked
- **THEN** the drive store records no append, publish, report or refusal, and the store records no call

### Requirement: Status reads each channel from the promotion chain, and one component's when asked

A channel's version SHALL be read from the drive store alone, never from a
name in the store (101, 106). Asked for one component, status SHALL
show that component's channels alone.

#### Scenario: A name in the store behind the chain

- **WHEN** `stable`'s name in the store names 0.1.0's index while its chain's head moved it to 0.2.0
- **THEN** status shows `stable` at 0.2.0 and its index

#### Scenario: One component asked

- **WHEN** the repository declares `lib` and `web`, each with a channel `beta`, and status is asked for `lib`
- **THEN** status shows `lib`'s `beta` alone

### Requirement: Status answers the drive and its store's sync

Status SHALL name the drive it read and its store, and answer the
store's sync as the drive store gives it, beside the channels, on the command
line, in its JSON and on the host's page alike. A sync the drive store
cannot answer SHALL be its own unreadable part, and the rest SHALL
stand.

#### Scenario: The drive local

- **WHEN** status is asked with no drive named
- **THEN** its answer names the drive `local`, the store `timber_local`, and a sync of no backend

#### Scenario: A bindings file that cannot be read

- **WHEN** the host's bindings file cannot be read and status is asked with no drive named
- **THEN** the channels' part is unreadable naming the file, and the answer still names the drive `local` and the store `timber_local`, as text and in its JSON
