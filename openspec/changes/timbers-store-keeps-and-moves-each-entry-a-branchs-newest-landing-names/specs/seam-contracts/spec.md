# Spec Delta

## ADDED Requirements

### Requirement: The landing answers each branch's newest landing

The landing SHALL answer newest with each branch that it lands on and
that the repository holds, once each, ordered by name, each with the
newest revision that the landing landed there, and SHALL say how it was
read as landed does (77, 61,
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`). A
branch it never landed on, or one the repository no longer holds,
SHALL not be answered.

#### Scenario: Two landings on one branch

- **WHEN** the landing lands one revision on `main` and then another, and newest is asked
- **THEN** it answers `main` at the second revision, read from the landing itself

#### Scenario: Two branches

- **WHEN** the landing has landed on `main` and on `bolt/x`, and newest is asked
- **THEN** it answers `bolt/x` and then `main`, each at its newest revision

#### Scenario: A deleted branch

- **WHEN** the landing has landed on `bolt/x`, the repository then deletes `bolt/x`, and newest is asked
- **THEN** `bolt/x` is not answered

#### Scenario: No landing yet

- **WHEN** the landing has landed nothing, and newest is asked
- **THEN** it answers no branch, which is neither absent nor unreadable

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
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed, verdicts-of and newest; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply and report; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile
