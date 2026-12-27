# Spec Delta

## ADDED Requirements

### Requirement: The fake target reports a note that a test sets

The fake target SHALL answer, in each report of an installation, the note that
a test set for it, and none where it set none.

#### Scenario: A note set for one installation

- **WHEN** a test sets a note for `cli/jira`, and applies `cli/jira` and `site/production`
- **THEN** the report of `cli/jira` holds the note, and that of `site/production` holds none
