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
