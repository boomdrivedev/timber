# Spec Delta

## ADDED Requirements

### Requirement: A computer's pass gives the digests of the files a publish takes

A publish SHALL take an output's cache entry by the digests of the files
that a passing result names, where a key that the judging revision's policy
lists for that check signed the result in the merge queue's signing name, as
it does for a workflow signer's.

#### Scenario: Files that a computer pushed

- **WHEN** `studio` is listed by its key for `cli:dist`, its signed pass names a file that its run pushed, and the store holds the entry under the build identity and that digest
- **THEN** the publish offers the version from that entry, and builds nothing

#### Scenario: A signer that the landing itself adds

- **WHEN** the landing adds `[signers.studio]`, and the judging revision lists no `studio`
- **THEN** the digests that `studio`'s pass names are not taken

### Requirement: A publish refused for an entry names the pass that did not count

Where an output's cache entry is not found, and a pass of its build names
files and does not count, the refusal SHALL also name the signer it was
recorded under, what the policy at the judging revision lacks, and the line
of `[signers]` that would name it.

#### Scenario: A pass by a key not listed

- **WHEN** the store holds the entry only under the digest that `studio`'s pass of `cli:dist` names, and no entry of the policy lists `studio`'s key
- **THEN** the publish is refused naming the output and its build identity, and its words name `studio` and give its `[signers.studio]` lines

#### Scenario: Every pass counts

- **WHEN** the pass that names the files counts, and the store holds no entry at their digests
- **THEN** the refusal names the output and its build identity alone, as before

### Requirement: Only a result that counts chooses the build a publish takes

Where the policy at the judging revision lists a signer of results, a
publish SHALL take each output's build identity from the first pass of its
task that counts by that policy. Where passes are recorded and none counts,
it SHALL be refused, naming the output, the task and why each does not count,
with nothing offered. A policy that lists no signer of results SHALL publish
as it would without this requirement
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: Two passes of one task

- **WHEN** a pass of `cli:dist` that counts by no signer of the policy is recorded before one by `studio`, which counts
- **THEN** the publish takes the build that `studio`'s pass names

#### Scenario: No pass counts

- **WHEN** no pass of `cli:dist` counts by the policy at the judging revision
- **THEN** the publish is refused naming the output, `cli:dist`, the revision and why, and offers nothing

#### Scenario: No signer of results is listed

- **WHEN** the policy lists no signer that may claim a verdict
- **THEN** the publish takes the first pass of each output's task

### Requirement: A provenance carries an earlier pass only by a listed signer's replay

A provenance SHALL carry a pass of another commit only where a signer that
the policy at the judging revision lets claim a verdict of its check signed a
replay that answers with it
(`a-replay-counts-only-through-a-trusted-pass-for-its-key`). A policy that
lists no signer of results SHALL let none be carried. Every other verdict of
the build SHALL be carried, counted or not.

#### Scenario: A replay by no listed signer

- **WHEN** `mini` passed `cli:dist` for another commit, and only a key that the policy does not list signed the replay
- **THEN** the provenance carries no pass of `mini`'s, and carries every verdict of the build that the landing's own runs recorded

#### Scenario: A replay by a listed signer

- **WHEN** `studio`, listed for `cli:dist`, signed the replay
- **THEN** the provenance carries `mini`'s pass byte for byte

#### Scenario: A landing that lists the first signers of results

- **WHEN** the policy at the judging revision lists no signer of results, the landing lists `studio` and `mini`, and `studio` signed the replay
- **THEN** the version is published, and its provenance carries no pass of `mini`'s for another commit

### Requirement: Only a pass of the output's own task chooses its files

A publish SHALL take an output's build identity and the digests of its files
only from passes of the task that makes it, whatever other check passed on that
build and whichever is recorded first
(`a-pass-names-the-digest-of-each-file-its-check-made`). Where two tasks'
passes give one build other files, it SHALL be refused. A sync, which is told
of no output, SHALL take no files of a build that counted passes of two checks
name.

#### Scenario: Another check's pass on the same build

- **WHEN** `mini`, listed for `cli:test` alone, passed it on the archive's build and names a file, and `studio`, listed for `cli:dist`, names another
- **THEN** the publish takes the file that `studio`'s pass names, whichever is recorded first

#### Scenario: A sync of a build that two checks name

- **WHEN** a sync finds counted passes of `cli:test` and `cli:dist` on one build, and they name files
- **THEN** that entry is refused naming both checks, and every other entry is rendered

### Requirement: A listed signer's record that cannot be read stops the publish

Where a record of the tested commit cannot be read, and is in the ref of a
signer that the policy lists for results, a publish and a sync SHALL answer
unreadable naming it, since it could be a failure
(`absent-refused-and-unreadable-are-three-answers`). In any other ref it SHALL
stop nothing.

#### Scenario: In a listed signer's ref

- **WHEN** the policy lists `studio` for a verdict, and a file in its ref under the tested commit is no record
- **THEN** the publish answers unreadable naming the file, and offers nothing

#### Scenario: In another ref

- **WHEN** the file is in the ref of a name that the policy does not list for a verdict
- **THEN** the version is published

## MODIFIED Requirements

### Requirement: The landing's verdicts are carried as made

A provenance claim SHALL carry each verdict of the landing that names the
artifact's build identity, but an earlier pass that no listed signer
replayed. Each envelope SHALL be byte for byte as the landing recorded it,
with every signature and key id it holds. The claim SHALL say where it was
found: the landing, the revision it was asked for, and where the landing says
it found the verdict. timber SHALL never re-sign another party's verdict as
its own (12, core.8, C.5).

#### Scenario: A verdict carried byte for byte

- **WHEN** a version is published from a revision the landing recorded two verdicts for, both naming the build identity of one output
- **THEN** that output's provenance claim carries both verdicts' envelopes byte for byte with the landing named as where they were found, and no envelope the store holds is signed by the host over a verdict's payload

#### Scenario: Where the landing found it

- **WHEN** the landing answers a verdict found in an earlier run's record
- **THEN** the provenance claim that carries it names that record as the landing named it
