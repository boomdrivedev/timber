## ADDED Requirements

### Requirement: The ledger has one fake

There SHALL be one fake of the trust domain's ledger, implementing its
interface and no other, holding its entries in memory and needing
nothing outside the process, with no tests of its own: the ledger's
group proves it (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: The fake ledger appended

- **WHEN** a test appends two entries to the fake ledger, each naming the head before it
- **THEN** entries answers both in order, with no file, network or key reached

### Requirement: The fake ledger takes an entry a test writes as held

The fake ledger SHALL take an entry that a test writes at the head with
no check, as a host's copy holds an entry that a host pushed, so that
the core's check of each entry's proof runs over it.

#### Scenario: An entry with no owner's signature

- **WHEN** a test writes into the fake ledger an entry that registers a machine's key with no owner's signature
- **THEN** entries answers it as held, and the core counts it for nothing

### Requirement: The fake ledger is made unreadable on request

The fake ledger SHALL answer every operation unreadable with a test's
words once the test makes it so.

#### Scenario: The fake ledger unreadable

- **WHEN** a test makes the fake ledger unreadable with the words `store held`
- **THEN** entries and append each answer unreadable with `store held`
