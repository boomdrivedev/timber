# Spec Delta

## ADDED Requirements

### Requirement: The fake landing answers scripted results at a revision

The fake landing SHALL answer checks-at with the results a test recorded
at a revision, apart from the verdicts recorded for it, SHALL record each
ask of it as a call of its own, and SHALL answer it as last fetched once
made unreachable, as it answers its other operations.

#### Scenario: Results beside verdicts

- **WHEN** a test records a verdict of `lint` for a revision and a result of `cli:test-tools` at it
- **THEN** verdicts-of answers `lint` alone, checks-at `cli:test-tools` alone, and the calls name each operation once

#### Scenario: Made unreachable

- **WHEN** checks-at answered once and the fake landing is then made unreachable with the words `no route`
- **THEN** checks-at answers the same results as last fetched, with `no route`
