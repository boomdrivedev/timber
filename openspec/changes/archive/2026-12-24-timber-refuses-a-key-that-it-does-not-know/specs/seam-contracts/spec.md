# Spec Delta

## ADDED Requirements

### Requirement: The policy answers for an older revision

The policy SHALL give every answer that it gives of a revision also as one
of an older revision, which leaves out each key that the policy does not
know. Asked in the plain way, it SHALL answer unreadable where the revision
holds such a key. For a revision that holds none, the two ways SHALL give
the same answers.

#### Scenario: A revision with an unknown key

- **WHEN** a revision's policy holds an unknown key, and the channels are asked in each way
- **THEN** the plain answer is unreadable, and the answer as of an older revision lists the channels

#### Scenario: A revision with none

- **WHEN** a revision's policy holds no unknown key
- **THEN** each answer is the same in both ways

### Requirement: The policy answers the keys that it leaves out

The policy SHALL answer, for a revision, each unknown key that its policy
holds: the revision, its table, the key, and the closest known key where
one is close. A key at the top level SHALL name no table. Where the
revision holds none, or no policy, the answer SHALL be an empty list, never
absent.

#### Scenario: One key left out

- **WHEN** the unknown keys are asked of a revision whose policy holds one
- **THEN** the answer is that one key with the revision, its table and its closest key

#### Scenario: No policy

- **WHEN** the unknown keys are asked of a revision that holds no policy
- **THEN** the answer is an empty list
