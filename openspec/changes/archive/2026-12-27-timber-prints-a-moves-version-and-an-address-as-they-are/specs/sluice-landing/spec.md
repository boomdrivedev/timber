# Spec Delta

## MODIFIED Requirements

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
