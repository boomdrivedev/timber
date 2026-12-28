# Spec Delta

## MODIFIED Requirements

### Requirement: A refusal with no pass that counts names each record that cannot be read

Where the policy lists a signer of results and no pass of an output's task
counts, a publish SHALL be refused, and the refusal SHALL name each record
that the landing answers it could not read, since one of them could be that pass
(`absent-refused-and-unreadable-are-three-answers`). A landing with such a
record under its tested commit and no verdict SHALL be refused so too, and
nothing built in its place.

#### Scenario: Beside a failure

- **WHEN** the one verdict of the archive's task failed, and a file under the tested commit is no record
- **THEN** the publish is refused naming the failed build and the file, and offers nothing

#### Scenario: Beside nothing

- **WHEN** a file that is no record is all that the tested commit has
- **THEN** the publish is refused naming the file, and the build is asked for nothing

#### Scenario: A file and a stray ref

- **WHEN** a file that is no record is all that the tested commit has, and a signer's ref points at no commit
- **THEN** the publish is refused naming both, and the build is asked for nothing

## ADDED Requirements

### Requirement: A ref that points at no commit stops no build

Where the landing has no verdict, and each record that it could not read was
found under no revision, as a signer's ref that points at no commit is, a
publish SHALL build the outputs as it does for a landing with no result, and
the command SHALL name each such ref. The ref says nothing of the tested
commit, so it is no record of the landing's.

#### Scenario: A stray ref beside no result

- **WHEN** the policy lists `studio` for results, the landing has no result, and the ref of `studio`, or of any other name, points at no commit
- **THEN** the build is asked to ensure each output, the version is published with no verdict carried, and the command names the ref

#### Scenario: A stray ref beside a pass that does not count

- **WHEN** the one pass of the archive's task is by a signer that the policy does not list, and another ref points at no commit
- **THEN** the publish is refused, naming why the pass does not count and the ref
