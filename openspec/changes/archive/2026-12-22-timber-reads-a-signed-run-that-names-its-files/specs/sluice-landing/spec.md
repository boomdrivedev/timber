# Spec Delta

## ADDED Requirements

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
