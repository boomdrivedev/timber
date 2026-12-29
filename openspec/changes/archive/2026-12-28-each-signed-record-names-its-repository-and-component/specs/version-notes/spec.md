# Spec Delta

## ADDED Requirements

### Requirement: The notes' provenance names what made them

The notes' provenance SHALL follow SLSA's layout under the build type
`https://timber.dev/build/notes/v1`, with the component as an external
parameter, the version, the last release tag and the commits as internal
parameters, the repository's address and the revision as the `uri` and the
`gitCommit` of the dependency `source`, and no invocation's id (13, 134). It SHALL name the policy file that
each provenance of the version names.

#### Scenario: The notes' build type

- **WHEN** a version's notes are published
- **THEN** their provenance names `https://timber.dev/build/notes/v1`, the component and each commit, and no invocation's id

#### Scenario: The notes' policy

- **WHEN** a version with one output is published
- **THEN** the notes' provenance and the output's name one policy digest
