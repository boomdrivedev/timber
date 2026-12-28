# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Status reads each channel from the ledger, and one component's when asked`
- TO: `### Requirement: Status reads each channel from the promotion chain, and one component's when asked`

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

- **WHEN** the policy declares `beta` and `stable` of one component, and the keeper holds two promotions of `stable` and none of `beta`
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

### Requirement: Each channel's answer is its own

Status SHALL answer each channel apart: a chain the keeper cannot read
SHALL be that channel's unreadable answer with the keeper's words, a
fork the keeper refuses that channel's refusal naming the claims, and a
channel never promoted empty, and SHALL never answer one as another
(58, 59, 105, core.19). One channel's answer SHALL leave every other
channel shown as it is.

#### Scenario: One chain cannot be read

- **WHEN** the keeper answers `beta`'s chain unreadable with the words `fatal: unable to access` and `stable`'s chain as held
- **THEN** `beta` is shown unreadable carrying those words verbatim, `stable` is shown at its version, and status exits 0

#### Scenario: A forked chain

- **WHEN** the keeper refuses `stable`'s chain as a fork
- **THEN** `stable` is shown refused naming both claims, and never empty

### Requirement: Status says when the landing was fetched

The channels' part of status SHALL say how the landing of the branch's
head was read: from the landing itself, or from the host's copy as last
fetched, with when it was fetched, as seconds since the Unix epoch and
as a person reads a time in UTC, and the remote's words verbatim; the
channels SHALL then be shown as for a landing read from its remote, on
the command line, in its JSON and on the host's page alike (36, 56, 57,
60, 77).

#### Scenario: The landing's remote cannot be reached

- **WHEN** the landing answers the branch's head landed from its copy as last fetched, with a time and the remote's words
- **THEN** status shows every channel the policy declares, says the landing was read as last fetched at that time in UTC with those words verbatim, shows nothing refused, and exits 0

#### Scenario: Cut off from both remotes

- **WHEN** a machine that read the landing from its remote and each chain from the drive's store is cut off from both, and asks status
- **THEN** every channel is shown at the version of its chain as last read, the landing and each chain saying when they were fetched, and the page and `--json` give the same answer as the command line

#### Scenario: The head not landed as last fetched

- **WHEN** the landing answers the branch's head not landed from its copy
- **THEN** the channels' part is refused naming the copy's time and the remote's words, saying to ask again, and the record's part answers

### Requirement: The changelog's notes are rendered from git on any machine

Status SHALL render a version's notes in the changelog from the
repository's history alone: the version's tag that the branch's landed
head reaches, its revision landed, the commits the version rule derives
there under the policy file that revision holds, rendered by the rule's
tool as a publish renders them (21, 63, 134). It SHALL ask no store,
signer or target for them and write nothing (60, core.32), so every
reader of one promotion chain and one history is shown the same notes
(36).

#### Scenario: A host that never published

- **WHEN** one machine publishes and promotes a version, and a second machine whose record holds nothing asks status of the same repository
- **THEN** the second machine answers the same notes for that version as the first

#### Scenario: The store unreachable

- **WHEN** every operation of the store is unreadable and status is asked of a channel promoted twice
- **THEN** status answers the same notes it answered before, and the store and signer record no call

### Requirement: Status reads each channel from the promotion chain, and one component's when asked

A channel's version SHALL be read from the keeper alone, never from a
name in the store (101, 106). Asked for one component, status SHALL
show that component's channels alone.

#### Scenario: A name in the store behind the chain

- **WHEN** `stable`'s name in the store names 0.1.0's index while its chain's head moved it to 0.2.0
- **THEN** status shows `stable` at 0.2.0 and its index

#### Scenario: One component asked

- **WHEN** the repository declares `lib` and `web`, each with a channel `beta`, and status is asked for `lib`
- **THEN** status shows `lib`'s `beta` alone
