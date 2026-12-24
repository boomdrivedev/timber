# Spec Delta

## ADDED Requirements

### Requirement: A keeping time is shown as a whole number and one unit

The text of `timber policy` and of `timber prune` SHALL show the keeping
time as a whole number and the largest of `d`, `h`, `m` and `s` that
holds it whole, so what a person reads is what the policy file takes.

#### Scenario: Thirty days

- **WHEN** `timber policy` runs where the file writes no keeping time
- **THEN** its text says that cache entries are kept `30d` from their push, given

#### Scenario: A day and a half

- **WHEN** `timber prune` runs where the file writes `expire_after = "36h"`
- **THEN** its text says that cache entries are kept `36h` from their push, written
