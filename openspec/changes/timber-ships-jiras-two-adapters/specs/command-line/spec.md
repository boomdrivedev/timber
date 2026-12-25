# Spec Delta

## ADDED Requirements

### Requirement: Apply prints the note of its target

`timber apply` SHALL print the note of the target's report under the line of
what runs, and SHALL hold it in the JSON answer's report of what runs. The
exit SHALL be as it is with no note.

#### Scenario: A version that was not sent

- **WHEN** `timber apply jira --component cli` applies `1.2.1`, whose commits name no issue of `SHOP`
- **THEN** it prints that `cli-v1.2.1` was not sent to Jira since its commits name no issue of `SHOP`, and exits 0

#### Scenario: The same as JSON, on a second run

- **WHEN** the same command runs again with `--json`
- **THEN** the one document holds that note, and names nothing as applied
