# Spec Delta

## ADDED Requirements

### Requirement: A plain branch holds no results at a revision

Checks-at SHALL answer an empty set for every revision the repository
holds, and SHALL answer as verdicts-of does where the repository or its
remote cannot be read (58, 59, 78, C.6).

#### Scenario: A landed revision's results

- **WHEN** checks-at is asked of a landed revision
- **THEN** it answers an empty set

#### Scenario: The repository gone

- **WHEN** the repository is removed and checks-at is asked
- **THEN** it answers unreadable carrying git's words unchanged, and no empty set
