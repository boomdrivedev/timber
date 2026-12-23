# Spec Delta

## ADDED Requirements

### Requirement: Publish prints what was new in each version

Beneath each version's line, `timber publish` SHALL print whether the
version holds a change of its own, and each version it took by its
repository and name. With `--json` it SHALL give the causes as the index
names them. Each version taken that could not be read, and a remote that
did not say whether the repository is public, SHALL be printed with why
and with what follows for the version.

#### Scenario: A version that only took another

- **WHEN** a version whose one change took `lint:lint-v0.2.0` of `acme/tools` is published
- **THEN** the text says that it took `lint:lint-v0.2.0` of `acme/tools` and names no change of its own, and the JSON's `causes` equals the index's

#### Scenario: A version taken that was not read

- **WHEN** the registry of a version taken does not answer
- **THEN** the text names that version, the registry's words, and says that the new version counts as new to every repository that uses it, and the exit is the publish's own
