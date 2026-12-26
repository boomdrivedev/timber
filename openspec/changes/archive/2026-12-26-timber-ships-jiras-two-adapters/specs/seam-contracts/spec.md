# Spec Delta

## ADDED Requirements

### Requirement: A tool that is told carries its settings

The policy's answer of a tool that is told of deploys SHALL carry the settings
that its tell takes, as the revision's file writes them, and no other key of
the integration's table
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: Jira's site

- **WHEN** `[integrations.jira]` at a revision names `site` and `deployments = true`
- **THEN** the answer for that revision holds `jira` with `site`, whatever a later revision names

#### Scenario: A tool with no settings

- **WHEN** the policy turns on `github` for deploys
- **THEN** its answer holds no settings, and is written as it was before

### Requirement: A deploy carries its move's number

The deploy that the core hands a tool SHALL carry the number of its move in
the channel's chain, the first being 1. A later move SHALL have a greater
number, and an apply of the same move again the same one.

#### Scenario: Two moves

- **WHEN** a channel's chain holds three moves, and an apply deploys the third twice
- **THEN** each tool is handed the number 3 both times

### Requirement: A target's report may hold a note

A target's report MAY hold a note, a line in timber's words that says what the
target did not do. The core SHALL answer it with the report and SHALL decide
nothing by it. The report claim SHALL not hold it.

#### Scenario: A note

- **WHEN** a target reports the version applied with a note
- **THEN** the apply's answer holds the note, the report claim is signed as with none, and no claim holds the note

#### Scenario: No note

- **WHEN** a target reports with no note
- **THEN** the apply's answer is written as it was before

### Requirement: The state inactive carries the version before

The state `inactive` that the core hands a tool SHALL hold the version that
the deploy replaced: its version, its index, its tag, and its issues or the
answer given in their place. What a tool was not told SHALL say whether it is
the deploy, one state, or which version the deploy replaced.

#### Scenario: A version replaced

- **WHEN** an apply of `1.2.0` tells a tool `inactive` for `1.1.0`
- **THEN** the state holds `1.1.0` with its index, its tag and its issues, and the deploy handed with it stays that of `1.2.0`
