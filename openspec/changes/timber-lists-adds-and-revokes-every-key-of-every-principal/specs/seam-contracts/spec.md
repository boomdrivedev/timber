## ADDED Requirements

### Requirement: The trust domain's ledger is a seam of its own

Beside Part B's eight seams, the trust domain's ledger SHALL be one
interface, with the operations entries and append and no other, and its
types, the ledger's entries, its principals and its key events, SHALL be
defined with the seams (`ledger`,
`the-trust-domains-ledger-is-the-module-domain-and-the-promotion-chains-seam-is-the-keeper`).
A profile of it implements it and nothing of the core (core.2).

#### Scenario: The ledger's operations

- **WHEN** a reader lists the operations of the ledger's interface
- **THEN** it has entries and append, and no other

#### Scenario: An entry written and read back

- **WHEN** any entry of the ledger is written in its machine-readable form and read back
- **THEN** it is the same entry

### Requirement: The ledger's contract

The ledger SHALL answer entries with every entry it holds in order from
the first, each with its number and its leaf, or absent where it holds
none; and append, given an entry and the number of the head its signer
read, with the entry held as the next, or refused naming the head where
the ledger moved past that head. It SHALL never remove or reorder an
entry.

#### Scenario: An append after the head read

- **WHEN** the ledger holds 2 entries and an entry is appended naming head 2
- **THEN** it is held as entry 3, and entries answers 3 entries in order

#### Scenario: An append after a head the ledger moved past

- **WHEN** the ledger holds 3 entries and an entry is appended naming head 2
- **THEN** it is refused naming head 3, and the ledger holds 3 entries

#### Scenario: An empty ledger

- **WHEN** entries is asked of a ledger that holds none
- **THEN** it answers absent, not an error

### Requirement: The ledger's one profile is the store ledger_local

The ledger SHALL be bound to the store `ledger_local` of timber's state
on every host, with no bindings file and with one, and no table of the
bindings file SHALL name it.

#### Scenario: The ledger bound

- **WHEN** a host is bound with no bindings file and with one that names every table
- **THEN** the ledger is the store `ledger_local` in both
