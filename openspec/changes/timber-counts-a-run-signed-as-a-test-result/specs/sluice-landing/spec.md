# Spec Delta

## ADDED Requirements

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
