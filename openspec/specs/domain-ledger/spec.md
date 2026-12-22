# domain-ledger Specification

## Purpose
The trust domain's ledger as timber's store `ledger_local`: its schema,
the cloud's published one at a pinned commit, the Rust that weir writes
from it, its folder and its opening in timber's state, and each entry's
leaf.

## Requirements

### Requirement: The ledger's schema is the cloud's published one

The ledger SHALL take the `ledger` schema that boomdrive-cloud defines
and publishes, `stores/ledger/` of the commit of `boomdrivedev/schemas`
that the shell pins and names in `TIMBER_PUBLISHED_SCHEMAS`, and
timber's repository SHALL hold no schema of the ledger
(`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`,
`timbers-ledger-is-one-object-for-each-account`).

#### Scenario: The schema's one copy

- **WHEN** the repository's tree and the shell's `TIMBER_PUBLISHED_SCHEMAS` are read
- **THEN** the variable names the pinned commit's folder, whose `stores/ledger/` holds the schema, and the tree holds no schema of the ledger

### Requirement: The ledger's committed Rust is what weir writes from the pinned schema

The Rust of the ledger's events SHALL be what weir's generator writes
from the pinned `stores/ledger/`, and a task tagged `check-static` SHALL
fail, naming each file, where the committed Rust differs from it, is
missing or names no version, running no test and writing nothing in the
tree (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: The pin moved and the Rust not

- **WHEN** the check runs against a pinned `stores/ledger/` that holds an event the committed Rust lacks
- **THEN** the task fails naming the generated file that differs

#### Scenario: No pinned set

- **WHEN** the check runs with `TIMBER_PUBLISHED_SCHEMAS` unset
- **THEN** the task fails naming `TIMBER_PUBLISHED_SCHEMAS`

### Requirement: The local domain's ledger is the store ledger_local

The local trust domain's ledger SHALL be the store `ledger_local`, kept
in `stores/ledger_local/` of timber's state folder, opened through
weir-resident, keeping its entries across an opening and never syncing,
whatever drive a command or `TIMBER_DRIVE` names
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`,
`each-account-has-one-ledger-of-its-keys-and-its-stores-heads`).

#### Scenario: The ledger opened again

- **WHEN** `timber init --key <file>` makes a domain with `TIMBER_DRIVE=d1`, and `timber init` runs again
- **THEN** the store is the folder `stores/ledger_local/` of timber's state folder, the second run reads the first entry, and no store `ledger_d1` is made

### Requirement: A command opens the ledger alone and waits its turn

A command SHALL open `ledger_local` alone, with no backend, for its own
length, SHALL wait up to 30 seconds for the store that another process
holds, and SHALL then answer unreadable naming `ledger_local`.

#### Scenario: The ledger held past the wait

- **WHEN** one process holds `ledger_local` for longer than 30 seconds and `timber init` runs
- **THEN** `timber init` answers unreadable naming `ledger_local`, exits 3, and writes nothing

### Requirement: The ledger takes only events of its pinned schema

timber SHALL open `ledger_local` with the events of the pinned set and
the generated check, so an event that fails its check is refused whole
on the host before the store takes it
(`each-tool-offers-only-schema-versions-the-cloud-speaks`,
`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).

#### Scenario: An event its check refuses

- **WHEN** an entry whose key is not of a key's form in the schema is committed to `ledger_local`
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

### Requirement: Each entry's leaf is the family's one form

Each entry's leaf SHALL be the leaf of its event as the store's log
records it, the SHA-256 of the byte 0 and the RFC 8785 JSON of its
arguments' hash, its client, its name, its number, its parent and its
session, so every copy of the ledger computes it alike
(`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`).

#### Scenario: A leaf read twice

- **WHEN** the ledger's first entry is read, and read again after the store is opened anew
- **THEN** both reads give the same leaf, the one that the check of a drive's export gives for the event as the store's log records it

### Requirement: No entry of the ledger is removed or rewritten

timber SHALL only append to the ledger: every entry SHALL be read back
at its number as it was written, and no act of timber removes or
rewrites one (`ledger`).

#### Scenario: Entries read after an append

- **WHEN** the owner's second key is appended after the first entry
- **THEN** the first entry reads back at number 1 with its leaf as before, and the second at number 2

### Requirement: The local ledger's heads of a store are read

timber SHALL read each entry of `ledger_local` that holds a store's head:
the store, its drive, the size and the entry's number. Such an entry SHALL
count as no key event and change no key. The head of `ledger_local` that
holds an act SHALL be the first of the act's store and drive whose size
is at least the act's number.

#### Scenario: A head beside key events

- **WHEN** `ledger_local` holds the owner's key at entry 1, a head of `timber` in `local` at size 5 at entry 3, and the revocation of that key at entry 4
- **THEN** an act numbered 5 that the key signed counts for good at entry 3, and one numbered 6 counts for nothing, naming entry 4

#### Scenario: Keys unchanged

- **WHEN** `timber keys` lists a ledger that holds a store's head between two key events
- **THEN** it lists the keys that it lists without the head
