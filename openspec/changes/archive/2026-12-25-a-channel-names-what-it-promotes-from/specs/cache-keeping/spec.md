# Spec Delta

## MODIFIED Requirements

### Requirement: An entry past its keeping time is removed

Prune SHALL remove each cache entry whose push moment, plus the keeping
time, is at or before the moment it runs, and SHALL keep every
other, naming when its time passes (145).

#### Scenario: One entry past its time and one within

- **WHEN** the policy gives thirty days, one entry was pushed thirty-one days before prune runs and another twenty-nine days before
- **THEN** the first is answered removed, the second kept naming the moment a day after, and only the first is gone from the store

#### Scenario: A keeping time the file writes

- **WHEN** the policy file writes `expire_after = "7d"` and an entry was pushed eight days before prune runs
- **THEN** that entry is removed, and the answer says the keeping time is seven days and written

#### Scenario: A keeping time of none

- **WHEN** the policy file writes `expire_after = "0s"`
- **THEN** prune removes every entry the store lists
