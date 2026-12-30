# Spec Delta

## ADDED Requirements

### Requirement: A ledger whose folder is gone is refused

Where `last-head.json` is there and the store of `ledger_local` is not, each
read and each append SHALL be `unreadable`, and SHALL make no folder. A last
head that does not read SHALL refuse them too, naming the file. Only
`timber init --key` SHALL begin a new ledger there (`trust-domain`)
(`timber-refuses-a-hosts-own-ledger-that-does-not-go-on-from-the-last-head-it-read`).

#### Scenario: The whole folder gone

- **WHEN** the ledger was last read at entry 5, `ledger/host/` of the data folder is deleted, and `timber keys` runs
- **THEN** it exits 3, saying that entries 1 to 5 are missing, and no `ledger/host/` is made in the data folder

#### Scenario: The store alone gone

- **WHEN** the store's folder is deleted, and `ledger/host/` of the data folder is still there
- **THEN** each read and each append is `unreadable` in the same way

#### Scenario: The folder put back

- **WHEN** the deleted folder is put back with every entry
- **THEN** the ledger is read as before

#### Scenario: A last head that does not read

- **WHEN** `ledger/host/` of the data folder is gone, and `last-head.json` is there and does not read
- **THEN** the ledger is `unreadable`, naming `last-head.json`

### Requirement: A removed key stays removed where the ledger is gone

Where the ledger is gone and its last head is kept, each check that asks
`ledger_local` for a key SHALL be `unreadable`. timber SHALL never answer that
the host holds no ledger of the domain, which would let the policy alone count
the key (`move-checks`).

#### Scenario: A move that a revoked key signs

- **WHEN** entry 5 revoked `studio`'s key, `ledger/host/` of the data folder is deleted, and a move of `beta` that the key signed is checked against a policy that lists the key and pins the ledger's domain
- **THEN** the check is unreadable naming the ledger, and the target is asked nothing

### Requirement: A refusal of a ledger that is gone says what to do

The refusal SHALL name the missing entries and the folder that a backup brings
back, and say that a person then revokes again each key that they revoked
since that backup was made. For a person with no backup it SHALL name
`timber init --key <file>`, which begins a new ledger, and `last-head.json`, to
move away on a computer that is to have none. It SHALL say that they first take
each key that they revoked out of the policy.

#### Scenario: What the refusal names

- **WHEN** a ledger that was last read at entry 5 is gone, and `timber ledger entries` runs
- **THEN** it exits 3 naming entries 1 to 5, the data folder's `ledger/host/`, the keys to revoke again, `timber init --key <file>`, `last-head.json` and the keys to take out of the policy

## MODIFIED Requirements

### Requirement: A read of a ledger that is not there makes none

A read of `ledger_local` on a host whose data folder holds no
`ledger/host/`, and whose state folder keeps no last head of it, SHALL
answer no entry and make no folder; only an append SHALL make the store.

#### Scenario: A read on a fresh host

- **WHEN** the ledger is read on a host whose data folder holds no `ledger/host/` and whose state folder holds no `last-head.json`
- **THEN** it answers no entry, and no `ledger/host/` is made

### Requirement: A host with no ledger is told from an error

Where the host has no ledger, the answers to `ledger` and `signing_key`
SHALL be `absent`, naming `timber init`, with exit 4 from the commands,
and SHALL make none. An answer that could not be read, one over a store
whose folder is there and holds no entry, and one over a ledger that is
gone and whose last head timber kept, SHALL be `unreadable` and never
`absent` (`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: No ledger

- **WHEN** a tool asks either question, of the serving process or of the command, on a host where `timber init` never ran
- **THEN** the document says `absent`, names `timber init --key`, and no `ledger/host/` is made

#### Scenario: A ledger emptied of its entries

- **WHEN** the folder of `ledger_local` is there and holds no entry, and either question is asked
- **THEN** the document says `unreadable`, that the folder holds no entry, and that a ledger may be lost, or which entries are missing where timber kept the ledger's last head

#### Scenario: A ledger that is gone

- **WHEN** a ledger of 2 entries was read, `ledger/host/` of the data folder is deleted, and either question is asked, of the serving process or of the command
- **THEN** the document says `unreadable` and that entries 1 to 2 are missing, and the command exits 3

#### Scenario: No data folder

- **WHEN** neither `XDG_DATA_HOME` nor `HOME` places timber's data folder, and either question is asked
- **THEN** the document says `unreadable`
