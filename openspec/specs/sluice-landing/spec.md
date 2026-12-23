# sluice-landing Specification

## Purpose
The landing seam bound to sluice's records (C.5): whether a branch
landed a revision, read from sluice's log for the branch, and the signed
run records that landed it, carried whole as sluice wrote them.

## Requirements

### Requirement: A revision is landed when sluice's log holds its landing

The sluice landing SHALL answer that a branch has landed a revision
only when sluice's log for the branch holds a landing recorded as done
whose commits include the revision: those on the first-parent line
from the revision it moved the branch to, back to the one it moved it
from (77, C.5; sluice 23). Any other revision, though the branch's
history holds it, SHALL be answered not landed.

#### Scenario: Each commit of a landing of two entries

- **WHEN** sluice lands two entries together, writing one landing commit for each, and landed is asked of each commit
- **THEN** both answer landed

#### Scenario: A commit sluice did not land

- **WHEN** landed is asked of a commit of the branch's history from before sluice ran the branch
- **THEN** it answers not landed, as an answer and not a refusal

#### Scenario: A landing begun and not finished

- **WHEN** the log holds a landing begun and no record that it was done
- **THEN** landed answers not landed for its commits

### Requirement: The log is read where sluice keeps it

The log SHALL be read from the remote's records of the branch where the
remote holds them, and otherwise from the host's own records of the
branch, with no sluice process running (sluice C.6).

#### Scenario: A branch on one host

- **WHEN** sluice keeps a branch's records in the host's own files and lands a revision on it
- **THEN** landed answers landed, read from those files with no sluice process running

### Requirement: Verdicts are the signed results of the combination that landed it

Verdicts-of SHALL read the run records under every signer's
`refs/sluice/runs/<signer>` on the remote for the combination its
landing commit names, and SHALL answer one verdict per result of each:
its check the result's task, its build identity the result's key,
moon's hash, its outcome, its signer the name of the ref it was found
under, and the envelope it was found in (78, 104, C.5). A record whose
signed statement names another combination SHALL be left out.

#### Scenario: Two checks on one record

- **WHEN** a revision is landed on a run record by the signer `box` holding a pass of `app:test` and a fail of `app:lint`
- **THEN** verdicts-of answers two verdicts, `app:test` passed and `app:lint` failed, each with its key as the build identity, each by `box`, each carrying that record's envelope

#### Scenario: Two signers

- **WHEN** the signers `box` and `forge` each recorded a run of the combination that landed a revision
- **THEN** verdicts-of answers the verdicts of each under its own name

### Requirement: Where sluice signed nothing there are no verdicts

Where sluice signed no record for the revision, because the branch is
kept on one host or no signer ran it, verdicts-of SHALL answer an empty
set, neither absent nor unreadable (78; sluice ADR 0032).

#### Scenario: A branch sluice signs nothing on

- **WHEN** verdicts-of is asked of a revision landed on a branch sluice keeps in one host's files
- **THEN** it answers an empty set

### Requirement: A replayed result is carried as the pass that ran

For a result its record marks replayed, verdicts-of SHALL answer not
the replay but every signed pass recorded for the same key and the same
system by a run that was not a replay, from the combination that ran
it, under whichever signer's ref it was found, each as made and naming
where it was found (C.5; sluice 108). Which of those counts is the
policy's, never the landing's (9, 104, core.7). A replay with no such
pass SHALL give no verdict.

#### Scenario: A replay of an earlier landing's pass

- **WHEN** a revision's combination replays `app:test` under key K on `linux-x64`, and an earlier combination's record by `box` ran `app:test` under K on `linux-x64` and passed
- **THEN** verdicts-of answers a verdict of `app:test` on K by `box`, carrying the earlier record's envelope and naming where it was found, and no verdict carries the replay's envelope

#### Scenario: A pass on another system does not stand in

- **WHEN** the only earlier pass under the replayed key was run on another system
- **THEN** verdicts-of answers no verdict for the replayed result

### Requirement: Every envelope is carried whole

Each verdict SHALL carry the record it was found in whole, as sluice
wrote it: a host's envelope, its payload type, payload and every
signature with its key id; a pool's bundle, every byte, its verification
material among them, never its envelope alone. Each verdict SHALL say
where it was found: the remote, the signer's ref and the record's path
(12, C.5, core.8). The landing SHALL verify no signature and sign
nothing.

#### Scenario: The envelope as sluice wrote it

- **WHEN** a verdict's envelope from a host's record is written back in DSSE's own form
- **THEN** it holds the same payload type, payload, key ids and signatures as the record sluice wrote

#### Scenario: A pool's bundle kept whole

- **WHEN** a verdict's envelope from a pool's record is written back as sluice wrote it
- **THEN** its bytes are the bundle's, byte for byte, the verification material and the newline after the JSON among them

### Requirement: A landing that cannot be reached is unreadable

Where the repository cannot be read, landed and verdicts-of SHALL
answer unreadable naming the landing, carrying git's or the operating
system's words verbatim (58, 59, core.19). Where the remote holding
sluice's records does not answer, they SHALL answer from the host's
copy as last fetched (77, C.5), and SHALL answer unreadable with the
remote's words only where the copy holds nothing to answer from, never
not landed or an empty set.

#### Scenario: The remote is gone

- **WHEN** the remote's repository is removed before landed or verdicts-of was ever answered from it, and both are asked
- **THEN** both answer unreadable carrying git's words unchanged

### Requirement: sluice's landing group passes

The conformance suite's landing group SHALL pass over the sluice landing
in a scratch repository with a remote, every scenario on a repository
of its own, each verdict staged as a run record sluice's format holds,
signed with an SSH key as sluice's signers sign, a landing read as last
fetched among them (93, core.33).

#### Scenario: The landing group over sluice

- **WHEN** the suite's landing group runs over a rig binding the sluice landing
- **THEN** the report names the profile `sluice` and every scenario passed

#### Scenario: A real landing

- **WHEN** sluice itself lands a revision of a scratch repository whose gate requires one moon task, signing as `box`
- **THEN** landed answers landed, and verdicts-of answers that task's verdict by `box` with moon's hash, carrying the envelope sluice wrote under `refs/sluice/runs/box`

### Requirement: sluice's records are read on the remote, and from the copy where it does not answer

With a remote bound, each of sluice's refs the landing reads, the
branch's log and each signer's run records, SHALL be fetched into the
host's copy, which says when it was fetched; where the remote does not
answer, landed and verdicts-of SHALL answer from the copies as from the
remote, saying the oldest fetch time the answer rests on, with git's
words (77, 78, C.5). With no remote bound, the host's own records are
the landing, and every answer says so.

#### Scenario: Landed and verdicts as last fetched

- **WHEN** landed and verdicts-of are answered for a landed revision from the remote, the remote is removed, and both are asked again
- **THEN** they answer the same, landed and the same verdicts carried whole, from the copy, with a fetch time no earlier than the first answers and git's words unchanged

#### Scenario: A landing after the fetch

- **WHEN** sluice lands a revision after the host last fetched the branch's log, the remote is then removed, and landed is asked of the revision
- **THEN** it answers not landed from the copy, saying when the log was fetched, never landed

### Requirement: A run record is read in either of sluice's forms

The landing SHALL read a run record in either form sluice writes: a
host's bare DSSE envelope, and a pool's Sigstore bundle of
`application/vnd.dev.sigstore.bundle.v0.3+json`, whose `dsseEnvelope`
holds the statement and its one signature. Both forms of one statement
SHALL read to the same run and envelope
(`a-run-record-is-an-in-toto-statement-in-a-dsse-envelope@bdfb16bfbf00`).

#### Scenario: Both forms of one statement

- **WHEN** a pool's bundle, and a bare envelope that holds the bundle's own `dsseEnvelope`, are read
- **THEN** both read to the same run and the same envelope, but for the bundle that the pool's signature carries

### Requirement: A bundle sluice does not write is unreadable

A bundle of another media type, a bundle with no DSSE envelope, and a
bundle whose envelope holds other than one signature SHALL each be
unreadable, naming the remote, the signer's ref and the record's path,
and saying what the bundle lacks
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A bundle of another media type

- **WHEN** a record is a bundle of `application/vnd.dev.sigstore.bundle.v0.2+json`
- **THEN** it is unreadable, naming the remote, the signer's ref and the record's path, and saying that the bundle is of v0.2 and not of v0.3

#### Scenario: A bundle without its envelope

- **WHEN** a record is a bundle that holds a `messageSignature` and no `dsseEnvelope`
- **THEN** it is unreadable, naming the record, and saying that the bundle holds no DSSE envelope

#### Scenario: A bundle of two signatures

- **WHEN** a record is a bundle whose envelope holds two signatures
- **THEN** it is unreadable, naming the record, and saying that the envelope holds 2 signatures and not one

### Requirement: The results at a revision are the signed records under it

Checks-at SHALL read the run records under every signer's
`refs/sluice/runs/<signer>` for the revision itself, at the revision's
own path and with a signed statement that names it as its combination,
and SHALL answer one result for each result of each, as verdicts-of does
for the combination that landed a revision. A record whose signed
statement names another combination SHALL be left out.

#### Scenario: A check run after the landing

- **WHEN** `main` landed a revision on a combination whose record holds `cli:test`, and `forge` then recorded a run of the revision holding a pass of `cli:test-tools`
- **THEN** checks-at answers that pass alone, by `forge`, carrying its record's envelope, and verdicts-of answers `cli:test` alone

#### Scenario: A record under the revision that names another

- **WHEN** a record at the revision's path holds a signed statement naming another combination
- **THEN** checks-at leaves it out

#### Scenario: A revision whose merge was tested as itself

- **WHEN** the combination that landed a revision is the revision itself
- **THEN** checks-at answers the results of that record, since each was made at the revision

### Requirement: A replayed result at a revision is the pass that ran

Checks-at SHALL carry a replayed result as the signed pass that ran on
the same key and system, and SHALL answer nothing for a replay with no
such pass, as verdicts-of does.

#### Scenario: A replayed check

- **WHEN** `forge`'s record of a revision holds `cli:test-tools` replayed, and `box` recorded the pass that ran on that key and system for another combination
- **THEN** checks-at answers `box`'s pass with `box`'s envelope, and not the replay

### Requirement: The results at a revision are read as every record is

Checks-at SHALL read the remote where it answers, and otherwise the
host's copy as last fetched with the time and the remote's words; it
SHALL answer unreadable with those words where the copy holds nothing,
and an empty set where no remote is bound, as verdicts-of does.

#### Scenario: The remote gone after a read

- **WHEN** checks-at answered a result, and the remote is then removed
- **THEN** checks-at answers that result as last fetched, with git's words

#### Scenario: No remote

- **WHEN** no remote is bound and checks-at is asked of a landed revision
- **THEN** it answers an empty set
