## ADDED Requirements

### Requirement: The build restores an output from its rendered entry

The build SHALL answer restore, given an output, its build task and a
build identity whose cache entry a projection rendered on the host, with
that build identity, a pass, and where the output's files are, read from
that entry alone, or absent naming the output where no entry of that
build identity holds its files. Restore SHALL run no build tool and make
nothing (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`).

#### Scenario: An output restored

- **WHEN** restore is asked for `site` with the build identity whose entry a projection rendered on the host
- **THEN** the answer is that build identity, a pass and where `site`'s files are, and no build tool ran

#### Scenario: No entry of the build identity

- **WHEN** restore is asked for `site` with a build identity no entry on the host holds
- **THEN** the answer is absent naming `site`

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
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply and report; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile
