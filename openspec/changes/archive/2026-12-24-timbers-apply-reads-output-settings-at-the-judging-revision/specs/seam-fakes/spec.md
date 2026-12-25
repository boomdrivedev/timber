## ADDED Requirements

### Requirement: The fake target answers the output settings a test sets

The fake target SHALL answer, of an installation, each setting a test
says names outputs, with the outputs the handed settings give it, a
string one and a list each, and whether the test says it is required. It
SHALL answer unreadable naming a required one that the settings do not
give, none for another left out, and none where a test sets none. It
SHALL record the asking as it records each other.

#### Scenario: A list and a string

- **WHEN** a test says `files` and `archive` name outputs, and the target is asked of settings naming `files = ["a", "b"]` and `archive = "c"`
- **THEN** it answers `archive` with `c`, and `files` with `a` and `b`

#### Scenario: A required one left out

- **WHEN** a test says `files` names outputs and is required, and the target is asked of settings with no `files`
- **THEN** it answers unreadable naming `files`

#### Scenario: Nothing set

- **WHEN** a test sets no output setting, and the target is asked
- **THEN** it answers none
