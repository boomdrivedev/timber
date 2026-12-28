# Spec Delta

## ADDED Requirements

### Requirement: The policy answers where a repository's keys are

The policy SHALL answer, for a landed revision, the address where the
repository's keys are and the names of what opens it, and none, never
absent, where it names none or the revision holds no policy
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: An address named

- **WHEN** the policy at the head names the store `awssm://eu-west-1` and no sign-in
- **THEN** the answer is that address and no name

#### Scenario: None named

- **WHEN** the policy at the head names no store
- **THEN** the answer is none

### Requirement: A host or a job answers the address kept for an installation

The binding SHALL answer the address that `timber init` kept for an
installation where this apply runs, none where none is kept, and unreadable
in the source's words where it cannot be read. It SHALL read no key and no
sign-in for the answer.

#### Scenario: An address kept

- **WHEN** the setup kept `awssm://eu-west-1` for `site/live`, and an apply asks for it
- **THEN** the answer is `awssm://eu-west-1`

#### Scenario: None kept

- **WHEN** no setup ran for `site/live` where the apply runs
- **THEN** the answer is none
