# Spec Delta

## ADDED Requirements

### Requirement: A store's head is a v1.HeadWritten of the ledger

timber SHALL write a store's head into `ledger_local` as the published
`v1.HeadWritten`, each field as the head holds it, and SHALL read each
`v1.HeadWritten` it holds back as that head, its checkpoint byte for
byte (`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema`).

#### Scenario: A head written and read again

- **WHEN** a head of `timber_local` is appended, and the ledger is opened anew and read
- **THEN** the entry reads back as that head, its leaf the one that the check of a drive's export gives for the event as the store's log records it

### Requirement: A head's write holds the ledger only from its read to its append

A command SHALL hold `ledger_local` for a store's head only from the
read that the head's write makes to its append, or to the end of the
write where it appends none, so a command that runs long after its
write leaves the ledger to other processes.

#### Scenario: A publish that pushes after its head

- **WHEN** a publish writes the head after its policy is recorded and then pushes for a minute, and `timber keys` runs during the push
- **THEN** `timber keys` reads the ledger with no wait

### Requirement: The ledger takes no head after the host's attach

`ledger_local` SHALL refuse a store's head where an account's
`host.toml` is in flume's configuration folder, naming that file and
saying that the host's ledger takes no entry after its attach, and hold
none of it
(`a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen`).

#### Scenario: An attached host

- **WHEN** a head is appended to `ledger_local` on a host that holds an account's `host.toml`
- **THEN** the append is refused naming the `host.toml`, and the entries are unchanged

### Requirement: A read of a ledger that is not there makes none

A read of `ledger_local` on a host whose state folder holds no
`stores/ledger_local/` SHALL answer no entry and make no folder; only an
append SHALL make the store.

#### Scenario: A read on a fresh host

- **WHEN** the ledger is read on a host whose state folder holds no `stores/ledger_local/`
- **THEN** it answers no entry, and no `stores/ledger_local/` is made
