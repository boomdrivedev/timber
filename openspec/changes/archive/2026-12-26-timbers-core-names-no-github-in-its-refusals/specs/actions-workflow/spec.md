# Spec Delta

## ADDED Requirements

### Requirement: Only GitHub's installations are read for its workflow

GitHub's workflow SHALL be made from the installations that `github-actions`
runs alone. An installation that anything else runs SHALL have neither its
name held to theirs nor its target asked.

#### Scenario: An installation of another CI service

- **WHEN** `live` of `site` is run by `ci = "github-actions"`, `c` of `a-b` and `b-c` of `a` are run by another CI service, and their target is bound nowhere
- **THEN** the workflow is written, and names `live` of `site` alone
