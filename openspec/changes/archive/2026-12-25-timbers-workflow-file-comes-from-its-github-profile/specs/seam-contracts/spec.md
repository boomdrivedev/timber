# Spec Delta

## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the drive store
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, put-copy, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply, report, credentials, outputs and run-gives-credentials; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

## ADDED Requirements

### Requirement: A target says whether what runs an installation gives its credentials

Asked of what runs an installation, a CI service, a kind or a schedule, a
target SHALL answer whether that gives the installation's credentials itself.
Where it does, the credentials are no keys of the installation's place. A
target SHALL answer it from its own code alone, run nothing and open no
credential. The seam SHALL name no service and no target
(`the-core-names-no-outside-system@1db04bfcca10`).

#### Scenario: A target whose credentials are always keys

- **WHEN** a target that no run gives a credential to is asked of a CI service, of a kind and of a schedule
- **THEN** it answers no to each

#### Scenario: A target that one CI service gives its credentials

- **WHEN** a target that one CI service gives its credentials to is asked of that service, of another CI service, and of a kind and a schedule of the same name
- **THEN** it answers yes to that service, and no to each other
