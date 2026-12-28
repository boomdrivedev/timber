# Spec Delta

## MODIFIED Requirements

### Requirement: A required claim names the artifacts it is asked of

Each claim the policy's answer requires, for every audience, SHALL name
the artifacts it is asked of: every artifact a version names; a built
artifact alone, leaving a rendered artifact unasked (82, 134); or, for a
required check, none, being asked of the version once. The core reads it
from the policy and decides none of it (core.7). Its machine-readable
form SHALL read a required claim naming none as asked of every artifact,
and write one so asked as it wrote it before (57).

#### Scenario: A required claim written and read back

- **WHEN** a claim required of built artifacts alone, and one required of every artifact, are written in their machine-readable form and read back
- **THEN** each is the same value, the first naming built artifacts and the second naming nothing of the artifacts it is asked of

#### Scenario: A layout-policy claim written before

- **WHEN** a layout-policy claim's body whose required claims name nothing of the artifacts they are asked of is read
- **THEN** each required claim reads as asked of every artifact

#### Scenario: A required check written and read back

- **WHEN** a required check of `cli:test-tools` from `forge` is written in its machine-readable form and read back
- **THEN** it is the same value, of the kind `check`, naming that it is asked of the version

## ADDED Requirements

### Requirement: The landing answers the results recorded at a revision

The landing SHALL answer checks-at with every signed result recorded at a
revision itself, each naming its check, its build identity, its outcome
and its signer, with its signed envelope as recorded and where the
landing found it, and SHALL say how it read them, as verdicts-of does
(12, 78). A result that the merge that landed the revision made at another
combination SHALL not be among them, and checks-at SHALL change no answer
of verdicts-of.

#### Scenario: No result at the revision

- **WHEN** checks-at is asked of a revision at which nothing is recorded
- **THEN** it answers an empty set, which is not absent and not unreadable

#### Scenario: A merge's verdict and a later result

- **WHEN** the merge that landed a revision recorded a pass of `lint` at another combination, and a pass of `cli:test-tools` was then recorded at the revision
- **THEN** verdicts-of answers the pass of `lint` alone, and checks-at the pass of `cli:test-tools` alone

### Requirement: Check is a kind a channel requires and no claim is of

The kinds SHALL hold `check`, the kind of a required claim that a signed
result at a version's revision meets. No predicate type SHALL read as a
claim of it, and timber SHALL sign none
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

#### Scenario: A predicate read

- **WHEN** each predicate type that the public catalogue names is read into its kind
- **THEN** none answers `check`

### Requirement: A refusal for checks names each one not met

The refusal of a version that does not meet every required check SHALL
name the channel, its component, the version, its revision and each check
not met, in the policy's order, with the signers that count for it and
whether it is missing or failed, a failed one naming who failed it and a
missing one an expired signer that passed it, where there is one. Its
machine-readable form SHALL read back the same (57, 58).

#### Scenario: A refusal read back

- **WHEN** a refusal naming `cli:test-e2e` missing and `cli:test-perf` failed by `forge` is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming both checks in that order

### Requirement: A wait for checks names each one not met

Where the version a channel waits for does not meet every required check,
the wait SHALL name each check not met as a refusal for checks names it,
beside the first requirement wanted. A wait for anything else SHALL be
written as before (57).

#### Scenario: A wait read back

- **WHEN** an answer that `stable` waits for `1.4.3` naming `cli:test-tools` missing and `cli:test-e2e` missing is written in its machine-readable form and read back
- **THEN** it is the same answer, naming both checks

#### Scenario: A soak's wait

- **WHEN** an answer that `stable` waits on a soak alone is written in its machine-readable form
- **THEN** it names no check
