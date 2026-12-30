# Spec Delta

## ADDED Requirements

### Requirement: The fake target keeps its version's moves where a test says so

The fake target SHALL keep no moves until a test says that it does. It SHALL then
answer keeps-moves with yes, and SHALL record each version that keep-moves hands it,
as it records the version of an apply.

#### Scenario: A version that runs

- **WHEN** a test says that the target keeps moves, and an apply finds the version running already
- **THEN** the fake target holds one keep-moves with that version, and no second apply
