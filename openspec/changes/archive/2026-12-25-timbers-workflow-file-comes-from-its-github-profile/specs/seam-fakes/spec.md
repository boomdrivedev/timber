# Spec Delta

## ADDED Requirements

### Requirement: The fake target says what a test sets of who gives its credentials

The fake target SHALL answer that what runs an installation gives its
credentials for each thing that a test names, a CI service, a kind or a
schedule by its name, and for no other. It SHALL answer no where a test
names none. It SHALL record the asking as it records each other.

#### Scenario: One CI service set

- **WHEN** a test says that the CI service `builds` gives the target's credentials, and the target is asked of `builds`, of the CI service `other` and of the kind `builds`
- **THEN** it answers yes, no and no, and its record holds the three asks

#### Scenario: Nothing set

- **WHEN** a test names nothing, and the target is asked of the CI service `builds`
- **THEN** it answers no
