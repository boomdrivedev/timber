# Spec Delta

## Purpose

The host's local trust domain and its ledger: `timber init`, which
makes the domain from its owner's security key, the store that holds
the ledger in the schema the cloud publishes, the domain's digest, each
principal's id, and the proof that a key event counts only with.

## ADDED Requirements

### Requirement: timber init makes the local trust domain from the owner's security key

`timber init --key <file>` SHALL write the local trust domain's first
entry: the owner's security key, named by its key file as `ssh-keygen
-Y sign -f` takes it, registered as the owner's first key and signed by
that key with a touch. It SHALL answer the domain's digest and say to
pin it under `[roots]` of the repository's policy
(`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`).

#### Scenario: A domain made

- **WHEN** `timber init --key owner` runs on a host whose ledger holds no entry, with `owner` an `sk-ssh-ed25519@openssh.com` key
- **THEN** the ledger holds one entry, which registers that key as the owner's first key and carries its signature, the answer names the domain's digest and `[roots]`, and the command exits 0

#### Scenario: A domain made as JSON

- **WHEN** `timber init --key owner --json` runs on a host whose ledger holds no entry
- **THEN** the answer is one JSON document naming the domain's digest and the owner's principal id, which are the same digest

### Requirement: A host's local trust domain is made once

`timber init` SHALL be refused, naming the domain's digest, on a host
whose ledger holds an entry, and SHALL write nothing and ask for no
touch.

#### Scenario: A second init

- **WHEN** `timber init --key other` runs on a host whose ledger holds a domain's first entry
- **THEN** it exits 1 naming that domain's digest, the ledger holds what it held, and `other` is asked for no signature

### Requirement: The owner's first key is a security key

`timber init` SHALL take only an `sk-ssh-ed25519@openssh.com` or an
`sk-ecdsa-sha2-nistp256@openssh.com` key, and SHALL refuse any other
type, saying that a person's key is a security key, since a key with no
touch signs only for a machine
(`timber-manages-every-key-of-every-principal`).

#### Scenario: An Ed25519 key with no touch

- **WHEN** `timber init --key host` runs with `host` an `ssh-ed25519` key
- **THEN** it exits 1 naming the key's type and saying that a person's key is a security key, and the ledger holds no entry

### Requirement: timber init asks for the owner's second key

`timber init` SHALL register a second security key of the owner in the
same run where `--second <file>` names one, by an entry that the first
key and the second key each sign. Where none is named, it SHALL answer
that one key signs as an owner and give the command that adds a second
(`a-trust-domain-keeps-two-keys-that-sign-as-an-owner`).

#### Scenario: Two keys in one run

- **WHEN** `timber init --key owner --second spare` runs on a host whose ledger holds no entry
- **THEN** the ledger holds two entries: the owner's first key, and `spare` registered as the owner's later key, signed by `owner` and by `spare`

#### Scenario: One key named

- **WHEN** `timber init --key owner` runs on a host whose ledger holds no entry
- **THEN** it exits 0, and its answer says that one key signs as an owner and names `timber keys add --security-key`

### Requirement: The local domain's ledger is a store of timber's state

The ledger SHALL be the store `ledger_local`, kept in
`stores/ledger_local/` of timber's state folder, opened through
weir-resident for the command's length, and SHALL keep its entries
across an opening. It SHALL never sync, and SHALL open with no backend
where an account's `host.toml` names a drive
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`).

#### Scenario: The ledger opened again

- **WHEN** `timber init` writes the domain's first entry and a later `timber keys` runs
- **THEN** the ledger is the folder `stores/ledger_local/` of timber's state folder, and `timber keys` reads the entry

#### Scenario: A host attached to an account

- **WHEN** an account's `host.toml` names the drive `d1` and `timber init` runs
- **THEN** `ledger_local` opens with no backend and opens no connection

### Requirement: A command that opens the ledger waits its turn

A command SHALL wait up to 30 seconds for the ledger that another
command holds, and then answer unreadable naming `ledger_local`.

#### Scenario: The ledger held past the wait

- **WHEN** one command holds `ledger_local` for longer than 30 seconds and `timber keys` runs
- **THEN** `timber keys` exits 3 naming `ledger_local`

### Requirement: The ledger's events are the published ledger schema

The Rust of the ledger's events SHALL be what weir's generator writes
from `stores/ledger/` of the pinned copy of `boomdrivedev/schemas`, and
a task tagged `check-static` SHALL fail, naming each file, where it
differs, is missing or names no version. timber SHALL define no ledger
format of its own
(`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema`).

#### Scenario: The generated events left behind the pin

- **WHEN** the pinned copy's `stores/ledger/` gains a property and the generated Rust is left as it was
- **THEN** the task fails naming the generated file that differs

### Requirement: timber writes only a ledger version the pinned copy marks stable

timber SHALL commit a ledger event only of a version that the pinned
copy's `marks.json` marks `stable`, and SHALL refuse a commit of any
other version whole, before the store takes it
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: The spoken versions

- **WHEN** the versions timber speaks of the ledger are read beside the pinned copy's `marks.json`
- **THEN** each spoken version is one that `marks.json` marks `stable`

### Requirement: The domain's digest is its first entry's leaf

The domain's digest SHALL be `sha256:` and the lowercase hex of the
leaf of the ledger's first entry, which every copy of the ledger
computes alike (`a-policy-pins-its-trust-domain-by-its-first-entry`).

#### Scenario: The digest read twice

- **WHEN** `timber init` answers the domain's digest and a later `timber keys --json` runs
- **THEN** both name the same digest, and it is the leaf of the ledger's entry 1

### Requirement: A principal's id is its first key event's leaf

A principal's id SHALL be `sha256:` and the lowercase hex of the leaf of
its first key event, and SHALL never change while its later keys are
registered and revoked (`principal`).

#### Scenario: A machine's id across its keys

- **WHEN** a machine's first key is registered, a later key of it is registered and its first key is revoked
- **THEN** `timber keys --json` names the machine by the leaf of its first key event throughout

### Requirement: Each key event names its principal's previous key event

Each key event but a principal's first SHALL name the leaf of its
principal's last key event before it, and a key event that names
another SHALL count for nothing
(`each-principals-key-events-form-their-own-chain`).

#### Scenario: An entry signed against an older key event

- **WHEN** an entry of the owner's key names a key event of the owner that a later one of the owner's follows
- **THEN** timber refuses it naming the owner's last key event, and the ledger holds what it held

### Requirement: A key event counts only with the domain's proof

timber SHALL check each entry of the ledger, in order from the first,
against the keys that stand at its place: the signatures its rule asks,
each an `sshsig` in `timber-key` over its message. An entry that fails
SHALL count for nothing and change no key's standing
(`a-key-event-counts-only-with-its-domains-proof`).

#### Scenario: An entry pushed with no owner's signature

- **WHEN** the ledger's store holds an entry that registers a machine's key, signed by a key that is not the owner's
- **THEN** `timber keys` answers that entry as counting for nothing, naming why, and lists no key of it

#### Scenario: An entry whose signature is not over its fields

- **WHEN** the ledger's store holds an entry whose signature verifies over a message of other fields
- **THEN** `timber keys` answers that entry as counting for nothing, naming the signature, and the domain's keys stand as before it

### Requirement: An entry is appended only after the head its signer read

timber SHALL append an entry only where the ledger's head is the one
that its signer read before signing, and SHALL refuse it otherwise,
naming the head, so that no entry is signed over a ledger that moved.

#### Scenario: The ledger moved while a key signed

- **WHEN** an entry is signed after reading head 3, and another entry is appended as 4 before it
- **THEN** the first entry is refused naming head 4, and the ledger holds 4 entries

### Requirement: The ledger holds no secret

The ledger SHALL hold public keys, signatures, names and digests alone,
and no private key, key handle, token or recovery code
(`every-member-sees-every-public-key-and-each-change`).

#### Scenario: After a domain and its keys

- **WHEN** `timber init` and `timber keys add` run with security keys and a machine's SSH key
- **THEN** no event of `ledger_local` holds the bytes of any key file that the commands were given, but its public key
