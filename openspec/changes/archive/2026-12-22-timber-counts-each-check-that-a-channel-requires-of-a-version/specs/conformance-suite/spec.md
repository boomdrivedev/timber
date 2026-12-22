# Spec Delta

## ADDED Requirements

### Requirement: The landing's group holds the results at a revision

The landing's group SHALL hold every landing to answering checks-at with
an empty set at a revision where nothing is recorded, to unreadable where
it was never read and cannot be reached, and to its copy as last fetched
where it reads a remote. It SHALL hold a landing that records verdicts to
answering each result recorded at a revision by its own signer, and none
of the verdicts of the merge that landed it (58, 59, 78, 104).

#### Scenario: A landing that records verdicts

- **WHEN** the group runs over the fake landing and over sluice's landing
- **THEN** each result recorded at a landed revision is answered once, with its check, build identity, outcome and signer, and the merge's verdicts are not among them

#### Scenario: A landing that records none

- **WHEN** the group runs over the plain branch's landing
- **THEN** checks-at answers an empty set, and the recording scenario does not apply

### Requirement: The checks over the fakes judge a required check

The core's check group SHALL hold, over the fakes, that a required check
is met by a pass recorded after the publish, unmet by a pass beside a
failure, and kept by a move that counted it although a failure follows
(9, 43, 91).

#### Scenario: The group over the fakes

- **WHEN** the core's check group runs over the fakes
- **THEN** a channel moves on the later pass, is refused where a failure stands beside it, and an apply after a later failure still counts the version

### Requirement: The policy's moves over the fakes wait on a required check

The core's follow group SHALL hold, over the fakes, that an auto channel
bound to another and requiring a check waits on a publish, naming the
check with no refusal recorded, and moves to the newest version that
meets every check once its result is recorded.

#### Scenario: The group over the fakes

- **WHEN** the core's follow group runs over the fakes
- **THEN** `stable` waits as `beta` moves, then moves with no person's act once the pass is recorded and `timber follow` runs with no version
