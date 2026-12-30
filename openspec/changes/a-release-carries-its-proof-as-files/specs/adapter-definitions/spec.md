# Spec Delta

## ADDED Requirements

### Requirement: A code can keep the moves of what runs and say what it did not do

A definition that names `code` SHALL answer keeps-moves and keep-moves by that code,
and every other definition SHALL keep none. Before keep-moves runs the code, the
adapter SHALL write the version's proof and read its index as for an apply, and
SHALL write none of its files or notes. Where the code answers an apply or a
keep-moves with a line of what it did not do, the report of that version that follows
SHALL hold it as its note, and the report of any other version SHALL not.

#### Scenario: A code that keeps them

- **WHEN** keeps-moves is asked of an installation whose `github_release` table sets `proof = true`
- **THEN** it answers yes, and no program is run

#### Scenario: What the apply did not do

- **WHEN** the code answers an apply with a line of what it did not do, and report is asked
- **THEN** the report of the version applied holds that line as its note
