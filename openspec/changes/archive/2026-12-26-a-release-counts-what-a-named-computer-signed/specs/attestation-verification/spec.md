# Spec Delta

## ADDED Requirements

### Requirement: A carried verdict by a listed computer's key counts

Verify SHALL tell a verdict that a provenance carries as the merge queue's
result, and count it where a signer that the policy names by an `ssh` key
made it and may claim a verdict of its check, as it counts a workflow
signer's.

#### Scenario: A result a computer signed

- **WHEN** the policy lists `box` with its key, `kinds = ["verdict"]` and `checks = ["notes:build"]`, sluice landed a revision on `box`'s pass of `notes:build`, and the published version is verified
- **THEN** the carried verdict is told as made by `box`, and counts

#### Scenario: Another check

- **WHEN** `box`'s `checks` list `image:build` alone
- **THEN** the verdict of `notes:build` is told as made by `box`, and does not count

### Requirement: Verify counts a result as a check of a move does

Verify SHALL count a carried verdict only where a check of a move would
count it: by its signer's entry at the landed head, and by the entry in the
policy that verify read the requirement from. What the result says SHALL be
read from the merge queue's signed statement alone.

#### Scenario: A landing that changes a signer's key

- **WHEN** a landing gives `box` another key, its version carries a result by that new key, and `timber verify` reads the acceptance at the judging revision, which lists the older key
- **THEN** the verdict does not count

#### Scenario: A provenance by no listed signer

- **WHEN** an artifact's only provenance was made by no signer that the policy lists for a provenance, and it carries a result that `box` signed
- **THEN** the verdict does not count, whatever its check
