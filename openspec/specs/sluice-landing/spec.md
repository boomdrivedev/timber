# sluice-landing Specification

## Purpose
The landing seam bound to sluice's landings (C.5): whether a branch
landed a revision and the revision whose gate judged it, each read from
the branch's landing commits, and the signed run records that landed it,
carried whole as sluice wrote them.

## Requirements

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

### Requirement: A revision is landed when it is a landing commit on the branch's line

The sluice landing SHALL answer that a branch has landed a revision only
where the revision is a commit on the first-parent line of the branch's
head, the head among them, that has two parents and whose message
carries a `Sluice-Submission` trailer, read by git's trailer rules (77,
C.5, `timber-reads-each-landing-from-its-landing-commit-alone`). Any
other revision, though the branch's history holds it, SHALL be answered
not landed, as an answer and not a refusal.

#### Scenario: Each commit of a landing of two entries

- **WHEN** sluice lands two entries in one push, writing one landing commit for each, and landed is asked of each commit
- **THEN** both answer landed

#### Scenario: A commit sluice did not land

- **WHEN** landed is asked of a commit of the branch's history from before sluice ran the branch
- **THEN** it answers not landed, as an answer and not a refusal

#### Scenario: A landing begun and not finished

- **WHEN** a landing commit is written and the branch is never moved to it, and landed is asked of it
- **THEN** it answers not landed

#### Scenario: A push outside sluice

- **WHEN** an owner pushes a commit of one parent and no sluice trailer onto the branch, and landed is asked of it
- **THEN** it answers not landed

#### Scenario: An entry's own commit

- **WHEN** an entry's head carries a `Sluice-Submission` trailer in its own message, and landed is asked of it once its landing commit is on the branch
- **THEN** it answers not landed, since the branch's first-parent line reaches it only through a second parent

#### Scenario: A landing of the base on a bolt's line

- **WHEN** a bolt is cut from `main` at one of `main`'s landing commits, and landed is asked of that commit on the bolt
- **THEN** it answers landed, since the commit is a landing commit on the bolt's first-parent line

### Requirement: A landed commit names the revision whose gate judged it

With a yes, landed SHALL answer the revision that the landing commit's
`Sluice-Judged-At` trailer names, read by git's trailer rules, as its
full commit id, where that revision is on the first-parent line below
the commit; and no revision where the commit carries no such trailer
(`the-policy-is-read-from-a-landed-revision@8d7c35e05ae1`). A no SHALL
name no revision.

#### Scenario: Two entries of one push

- **WHEN** one push lands two entries over the revision `B`, each landing commit naming `B`, and the second commit's first parent is the first
- **THEN** landed answers each commit landed with the judging revision `B`

#### Scenario: A bolt's opening landing

- **WHEN** a bolt cut from `main` at `M` lands its first entry, whose commit names `M`, and landed is asked of that commit on the bolt
- **THEN** it answers landed with the judging revision `M`, though no landing of the bolt made `M`

#### Scenario: The landing after a push outside sluice

- **WHEN** an owner pushes the commit `P` onto the branch, and the next landing commit names `P`
- **THEN** landed answers `P` not landed, and the landing commit landed with the judging revision `P`

#### Scenario: A repository's opening landing

- **WHEN** the first landing through sluice of a repository names the revision before it, which no landing made
- **THEN** landed answers the landing commit landed with that revision as its judging revision

#### Scenario: A landing commit that names none

- **WHEN** landed is asked of a landing commit whose message carries no `Sluice-Judged-At` trailer, as an older sluice wrote it
- **THEN** it answers landed with no judging revision

### Requirement: A judging revision off the commit's line is unreadable

Where a landing commit's `Sluice-Judged-At` trailer names a revision that
the repository does not hold, or one that is not on the first-parent
line below the commit, or where two such trailers name different
revisions, landed SHALL answer unreadable, naming the commit and the
trailer and saying which, never landed with its own revision or another
in its place (`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A revision off the line

- **WHEN** a landing commit on the branch names, in its `Sluice-Judged-At` trailer, a commit reached only through its second parent
- **THEN** landed answers unreadable, naming the commit and `Sluice-Judged-At`, and saying the revision is off the commit's first-parent line

#### Scenario: A revision the repository does not hold

- **WHEN** a landing commit's `Sluice-Judged-At` trailer names a revision the repository does not hold
- **THEN** landed answers unreadable, naming the commit and the revision

#### Scenario: Two revisions named

- **WHEN** a landing commit carries two `Sluice-Judged-At` trailers that name two revisions
- **THEN** landed answers unreadable, naming the commit and both revisions

### Requirement: No record that sluice keeps of the branch is read

The sluice landing SHALL list, fetch and read nothing under
`refs/sluice/state/` on the remote and no file of sluice's records of a
branch on the host, and its copy SHALL hold no ref of them: a copy under
`refs/timber/landing/sluice/state/` SHALL be deleted by the next read
that reaches the remote
(`timber-reads-each-landing-from-its-landing-commit-alone`).

#### Scenario: A landing commit no log names

- **WHEN** the remote's `refs/sluice/state/main` holds a log that names no landing, and a landing commit is on `main`'s first-parent line
- **THEN** landed answers the landing commit landed

#### Scenario: A log that names a landing the branch does not hold

- **WHEN** the remote's log for `main` records a landing done whose commit is not on `main`'s first-parent line
- **THEN** landed answers that commit not landed

#### Scenario: A copy of the state left by an earlier timber

- **WHEN** the host's copy holds `refs/timber/landing/sluice/state/main`, and landed or verdicts-of is answered from the remote
- **THEN** the copy holds no ref under `refs/timber/landing/sluice/state/`

### Requirement: The branch and the run records are read on the remote, and from the copy where it does not answer

With a remote bound, landed SHALL fetch the branch's head and
verdicts-of each signer's run records into the host's copy, which says
when each was fetched; where the remote does not answer, each SHALL
answer from the copy as from the remote, saying the oldest fetch time
the answer rests on, with git's words (77, 78, C.5). With no remote
bound, the repository's own branch and records are the landing, and
every answer says so.

#### Scenario: Landed and verdicts as last fetched

- **WHEN** landed and verdicts-of are answered for a landed revision from the remote, the remote is removed, and both are asked again
- **THEN** they answer the same, landed with the same judging revision and the same verdicts carried whole, from the copy, with a fetch time no earlier than the first answers and git's words unchanged

#### Scenario: A landing after the fetch

- **WHEN** sluice lands a revision after the host last fetched the branch, the remote is then removed, and landed is asked of the revision
- **THEN** it answers not landed from the copy, saying when the branch was fetched, never landed

#### Scenario: A branch on one host

- **WHEN** sluice keeps a branch's records in the host's own files and lands a revision on it, and no remote is bound
- **THEN** landed answers landed, read from the repository's own branch, with no sluice process running and no file of sluice's records read
