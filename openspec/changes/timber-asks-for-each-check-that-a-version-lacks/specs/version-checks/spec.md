# Spec Delta

## MODIFIED Requirements

### Requirement: Promote names each check that a version lacks

`timber promote` of a version that does not meet every required check
SHALL be refused, naming the channel, its component, the version, its
revision and each required check not met, as missing or failed, with the
signers that count for it. The refusal SHALL name every such check, and
SHALL be recorded as any refused promotion is. A promote SHALL ask the
landing for no check.

#### Scenario: One missing and one failed

- **WHEN** `timber promote 0.42.0 stable --component cli` is asked, `stable` requires `cli:test-tools`, `cli:test-e2e` and `cli:test-perf` from `forge`, and at the version's revision the first passed, the second is not recorded and the third failed
- **THEN** it exits 1, its words name `cli:test-e2e` missing and `cli:test-perf` failed by `forge` and do not name `cli:test-tools` as wanting, its JSON carries the same two, and the channel does not move

#### Scenario: An artifact claim lacking too

- **WHEN** the version lacks a required check and an artifact lacks a required rebuild
- **THEN** the refusal names each check it lacks
