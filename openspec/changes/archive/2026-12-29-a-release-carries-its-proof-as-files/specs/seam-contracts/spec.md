# Spec Delta

## ADDED Requirements

### Requirement: A target says whether it keeps its version's moves

A target SHALL answer keeps-moves, given an installation, with whether it keeps the
version's moves beside what the installation runs, from the installation's settings
alone and with nothing run; no, where it says nothing of its own. keep-moves, given
the installation, the verified version that runs and the credentials, SHALL bring
them up to date and SHALL put no version live.

#### Scenario: A target that keeps none

- **WHEN** keeps-moves is asked of a target that says nothing of its own
- **THEN** it answers no

## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78, 145), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the drive store
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, put-copy, attach, claims-of, name, resolve, read, bytes-of, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed, verdicts-of, newest, naming-since, results-of, read-result, again, checks-at and ask-checks; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept, declarations and domains; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply, keeps-moves, keep-moves, report, credentials, outputs, settings-handed and run-gives-credentials; the drive store has append and chain; the trust domain's ledger has entries and append; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile
