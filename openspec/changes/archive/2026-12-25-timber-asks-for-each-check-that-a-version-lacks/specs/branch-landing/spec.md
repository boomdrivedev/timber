# Spec Delta

## ADDED Requirements

### Requirement: A plain branch runs no check when asked

The branch landing SHALL refuse every ask for checks, naming the revision
and each check and saying that it runs none when asked, whether a remote
is bound or not and with nothing read.

#### Scenario: An ask

- **WHEN** `shop:accessibility` is asked for at a landed revision
- **THEN** it is refused naming the landing `branch`, the revision and `shop:accessibility`, and git is not run
