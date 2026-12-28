# Spec Delta

## ADDED Requirements

### Requirement: Verify counts a computer's move as an apply does

Verify SHALL count a promotion that a key signed where an apply counts it: the
policy at the governed branch's landed head lists that key among the channel's
promoters (`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A claim counted by a computer's move

- **WHEN** `studio`, one of `beta`'s promoters by a host key, moved `beta` to `0.2.0` counting `laptop`'s provenance, the head then lists no `laptop`, and `timber verify 0.2.0` runs
- **THEN** the provenance is told as made by `laptop`, and counts

#### Scenario: A computer that is no promoter

- **WHEN** the same promotion was signed by a key that the head lists for provenance alone
- **THEN** the promotion is passed over, and changes nothing of what verify tells
