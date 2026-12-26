# Spec Delta

## ADDED Requirements

### Requirement: Sync takes the passes that a landing names

Where the landing names signed results, a sync SHALL take the build
identities and the files of the results that a publish would take, each
by the same check. A result that it does not take SHALL be answered on its
own, naming its check and why, and SHALL stop no other. One that the store
lacks SHALL refuse nothing, as an entry that is gone does. A landing that a
publish refuses for saying nothing of its results SHALL be refused.

#### Scenario: One result of two gone

- **WHEN** a landing names two results, and the store holds one with its file
- **THEN** sync renders that file, answers the other result's check with its refusal, and exits 0

#### Scenario: A result of a stranger's

- **WHEN** the signer of a named result is none that the policy names for its check
- **THEN** sync renders none of its files, answers its check refused, and exits 1
