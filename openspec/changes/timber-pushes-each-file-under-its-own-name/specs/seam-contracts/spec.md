# Spec Delta

## ADDED Requirements

### Requirement: The store holds a copied manifest under the digest it has

put-copy SHALL hold a manifest read from another store under the digest
that store holds it by, in a form the store writes or wrote whose bytes
have that digest, and answer it as put-artifact does. Where no such form
has it, put-copy SHALL refuse naming both digests, with nothing written.

#### Scenario: A manifest of the present form

- **WHEN** a manifest that put-artifact held in one store is read and put as a copy in another of the same profile, at its digest
- **THEN** the answer is that digest, not held already, and a second put-copy answers it held already

#### Scenario: A digest that is no form's

- **WHEN** a manifest is put as a copy at the digest of other bytes
- **THEN** it is refused naming that digest and the one the store would write, and a read of either is absent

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
- **THEN** the store has put-bytes, put-artifact, put-copy, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply and report; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

