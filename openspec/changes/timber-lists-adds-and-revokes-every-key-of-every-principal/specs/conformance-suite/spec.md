## ADDED Requirements

### Requirement: The ledger's group

The ledger's group SHALL hold a profile of the trust domain's ledger to
its contract: entries answered in the order appended, an append after a
head the ledger moved past refused naming the head, an empty ledger
absent, and an unreachable ledger unreadable. It SHALL run over the fake
ledger in the conformance crate and over the store `ledger_local` in a
scratch state folder in timber's own tests.

#### Scenario: Entries appended in order

- **WHEN** three entries are appended, each naming the head before it
- **THEN** entries answers the three in that order, each with its number and its leaf, to two readers alike

#### Scenario: An append after a head the ledger moved past

- **WHEN** an entry is appended naming a head that is no longer the ledger's head
- **THEN** it is refused naming the head, and entries answers what it answered before

#### Scenario: An empty ledger

- **WHEN** entries is asked of a ledger never appended to
- **THEN** it answers absent

#### Scenario: The ledger's group over the store

- **WHEN** the ledger's group runs over the store `ledger_local` in a scratch state folder
- **THEN** each scenario runs on a store of its own, and each passes
