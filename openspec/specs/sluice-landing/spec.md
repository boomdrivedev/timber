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

### Requirement: Refs that change while they are read are read as listed

Where the ref of the branch or of a signer's run records changes or goes
on the remote between the landing's listing of it and its fetch, the
landing SHALL answer it as it was listed, and its copy SHALL hold what
was listed. Where the remote does not give an object that
it listed, the landing SHALL list and fetch again, three times at most,
and SHALL then answer as where the remote does not answer
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A bolt's branch deleted while it is read

- **WHEN** the remote's branch is deleted after the landing listed it and before it fetches, and landed is asked of a landing commit it held
- **THEN** it answers landed with its judging revision, read from the landing itself, and the next read answers not landed

#### Scenario: Run records that change while they are read

- **WHEN** a signer's records are added to, replaced by an unrelated commit or deleted after the landing listed them and before it fetches, and verdicts-of is asked
- **THEN** it answers the verdicts of the records it listed, read from the landing itself

### Requirement: A signed run that names its files is read

The landing SHALL read a signed run whose results name in `files` the
files that their checks made, each by its name with the SHA-256 of its
bytes, and which says in `pushed` whether the run pushed them, in either
of sluice's forms
(`a-pass-names-the-digest-of-each-file-its-check-made@57ec1c98b5a8`). A
run with neither SHALL read as it does without this requirement.

#### Scenario: A host's run that names a file

- **WHEN** a record is sluice's example, an envelope over a run whose `cli:build` passed and names one file, whose `cli:lint` passed, whose `cli:test` failed, whose `site:archive` was replayed, and whose `pushed` is true
- **THEN** it reads, with those four results, that file and its digest on `cli:build`, and `pushed` true

#### Scenario: A pool's run that names a file

- **WHEN** a record is a Sigstore bundle whose `dsseEnvelope` is that example
- **THEN** it reads to the same run as the bare envelope, and its signature carries the bundle whole

#### Scenario: A run with neither

- **WHEN** a record holds a run with no `files` and no `pushed`
- **THEN** it reads to the same results, and is refused on the same subjects, as before

### Requirement: Each file is named by its check's key

A file's name SHALL be its result's key, alone or followed by `.` and an
ending, in ASCII letters, digits, `.`, `_` and `-`, and its digest 64
lowercase hex digits. A record whose run names a file in another form
SHALL be unreadable, naming the remote, the signer's ref, the record's
path, the check and the file
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A file named for another check's key

- **WHEN** `cli:build`'s result names a file whose name starts with the key of `cli:lint`, and the subjects agree
- **THEN** the record is unreadable, naming `cli:build` and the file

#### Scenario: A name in another form

- **WHEN** a result names `<its key>/web.js`, `<its key>.`, `<its key>-web` or `<its key>.tar gz`, and the subjects agree
- **THEN** the record is unreadable, naming the check and the file

#### Scenario: A digest in another form

- **WHEN** a result gives a file a digest of 63 hex digits, or one with an uppercase digit, and the subjects agree
- **THEN** the record is unreadable, naming the check and the file

### Requirement: Only a check that ran and passed names files

A result that failed, or that its record marks replayed, SHALL name no
file, and a run SHALL name one file once
(`a-run-ends-with-the-push-of-its-cache-entries@ee8b1cb91132`, point 3).
A record that breaks either SHALL be unreadable, naming the record and
the file or the check.

#### Scenario: A failed check that names a file

- **WHEN** a run's `cli:test` failed and names a file under its key, and the subjects agree
- **THEN** the record is unreadable, naming `cli:test`

#### Scenario: A replayed check that names a file

- **WHEN** a run's `site:archive` was replayed and names a file under its key, and the subjects agree
- **THEN** the record is unreadable, naming `site:archive`

#### Scenario: One file named by two results

- **WHEN** two results of a run hold one key and both name `<key>.tar.gz`, and the subjects agree
- **THEN** the record is unreadable, naming the file

### Requirement: A run says whether it pushed its files

A run in which a result names a file SHALL say in `pushed` whether it
pushed them, true or false, and a run whose results name none SHALL have
no `pushed`
(`a-run-ends-with-the-push-of-its-cache-entries@ee8b1cb91132`, point 4).
A record that breaks either SHALL be unreadable, naming the record and
saying which.

#### Scenario: Files with no word of the push

- **WHEN** a run names a file and has no `pushed`
- **THEN** the record is unreadable, saying that the run names files and does not say whether it pushed them

#### Scenario: A push of no file

- **WHEN** a run names no file and has `pushed`, true or false
- **THEN** the record is unreadable, saying that the run names no file and says whether it pushed them

### Requirement: A run's subjects are its results and their files

A signed run's subjects SHALL be, for each result in order, its check's
and then one for each file it names, in the byte order of the names, each
named as the file is and holding the file's digest. A record with any
other subjects SHALL be unreadable, naming the record.

#### Scenario: Two files of one check

- **WHEN** a result names two files, and their subjects follow its check's in the byte order of their names
- **THEN** the record reads

#### Scenario: Subjects that say other than the results

- **WHEN** a statement has a subject that no result names, a file's subject with another digest, no subject for a named file, a file's subject before its check's, or two files' subjects out of the byte order of their names
- **THEN** the record is unreadable, saying that the statement's subjects are not its results and their files

### Requirement: Naming files changes no verdict and no publish

Verdicts-of SHALL answer for a run that names its files the verdicts that
it answers for the same run with no `files` and no `pushed`, whatever
`pushed` says, each carrying its own record's envelope. A publish over
such a landing SHALL give the same version, taking each output by its
build identity and requiring no digest.

#### Scenario: The same verdicts

- **WHEN** verdicts-of is answered from sluice's example, from its bundle, from the same run with `pushed` false, and from the same run with no `files` and no `pushed`
- **THEN** each answers the same check, build identity, outcome and signer for each verdict, and none for the replay with no pass that ran

#### Scenario: The same version

- **WHEN** a landed revision is published over each of those four landings, its output made by `cli:build`
- **THEN** each publish gives the same version, with the same index and the same artifact

#### Scenario: A file whose digest is not its entry's

- **WHEN** the run names for `cli:build`'s file a digest that the store's cache entry under that build identity does not have
- **THEN** the publish gives the same version as over the run that names no file

### Requirement: A run signed as a Test Result is read

The landing SHALL read a run record whose statement is in-toto's Test
Result, `https://in-toto.io/attestation/test-result/v0.1`, beside
sluice's own form, `https://agentplot.github.io/sluice/run/v1`, each from
a host's envelope and from a pool's bundle
(`every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue@f002c5157e5b`).
A field or an annotation that no requirement here names SHALL be passed
over.

#### Scenario: One run in the two forms

- **WHEN** a run whose `cli:build` passed and made one file, whose `cli:lint` passed, whose `cli:test` failed and whose `site:archive` was replayed is read from a Test Result and from sluice's own form
- **THEN** both give the same combination, system, checks, keys, outcomes, replay, file and word of the push

#### Scenario: A Test Result in a pool's bundle

- **WHEN** a record is a Sigstore bundle whose `dsseEnvelope` holds that Test Result
- **THEN** it reads to the same run as the bare envelope, and written back it is the bundle, byte for byte

#### Scenario: A field that timber does not read

- **WHEN** the Test Result has a `url`, and its executor has an annotation of another name
- **THEN** it reads as it does without them

### Requirement: A record of another type is unreadable

A run record whose statement is of any type but those two SHALL be
unreadable, naming the remote, the signer's ref, the record's path, the
type that it holds and the two that timber reads
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A later version of the Test Result

- **WHEN** a record's statement is of the type `https://in-toto.io/attestation/test-result/v0.2`
- **THEN** it is unreadable, naming the record, that type, and both types that timber reads

### Requirement: A Test Result names one combination and one executor

A Test Result's `configuration` SHALL hold one entry named `combination`,
whose `gitCommit` digest is the commit that the run tested, and one named
`executor`. A record with none or two of either, or whose combination has
no `gitCommit`, SHALL be unreadable, naming the record and what is
missing or doubled. Any other entry SHALL be passed over.

#### Scenario: No combination

- **WHEN** a Test Result's `configuration` has no entry named `combination`
- **THEN** the record is unreadable, saying that it holds 0 entries named `combination` and must hold one

#### Scenario: A combination by another digest

- **WHEN** the entry named `combination` has a `sha256` digest and no `gitCommit`
- **THEN** the record is unreadable, saying that the combination needs its commit as `gitCommit`

#### Scenario: Another combination

- **WHEN** the record lies under a landing's combination and its Test Result names another commit
- **THEN** it gives no verdict of that landing

### Requirement: A Test Result gives each member once

A Test Result in which a member that timber reads stands twice SHALL be
unreadable, naming the record and the member. This holds in the statement,
a subject, its digest and its annotations, in the predicate, and in an
entry `combination` or `executor`, its digest and its annotations. An entry
of `configuration` that gives its name twice SHALL be unreadable too. What
timber passes over MAY stand twice.

#### Scenario: A replay marked true and false

- **WHEN** a subject's `annotations` hold `replayed` true and then `replayed` false
- **THEN** the record is unreadable, naming `replayed`

#### Scenario: Two lists of failed checks

- **WHEN** the predicate gives `failedTests` with `cli:lint@linux-x64`, and then `failedTests` again
- **THEN** the record is unreadable, naming `failedTests`

#### Scenario: Two commits of one combination

- **WHEN** the digest of `combination` gives `gitCommit` twice
- **THEN** the record is unreadable, naming `gitCommit`

### Requirement: Each member of a Test Result has its own shape

Each member of a Test Result that timber reads SHALL have its own shape
where it stands. The `annotations` of a subject and of the `executor` SHALL
be an object, and `replayed` and `pushed` SHALL be true or false. A list in
the place of an object, and a null in the place of any of them, SHALL make
the record unreadable, naming the record. What timber does not read SHALL be
passed over whatever its shape, an entry of `configuration` of another name
among it.

#### Scenario: Annotations that are a list

- **WHEN** a subject's `annotations` are the list `[true]`
- **THEN** the record is unreadable, saying that an object must stand there

#### Scenario: A mark that is null

- **WHEN** the subject `site:archive@linux-x64` has `replayed` null
- **THEN** the record is unreadable, naming that subject and saying that `replayed` must be true or false

#### Scenario: An entry of another name

- **WHEN** `configuration` also holds an entry named `runner` whose `digest` is a number and whose `annotations` are a list
- **THEN** the record reads as it does without that entry

### Requirement: Each check of a Test Result is a subject on one system

Each check of a Test Result SHALL be a subject named `<check>@<system>`,
the system after the last `@`, with the check's key as its `sha256`
digest. The system SHALL be the same for each, and may be empty where the
repository names none. A record with no such subject, with two of one
name, or with checks on two systems SHALL be unreadable, naming the
record and the subject.

#### Scenario: A run on no named system

- **WHEN** a Test Result's subjects are `cli:lint@` and `cli:test@`
- **THEN** it reads as the checks `cli:lint` and `cli:test` on the system with the empty name, as sluice's own form with an empty `system` does

#### Scenario: Two systems in one record

- **WHEN** a Test Result's subjects are `cli:lint@linux-x64` and `cli:test@macos-arm64`
- **THEN** the record is unreadable, naming both systems

#### Scenario: One check twice

- **WHEN** two subjects of a Test Result are named `cli:test@linux-x64`
- **THEN** the record is unreadable, naming that subject

### Requirement: Each check of a Test Result passed, failed or was replayed

Each check's subject SHALL be named once in `passedTests` or in
`failedTests`, or SHALL have the annotation `replayed` true and be named
in neither
(`an-outcome-is-observed-and-a-replay-says-it-is-one@705e6c316287`). A
record that breaks this, or that lists a name that is no check's subject,
SHALL be unreadable, naming the record, the check and the list.

#### Scenario: A check with no outcome

- **WHEN** `cli:lint@linux-x64` is a subject with no `replayed`, and neither list names it
- **THEN** the record is unreadable, naming `cli:lint@linux-x64`

#### Scenario: A replay listed as passed

- **WHEN** the subject `site:archive@linux-x64` has `replayed` true and `passedTests` names it
- **THEN** the record is unreadable, naming that check and `passedTests`

#### Scenario: A check in both lists

- **WHEN** `passedTests` and `failedTests` both name `cli:test@linux-x64`
- **THEN** the record is unreadable, naming that check

#### Scenario: A name that is no subject

- **WHEN** `passedTests` names `cli:docs@linux-x64`, which is no subject
- **THEN** the record is unreadable, naming `cli:docs@linux-x64` and `passedTests`

### Requirement: A Test Result's result agrees with its lists

A Test Result's `result` SHALL be `FAILED` where `failedTests` names a
check, and `PASSED` where it names none, a run of replays alone among
them. A check only passes or fails, so a `result` of `WARNED` and a name
in `warnedTests` SHALL each make the record unreadable. The refusal SHALL
name the record and the field that disagrees.

#### Scenario: Passed with a failed check

- **WHEN** `result` is `PASSED` and `failedTests` names `cli:test@linux-x64`
- **THEN** the record is unreadable, saying that `result` must be `FAILED`

#### Scenario: A check that only warned

- **WHEN** `warnedTests` names `cli:lint@linux-x64`
- **THEN** the record is unreadable, naming that check and `warnedTests`

#### Scenario: Replays alone

- **WHEN** each check of a Test Result was replayed, both lists are empty and `result` is `PASSED`
- **THEN** the record reads

### Requirement: A Test Result's files are held to the same rules

A subject of a Test Result whose name holds no `@` SHALL be a file of the
check before it, held to what this specification says of a file's name,
digest, check and place among the subjects. Whether the run pushed them
SHALL be the annotation `pushed` of the `executor`, true or false, there
only where a file is named. A record that breaks any of these SHALL be
unreadable, naming the record and the file or the check.

#### Scenario: A file before any check

- **WHEN** a Test Result's first subject is a file's
- **THEN** the record is unreadable, naming that file

#### Scenario: A file of a check that did not pass

- **WHEN** a file follows `cli:test@linux-x64`, which `failedTests` names
- **THEN** the record is unreadable, naming `cli:test` and the file

#### Scenario: A file named twice

- **WHEN** two subjects after `cli:build@linux-x64` are the same file's
- **THEN** the record is unreadable, naming `cli:build` and that file

#### Scenario: Files out of order

- **WHEN** two files of `cli:build@linux-x64` are not in the byte order of their names
- **THEN** the record is unreadable, naming `cli:build` and both files

#### Scenario: Files with no word of the push

- **WHEN** a Test Result names a file and its executor has no `pushed`
- **THEN** the record is unreadable, saying that the run names files and does not say whether it pushed them

### Requirement: The form of a run changes no verdict and no publish

Verdicts-of SHALL answer for a Test Result the verdicts that it answers
for the same run in sluice's own form, each carrying its own record
whole. A replay in either form SHALL be carried as each pass on the same
key and system in either form. A publish over the one landing SHALL give
the version that it gives over the other.

#### Scenario: The same version

- **WHEN** a landed revision is published over the example in sluice's own form and over the same run as a Test Result
- **THEN** both give the same version, with the same index and the same artifact

#### Scenario: A new replay on an old pass

- **WHEN** a Test Result replays `app:test` under key K on `linux-x64`, and an earlier record in sluice's own form passed it under K on `linux-x64`
- **THEN** verdicts-of answers that pass, carrying the earlier record's envelope

#### Scenario: An old replay on a new pass

- **WHEN** a record in sluice's own form replays `app:test` under key K on `linux-x64`, and a Test Result passed it under K on `linux-x64`
- **THEN** verdicts-of answers that pass, carrying the Test Result's envelope
