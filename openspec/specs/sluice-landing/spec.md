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

For a result its record marks replayed, which gives no outcome of its own,
verdicts-of SHALL answer every signed pass of the same check, key and system,
from the run that ran it, under whichever signer's ref it was found, each as
made and naming where it was found (C.5; sluice 108). Each SHALL carry the
signed replays that it answers. Which count is the policy's, never the
landing's (9, 104, core.7). A replay with no such pass SHALL give no verdict.

#### Scenario: A replay of an earlier landing's pass

- **WHEN** a revision's combination replays `app:test` under key K on `linux-x64`, and an earlier combination's record by `box` ran `app:test` under K on `linux-x64` and passed
- **THEN** verdicts-of answers a verdict of `app:test` on K by `box`, whose envelope is the earlier record's, naming where it was found, and which carries the replay's envelope as the replay that it answers

#### Scenario: A pass on another system does not stand in

- **WHEN** the only earlier pass under the replayed key was run on another system
- **THEN** verdicts-of answers no verdict for the replayed result

#### Scenario: A pass of another check does not stand in

- **WHEN** the only earlier pass under the replayed key and on its system is of another check
- **THEN** verdicts-of answers no verdict for the replayed result

### Requirement: Every envelope is carried whole

Each verdict SHALL carry the record it was found in whole, as sluice
wrote it: the envelope, every byte, its payload type, payload and every
signature with its signer, its key id and its material. Each verdict SHALL say
where it was found: the remote, the signer's ref and the record's path
(12, C.5, core.8). The landing SHALL verify no signature and sign
nothing.

#### Scenario: The envelope as sluice wrote it

- **WHEN** a verdict's envelope from a host's record is written back
- **THEN** its bytes are those of the record sluice wrote

#### Scenario: A pool's record kept whole

- **WHEN** a verdict's envelope from a pool's record is written back
- **THEN** its bytes are the record's, byte for byte, the verification material and the newline after the JSON among them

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

- **WHEN** sluice itself lands a revision of a scratch repository whose gate requires one moon task that declares an output and whose `[cache]` names a push, signing as `box`
- **THEN** landed answers landed, the landing names one signed result, of that task, whose digest is that of the `signed-result.json` which the run's push got, and that result reads as signed by `box`, with the task passed at moon's hash and the digest of its file

### Requirement: A run record is a Test Result in a DSSE envelope

A run record SHALL be an envelope in DSSE's own form, a host's and a pool's
alike, each signature naming the signer whose ref holds it under `signer`, and
a pool's carrying Sigstore's verification material, and the media type of its
form, under `material`. Its
payload SHALL be an in-toto statement of the type
`https://in-toto.io/attestation/test-result/v0.1`
(`every-record-a-signer-signs-is-a-kind-from-in-totos-catalogue`,
`a-run-record-is-an-in-toto-statement-in-a-dsse-envelope@bdfb16bfbf00`).

#### Scenario: A host's record and a pool's

- **WHEN** a host's record and a pool's hold one statement
- **THEN** both read to the same run

#### Scenario: A signature that names another signer

- **WHEN** a record in the ref of `box` has a signature whose `signer` is `forge`
- **THEN** it is unreadable, naming the record, `forge` and `box`

### Requirement: A run lists each check that ran and names its commit

`passedTests` and `failedTests` of a run's statement SHALL list each check that
ran by its subject's name. `configuration` SHALL hold the entry `combination`,
whose `digest.gitCommit` is the commit that the run is for, and the entry
`executor`, whose `annotations` say when the run ended.

#### Scenario: A run of two checks

- **WHEN** `test@linux-x64` is in `passedTests` and `lint@linux-x64` in `failedTests`
- **THEN** the run reads to a pass of `test` and a fail of `lint` for the commit of `combination`

### Requirement: A record that is no run is unreadable

A record that is no DSSE envelope, a Sigstore bundle among them, and one whose
statement is of another type, whose lists and subjects disagree, or whose
`configuration` lacks an entry SHALL each be unreadable, naming the remote,
the signer's ref and the record's path, and saying what is wrong with it and
what must stand there
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A Sigstore bundle

- **WHEN** a record is a bundle of `application/vnd.dev.sigstore.bundle.v0.3+json`
- **THEN** it is unreadable, naming the remote, the signer's ref and the record's path, and saying that the record is not a DSSE envelope

#### Scenario: A check with no outcome

- **WHEN** a subject is a check that neither list names and that is not marked replayed
- **THEN** the record is unreadable, naming the record and the check

#### Scenario: A replayed check with an outcome

- **WHEN** a subject marked replayed is in `passedTests`
- **THEN** the record is unreadable, naming the record and the check

#### Scenario: A statement of another kind

- **WHEN** a record's statement is of the type `https://slsa.dev/provenance/v1`
- **THEN** the record is unreadable, naming that type and `https://in-toto.io/attestation/test-result/v0.1`

#### Scenario: Checks on two systems

- **WHEN** a run's checks name `linux-x64` and `macos-arm64`
- **THEN** the record is unreadable, naming both and saying that they must name one

#### Scenario: A stray check in a list

- **WHEN** `passedTests` names a check that is no subject
- **THEN** the record is unreadable, naming `passedTests` and the check

### Requirement: A run is read strictly, and another tool's note is passed over

A run's `result` SHALL be `FAILED` where a check of it failed and `PASSED`
otherwise. Each object of its statement that timber reads SHALL be an object
and no list, and each member that timber reads SHALL stand once. A record that
breaks one of these SHALL be unreadable, naming the record. A member that
timber does not read, and an entry of `configuration` other than `combination`
and `executor`, SHALL be passed over in any shape.

#### Scenario: A run that warned

- **WHEN** a run's `result` is `WARNED`, and no check of it failed
- **THEN** the record is unreadable, naming `WARNED` and saying that it must be `PASSED`

#### Scenario: A list for a mark

- **WHEN** the subject of a check has `annotations` of `[true]`
- **THEN** the record is unreadable, and the check is not read as replayed

#### Scenario: Another tool's entry

- **WHEN** `configuration` holds a number, and an entry `runner` whose `annotations` are a list, beside `combination` and `executor`
- **THEN** the run reads as it does without them

### Requirement: Newest is the newest landing commit on each branch's line

The sluice landing SHALL answer newest with each branch the remote
holds, or the repository where no remote is bound, at the newest landing
commit on the first-parent line of the branch's head, as landed reads a
landing (77, C.5,
`timber-reads-each-landing-from-its-landing-commit-alone`). A branch
whose line holds no landing commit SHALL not be answered.

#### Scenario: A branch landed twice

- **WHEN** sluice lands two revisions on `main` one after the other, and newest is asked
- **THEN** it answers `main` at the second landing's commit

#### Scenario: A push outside sluice after a landing

- **WHEN** an owner pushes a commit of one parent onto `main` above its last landing commit, and newest is asked
- **THEN** it answers `main` at the landing commit below the push

#### Scenario: A bolt with no landing of its own

- **WHEN** `bolt/x` is cut from `main` at one of `main`'s landing commits, nothing has landed on it, and newest is asked
- **THEN** it answers `bolt/x` at that landing commit, since the commit is on the bolt's first-parent line

#### Scenario: A bolt deleted

- **WHEN** sluice landed on `bolt/x`, the remote no longer holds the branch, and newest is asked
- **THEN** newest does not answer `bolt/x`

### Requirement: Newest as last fetched holds every branch

Each answer of newest from the remote SHALL be kept whole in the host's
copy. Where the remote does not answer, newest SHALL answer every branch
of the copy's last whole answer, saying when it was fetched, with git's
words; and it SHALL be unreadable where the copy holds none, never an
answer that leaves a branch out unsaid (78, C.5).

#### Scenario: Newest from the copy

- **WHEN** newest was answered from the remote, the remote then does not answer, and newest is asked again
- **THEN** it answers the same branches at the same revisions, saying it was read from the copy with the time it was fetched and git's words

#### Scenario: Newest never answered

- **WHEN** only landed was ever answered from the remote, the remote then does not answer, and newest is asked
- **THEN** it is unreadable, with git's words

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

Checks-at SHALL carry a replayed result as the signed pass of the same check
that ran on the same key and system, with the replays that it answers, and
SHALL answer nothing for a replay with no such pass, as verdicts-of does.

#### Scenario: A replayed check

- **WHEN** `forge`'s record of a revision holds `cli:test-tools` replayed, and `box` recorded the pass that ran on that key and system for another combination
- **THEN** checks-at answers `box`'s pass with `box`'s envelope, carrying `forge`'s replay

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

- **WHEN** sluice lands a revision after the host last fetched the branch, by timber or by git, the remote is then removed, and landed is asked of the revision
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

The landing SHALL read a signed run whose checks made files: each file a
subject after its check's, by its name with the SHA-256 of its bytes
(`a-pass-names-the-digest-of-each-file-its-check-made@57ec1c98b5a8`). A run MAY
name none. It SHALL ask no word of the push of them, which comes after the run
is signed (`a-run-ends-with-the-push-of-its-cache-entries@f90f88c1f612`).

#### Scenario: A run that names a file

- **WHEN** a record holds a run whose `cli:build` passed and made one file, whose `cli:lint` passed, whose `cli:test` failed and whose `site:archive` was replayed
- **THEN** it reads, with those four results, that file and its digest on `cli:build`, and no outcome for `site:archive`

#### Scenario: A run with no file

- **WHEN** a record holds a run with no file's subject
- **THEN** it reads to its results alone

### Requirement: Each file is named by its check's key

A file's name SHALL be its result's key, alone or followed by `.` and an
ending, in ASCII letters, digits, `.`, `_` and `-`, and its digest 64
lowercase hex digits. A record whose run names a file in another form
SHALL be unreadable, naming the remote, the signer's ref, the record's
path, the check and the file
(`absent-refused-and-unreadable-are-three-answers@828b967a760f`).

#### Scenario: A file named for another check's key

- **WHEN** `cli:build`'s result names a file whose name starts with the key of `cli:lint`
- **THEN** the record is unreadable, naming `cli:build` and the file

#### Scenario: A name in another form

- **WHEN** a result names `<its key>/web.js`, `<its key>.`, `<its key>-web` or `<its key>.tar gz`
- **THEN** the record is unreadable, naming the check and the file

#### Scenario: A digest in another form

- **WHEN** a result gives a file a digest of 63 hex digits, or one with an uppercase digit
- **THEN** the record is unreadable, naming the check and the file

### Requirement: Only a check that ran and passed names files

A check that failed, or that its record marks replayed, SHALL have no
file, and a run SHALL name one file once
(`a-run-ends-with-the-push-of-its-cache-entries@ee8b1cb91132`, point 3).
A record that breaks either SHALL be unreadable, naming the record and
the file or the check.

#### Scenario: A failed check that names a file

- **WHEN** a run's `cli:test` failed and names a file under its key
- **THEN** the record is unreadable, naming `cli:test`

#### Scenario: A replayed check that names a file

- **WHEN** a run's `site:archive` was replayed and names a file under its key
- **THEN** the record is unreadable, naming `site:archive`

#### Scenario: One file named by two results

- **WHEN** two results of a run hold one key and both name `<key>.tar.gz`
- **THEN** the record is unreadable, naming the file

### Requirement: A run's subjects are its results and their files

A signed run's subjects SHALL be each check, named `<check>@<system>` with its
key as the digest, and after a check each file that it made, named as the file
is with the file's digest, in the byte order of the names. Every check of a run SHALL name one system. A
record with any other subjects SHALL be unreadable, naming the record.

#### Scenario: Two files of one check

- **WHEN** a check made two files, and their subjects follow its own
- **THEN** the record reads, with both files on that check

#### Scenario: Two files out of order

- **WHEN** a check's subjects name `<key>.tar.gz` and then `<key>.Zip`
- **THEN** the record is unreadable, naming both files and the order that they stand in

#### Scenario: A file before any check

- **WHEN** a statement's first subject is a file
- **THEN** the record is unreadable, saying that the file comes before any check

#### Scenario: One check twice

- **WHEN** two subjects have one check's name
- **THEN** the record is unreadable, naming it

### Requirement: Naming files changes no verdict and no publish

Verdicts-of SHALL answer for a run that names its files the verdicts that
it answers for the same run with no file, each carrying its own record's
envelope and the digests of its result's files. A publish
over such a landing, whose signer the policy lists for each check, SHALL
give the same version, taking the output of a run that names its files
by those digests, and of any other by its build identity.

#### Scenario: The same verdicts

- **WHEN** verdicts-of is answered from a host's record that names its files, from a pool's of the same run, and from the same run with no file
- **THEN** each answers the same check, build identity, outcome and signer for each verdict, and none for the replay with no pass that ran

#### Scenario: The same version

- **WHEN** a landed revision is published over each of those three landings, its output made by `cli:build`
- **THEN** each publish gives the same version, with the same index and the same artifact

#### Scenario: A file whose digest is not its entry's

- **WHEN** the run names for `cli:build`'s file a digest that the store's cache entry under that build identity does not have, and the store holds no entry at that digest
- **THEN** the publish is refused naming the output

### Requirement: A landing commit names a signed result in its line

The landing SHALL read each `Sluice-Signed-Result` trailer of a landing
commit, by git's trailer rules, as `<check>@<system> sha256:<64 lowercase
hex digits>`, split at the last `@`, and answer them in the commit's order. The one
value `none` SHALL be an empty set: no required check makes files. It SHALL
read no ref, no remote and no record of sluice's for them.

#### Scenario: Two systems of one check

- **WHEN** a landing commit has the line `cli:build@linux-x64 sha256:` with one hash and `cli:build@darwin-arm64 sha256:` with another
- **THEN** the landing answers two results of `cli:build`, each with its system and hash

#### Scenario: No check that makes files

- **WHEN** a landing commit has the line `Sluice-Signed-Result: none`
- **THEN** the landing answers that it names no result, and not that it says nothing of them

#### Scenario: No answer from the remote

- **WHEN** the remote does not answer, and the repository holds a landing commit with one line
- **THEN** the landing answers that result

### Requirement: Only the lines of the checks asked about are read

Asked about some checks, the landing SHALL read the
`Sluice-Signed-Result` lines of those checks alone. A line of another
check, in any form, SHALL be no part of the answer and SHALL stop nothing.
Where the commit has lines, and none of a check asked about, the landing
SHALL answer that, never that the commit names no result. A line is of the
check that its first word names, with or without a system.

#### Scenario: Another check's line in another form

- **WHEN** a landing commit has a line of `cli:build@linux-x64` with its hash and the line `site:build@linux-x64 sha256:c0ffee`, and is asked about `cli:build`
- **THEN** the landing answers the one result of `cli:build`

#### Scenario: No line of the check

- **WHEN** the same commit is asked about `web:docs`
- **THEN** the landing answers that it names results and none of `web:docs`

### Requirement: An entry before the last of its push says so

Where a landing commit's one line is `Sluice-Signed-Result: later-entry`,
the landing SHALL answer, whichever checks it is asked about, that a later
landing of the same push names the results. It SHALL name that landing
where the repository holds it: on the first-parent line of a branch, above
an unbroken row of landing commits that each say `later-entry`, the first
that says another value.

#### Scenario: Two entries before the last

- **WHEN** two landing commits in a row say `later-entry`, and the next names a result of `cli:build` or says `none`
- **THEN** the landing answers for each of the two that a later landing names the results, and names the third

#### Scenario: The last is not held

- **WHEN** the repository holds no landing commit above one that says `later-entry`, or holds one above it only by another parent than the first
- **THEN** the landing answers that a later landing names the results, and names none

### Requirement: A line in another form is unreadable

A landing commit with a `Sluice-Signed-Result` line in another form or two
lines of one check on one system, of a check asked about, or with `none` or
`later-entry` beside another line, SHALL be answered as one whose results
are unreadable, naming the commit and the line, never as one that names no
result, and apart from a repository that cannot be read
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A line that names no hash

- **WHEN** a landing commit's line is `cli:build@linux-x64`, `cli:build sha256:` and a hash, or has a hash of 63 digits or with an uppercase one
- **THEN** the answer is unreadable, naming the commit and that line

#### Scenario: One check twice

- **WHEN** two lines of a landing commit name `cli:build@linux-x64`
- **THEN** the answer is unreadable, naming the commit and `cli:build@linux-x64`

#### Scenario: None beside a result

- **WHEN** a landing commit has the line `none` or `later-entry`, and a line of `cli:build@linux-x64`
- **THEN** the answer is unreadable, naming the commit, whichever checks it is asked about

### Requirement: A landing with no line after one with a line is told apart

Where a landing commit has no `Sluice-Signed-Result` line, the landing
SHALL answer the newest landing commit before it, on its first-parent
line, that has one of any value, or that none has. Only landing commits
SHALL count.

#### Scenario: An older sluice lands

- **WHEN** a landing has a line, `none` or a result's, and the next landing has none
- **THEN** the landing answers for the second that it says nothing of its results, naming the first

#### Scenario: An owner's commit with a line

- **WHEN** a commit that is no landing commit carries a line, and the landing after it has none
- **THEN** the landing answers that no landing says anything of results

### Requirement: A stored result is read in sluice's one form

The landing SHALL read the bytes of a signed result as one DSSE envelope
over the in-toto statement of one run, and SHALL keep those bytes. It SHALL
answer each result that ran in it with the digests of the files that it
names, and leave out each that was replayed.

#### Scenario: A run that names a file

- **WHEN** a stored run's `cli:build` passed and names one file
- **THEN** the answer gives `cli:build` with its key, its pass, that file's digest and the run's system, and the envelope's digest is that of the bytes read

#### Scenario: A replayed result

- **WHEN** the run's `site:archive` was replayed
- **THEN** the answer has no `site:archive`

#### Scenario: A statement that is no run's

- **WHEN** the envelope holds a statement of another predicate type
- **THEN** the answer is unreadable, naming that type

### Requirement: The command that makes a result again is sluice's

The landing SHALL give the command as `sluice check <commit> --check
<check> --again`, with the commit's full id, and with `--branch <branch>`
unless the repository's copy of the remote names that branch its default
one. Where the repository does not know the default branch, the command
SHALL name the branch, which is right for any.

#### Scenario: The default branch

- **WHEN** `refs/remotes/origin/HEAD` names `main`, and the command is asked for `cli:build` at a landing of `main`
- **THEN** it is `sluice check <commit> --check cli:build --again`

#### Scenario: A bolt

- **WHEN** the command is asked for `cli:build` at a landing of `bolt/x`
- **THEN** it ends with `--again --branch bolt/x`

#### Scenario: A clone that names no default branch

- **WHEN** the repository has no `refs/remotes/origin/HEAD`, and the command is asked at a landing of `main`
- **THEN** it ends with `--again --branch main`

### Requirement: sluice's landing asks by sluice check

The sluice landing SHALL ask for checks by one run, in the repository, of
`sluice check` with the revision's whole commit, `--check` for each check,
`--branch` and `--json`, and SHALL never give `--wait`. A revision that the
repository does not hold SHALL be absent, with no run.

#### Scenario: Two checks

- **WHEN** `shop:load-test` and `shop:accessibility` are asked for at `4f1c9ae` of `main`
- **THEN** sluice runs once, as `sluice check <the whole commit> --check shop:load-test --check shop:accessibility --branch main --json`

#### Scenario: A revision not held

- **WHEN** a check is asked for at a revision that the repository does not hold
- **THEN** it is absent naming the revision, and sluice is not run

### Requirement: sluice's answer is read by its document

The sluice landing SHALL read each check's `state` and `why` from the
document that sluice printed, and SHALL pass over a key it does not know.
A document of another revision, one that lacks a check asked for, and a
state it does not know SHALL each be unreadable, naming it (58).

#### Scenario: Each state

- **WHEN** sluice prints its document for a check that passed, failed, runs or waits
- **THEN** the landing answers that state, with sluice's `why` for the one that failed and the one that waits

#### Scenario: A state added later

- **WHEN** a check's `state` is `paused`
- **THEN** the ask is unreadable naming the check and `paused`

#### Scenario: Another revision

- **WHEN** the document names another commit than the one asked
- **THEN** the ask is unreadable naming both

### Requirement: sluice's refusal is told from its failure

Where sluice exits 2 with an error document of the kind `refused`, the ask
SHALL be refused with that document's message. Any other exit but 0, and a
sluice that cannot be started, SHALL be unreadable with its words, a
sluice too old to have `sluice check` among them (58, 59).

#### Scenario: A name that no task has

- **WHEN** sluice exits 2 printing an error document of the kind `refused`, its message `no task of 4f1c9ae has shop:scan`
- **THEN** the ask is refused naming `shop:scan`, with that message

#### Scenario: An older sluice

- **WHEN** sluice exits 2 printing no document, and `error: unrecognized subcommand 'check'` on its standard error
- **THEN** the ask is unreadable with those words, and not refused

#### Scenario: No sluice

- **WHEN** no `sluice` is on `PATH`
- **THEN** the ask is unreadable naming `sluice`

### Requirement: sluice with no remote is asked for no check

With no remote bound, sluice signs no result, so none could count. The
sluice landing SHALL then refuse an ask, saying that it signs no result,
and SHALL not run sluice.

#### Scenario: No remote bound

- **WHEN** the landing is bound to sluice with no remote, and `shop:accessibility` is asked for
- **THEN** it is refused naming `shop:accessibility`, and sluice is not run

### Requirement: A record that cannot be read is named and is no verdict

A file under a signer's ref that is no record of sluice's form SHALL be none
of the verdicts. Verdicts-of and checks-at SHALL answer each one of the
revision's own beside the records that they can read, with the name of the
ref's signer and why, naming the remote, the ref and the path. One of another
commit SHALL be passed over, since only a pass is sought there. A command
SHALL print each, once, beside its answer and never within an answer in JSON.

#### Scenario: One under the tested commit

- **WHEN** a file that is no record is under the tested commit, in `forge`'s ref, beside a signed record
- **THEN** verdicts-of answers the signed record's verdicts, and beside them the file as `forge`'s and unreadable

#### Scenario: One under another commit

- **WHEN** a result was replayed, and a file that is no record is under another commit
- **THEN** verdicts-of answers the pass that ran and nothing unread, and the command names the file

### Requirement: A landing with no line and no verdict is an older sluice's

A sluice that signs results in timber's form writes a `Sluice-Signed-Result`
line on each landing commit, `none` among them. Where a landing commit has no
such line and verdicts-of finds no verdict, it SHALL say beside the empty
answer that an older sluice made the landing, naming it and the sluice that
timber needs. It SHALL say so of no other commit.

#### Scenario: No line and no verdict

- **WHEN** a landing commit has no `Sluice-Signed-Result` line, and no record of its combination can be read
- **THEN** verdicts-of answers no verdict, and that timber needs a sluice later than 0.150.1

#### Scenario: A landing that says none

- **WHEN** a landing commit says `none`, or has no line and a signed record that can be read, or an owner pushed the commit
- **THEN** verdicts-of says nothing of an older sluice

### Requirement: A signer's ref that points at no commit is a record that cannot be read

A signer's ref that points at a file, a folder or a tag of one holds no commit
of records. Verdicts-of and checks-at SHALL answer it as a record of that
signer's that cannot be read, found under no revision, naming the remote and
the ref, and SHALL answer every other signer's records. A file that is no
record SHALL be answered as found under the revision asked for. A ref that
points at a tag of a commit SHALL be read as that commit's.

#### Scenario: A ref that names a file

- **WHEN** the ref of `forge` points at a file, or at a tag of one, and `box`'s holds a signed record of the tested commit
- **THEN** verdicts-of answers `box`'s verdicts, and beside them `forge`'s ref as unreadable and found under no revision

#### Scenario: A file under the tested commit

- **WHEN** a file that is no record is under the tested commit, in `forge`'s ref
- **THEN** verdicts-of answers it as unreadable and found under the revision asked for

### Requirement: A signed result is known by the digest of its bytes as sluice wrote it

A signed result SHALL be told as the one that a landing commit names only by
the SHA-256 of the whole bytes of its envelope as sluice wrote them, the
signature included. The digest SHALL come out the same from a provenance that
carries the result.

#### Scenario: A host's result and a pool's

- **WHEN** a host's record and a pool's are each read, carried in a provenance and read back
- **THEN** the digest of each is that of the bytes that sluice wrote

#### Scenario: Another signature over the same statement

- **WHEN** the same statement is signed by another key
- **THEN** its digest is another, and the commit's digest does not name it

### Requirement: A recent landing is read from every branch and tag

The landing SHALL answer the recent landings from the commits that any
branch or tag of the remote reaches, or of the repository's own where no
remote is bound, by every parent and not the first alone. A landing's date
SHALL be its commit's committer date. A tag that names no commit SHALL be
passed over. The branch asked about landed those on its head's first-parent
line.

#### Scenario: A landed bolt whose branch is gone

- **WHEN** `bolt/x` landed work, then landed on `main`, and its branch was deleted
- **THEN** the landing of the work on `bolt/x` is answered beside `main`'s

#### Scenario: A landing that only a tag reaches

- **WHEN** a branch is deleted whose last landing a tag names
- **THEN** that landing is answered

#### Scenario: An older commit in between

- **WHEN** a landing after the moment lies below a commit that is dated before it
- **THEN** the landing is answered

#### Scenario: A landing that nothing reaches

- **WHEN** `bolt/y` is deleted, and no branch and no tag reaches its landing
- **THEN** it is not answered

### Requirement: Each line of a landing is read on its own

A `Sluice-Signed-Result` line that cannot be read SHALL be answered as it is
written, and each other line of its commit SHALL name its result. The line is
plainly broken where it is empty, where it is `none` or `later-entry` beside
another line, where it is a `<check>@<system>` with no hash, and where it is a
name and a `sha256:` hash of which one is not whole. Any other SHALL be
answered as in a form that is not known.

#### Scenario: A line in another form

- **WHEN** a landing on `bolt/x` has the line `another` and one that names a result
- **THEN** the landing is answered with the one result, and with the line `another` in a form that is not known

#### Scenario: A hash that is cut short

- **WHEN** a landing has the line `cli:build@linux-x64 sha256:c0ffee`
- **THEN** the line is answered as plainly broken

#### Scenario: Another hash

- **WHEN** a landing has a line that names a result by a `sha512:` hash
- **THEN** the line is answered as in a form that is not known

#### Scenario: What a newest landing says

- **WHEN** the landing is asked what a commit with both lines says of its results
- **THEN** it answers that a line cannot be read, naming it, with the one result beside it

### Requirement: A shallow or a partial clone has no answer for the recent landings

Asked for the recent landings, the landing SHALL refuse in a shallow clone
and in a partial one, saying which it is and to fetch the whole history.

#### Scenario: A shallow clone

- **WHEN** the clone was made with a depth of one
- **THEN** the answer is refused, saying that the clone is shallow

#### Scenario: A partial clone

- **WHEN** the clone was made with the filter `blob:none`
- **THEN** the answer is refused, saying that the clone is partial

### Requirement: Every branch of the remote is there before the answer

With a remote bound, the landing SHALL bring each branch and tag that the
remote lists into the clone before it answers the recent landings, and be
unreadable where one cannot be brought. With none bound, it SHALL list the
branches of each remote that the repository has, and refuse where its own
branch of that name is missing or does not hold the remote's head, naming
the branch and the remote.

#### Scenario: A clone of one branch, its remote bound

- **WHEN** the clone was made of `main` alone, the landing binds its remote, and `bolt/x` there names a result
- **THEN** the landing of `bolt/x` is answered

#### Scenario: A clone of one branch, no remote bound

- **WHEN** the clone was made of `main` alone, and the landing binds no remote
- **THEN** the answer is refused naming `bolt/x` and the remote

#### Scenario: A branch that is behind

- **WHEN** the landing binds no remote, and the remote's `bolt/x` has a commit that the repository's own `bolt/x` does not hold
- **THEN** the answer is refused naming `bolt/x` and the remote

#### Scenario: A repository with no remote

- **WHEN** the repository has no remote
- **THEN** its own branches and tags are read
