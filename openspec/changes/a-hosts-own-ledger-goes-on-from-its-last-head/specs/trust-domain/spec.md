# Spec Delta

## ADDED Requirements

### Requirement: timber init begins a new ledger once the old one's folder is away

Where timber kept a last head of `ledger_local` and `ledger/host/` of its data
folder is not there, `timber init --key <file>` SHALL begin a new ledger, and
keep its head in the place of the old one's. No other act SHALL begin one there
(`timber-refuses-a-hosts-own-ledger-that-does-not-go-on-from-the-last-head-it-read`).

#### Scenario: A new ledger begun

- **WHEN** a ledger was last read at entry 5, a person moves `ledger/host/` of the data folder away, and `timber init --key <file>` runs twice
- **THEN** the first run makes a new domain, the second answers that domain and writes no first entry, and `last-head.json` keeps the new ledger's head

#### Scenario: No owner's key named

- **WHEN** `ledger/host/` of the data folder is gone, the last head is kept, and `timber init --second-key <file>` runs with no `--key`
- **THEN** it exits 3 saying which entries are missing, no key is asked to sign, and no ledger is made

### Requirement: timber init says that the old ledger is gone

A run that begins a new ledger in the place of one whose last head timber kept
SHALL say once how many entries the old one had, that nothing signed before
counts in the new one, that each policy that pins the old domain has to pin the
new one, and that a person goes back by putting the old folder back and moving
`last-head.json` away.

#### Scenario: What the run says

- **WHEN** a ledger was last read at entry 5, `ledger/host/` of the data folder is moved away, and `timber init --key <file>` runs twice
- **THEN** the first run says on standard error that the ledger of 5 entries is gone, and what follows from it, and the second says nothing of it
