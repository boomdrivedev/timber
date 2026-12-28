## ADDED Requirements

### Requirement: The trust domain's ledger is a seam of its own

Beside Part B's eight, the trust domain's ledger SHALL be one interface,
holding `entries` and `append` and no other operation, by which the core
reaches the ledger of its host's trust domain. A profile SHALL implement
it and nothing of the core (core.2)
(`each-account-has-one-ledger-of-its-keys-and-its-stores-heads`,
`ledger`).

#### Scenario: The ledger's operations

- **WHEN** a reader lists the operations of the trust domain ledger's interface
- **THEN** it has entries and append, and no other, and its code imports nothing of any profile

### Requirement: The seams define the types of the trust domain's ledger

The seams SHALL define the values that cross the trust domain's ledger:
an entry, with its number, its leaf and its event; a key event; a
principal; a domain's digest; a public key in OpenSSH's form; and an
armored `sshsig`. Each SHALL be readable by a program and read back as
the same value (57, `principal`, `trust-domain`).

#### Scenario: An entry written and read back

- **WHEN** an entry that registers the owner's second key, with its two signatures and the head its signer read, is written in its machine-readable form and read back
- **THEN** it is the same entry, its key line and each signature byte for byte

### Requirement: The trust domain ledger's contract

The ledger SHALL answer entries with every entry it holds, in order from
the first, each with its number and its leaf, and an empty list, never
absent, where it holds none; and append, given the head that its caller
read, or none, and an entry, with the entry held at the next number, or
refused naming the head where the ledger's head is another
(`each-principals-key-events-form-their-own-chain`).

#### Scenario: An append after a head that moved

- **WHEN** append is given a head that is not the ledger's head
- **THEN** it is refused naming the ledger's head, and the entries are unchanged

#### Scenario: An empty ledger

- **WHEN** entries is asked of a ledger that holds none
- **THEN** it answers an empty list, and not absent

### Requirement: The policy answers the trust domains it pins

The policy SHALL answer domains, given a landed revision, with each root
whose table pins a trust domain, its name and the domain's digest, in
order by name, and an empty list, never absent, where it pins none
(`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: One domain pinned

- **WHEN** domains is asked at a revision whose policy pins `sha256:9be0…` under the root `local` and names a trusted root's file under `acme`
- **THEN** it answers `local` with `sha256:9be0…`, and nothing of `acme`

## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the keeper
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report and left; the landing has landed and verdicts-of; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept, declarations and domains; a projection has pack, render, serve, pinned, requires and satisfying; a target has desired, current, apply and report; the keeper has append and chain; the trust domain's ledger has entries and append; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile
