# store-heads Specification

## Purpose
timber's store's signed head in the host's trust domain's ledger: when
timber writes it, its event, checkpoint, origin, signer and host, the
cases that write none, its count in the ledger, and `timber ledger
stores`.

## Requirements

### Requirement: A head is written after each write to timber's store

After each write to timber's store for a drive, a publish, a report, a
promotion, a member's signed move, a refusal, a declared policy or a
signed one, timber SHALL write the store's head into the host's trust
domain's ledger, so no hour passes in which the head moved and the ledger
did not take it (`each-store-writes-its-signed-head-into-the-ledger`). It
SHALL write none where the ledger's newest head of the store is of the
store's own tree at that size or larger.

#### Scenario: A publish

- **WHEN** a host whose signer is a standing key of the machine `delta` publishes `0.2.0` of `lib` in the drive `local`
- **THEN** the ledger's last entry is the head of `timber_local` at the size of its log after the publish

#### Scenario: A member's signed move

- **WHEN** `timber promote --signed` appends a move a member signed to `stable`'s chain in the drive `d1`
- **THEN** the ledger's last entry is the head of `timber_d1` at the size of its log after the append

#### Scenario: A refusal

- **WHEN** a publish is refused and its refusal is recorded, and no command runs for two hours after it
- **THEN** the ledger holds the head of the store at the size of its log after the refusal

#### Scenario: A write that moves nothing

- **WHEN** a report already held is recorded again, and the store holds the events it held
- **THEN** the ledger takes no entry

#### Scenario: A store begun anew

- **WHEN** the ledger's newest head of `timber_local` is at size 500, the store's folder was deleted, and a publish is recorded as the new store's event 1
- **THEN** the ledger's last entry is the head of the new store at size 1

### Requirement: Each head is a v1.HeadWritten

Each head SHALL be one `v1.HeadWritten` of the pinned published set,
naming the store `timber`, its drive, the host, the size, the root, the
checkpoint and the moment it was written. timber SHALL write no
`v1.HourlyHeadWritten`, the store's object's in the cloud
(`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema`).

#### Scenario: The entry's fields

- **WHEN** the head of `timber_local` at size 12 is written
- **THEN** the entry is a `v1.HeadWritten` whose `store` is `timber`, whose `drive` is `local`, whose `size` is 12, and whose `root` is the checkpoint's root

### Requirement: A store's head is its log's size and root

A store's head SHALL have as its size the number of events in the
store's log, and as its root the RFC 9162 root of the tree over each
event's leaf in the family's one form, in the log's order, written in
base64 with its padding; a store with no event SHALL have no head
(`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`).

#### Scenario: The root a verifier computes

- **WHEN** the head of a store of three events is written
- **THEN** its size is 3, and its root is the root that the check of a drive's export computes at size 3 over the same three events

### Requirement: A head's checkpoint is a signed note of its store's origin

A head's checkpoint SHALL be a C2SP checkpoint, its origin, size and
root each on a line, in a C2SP signed note with one Ed25519 signature
under the key name that is its origin. The origin SHALL be
`boomdrive.dev/timber/<drive>`, and `boomdrive.dev/timber/local/<host>`
for the drive `local`.

#### Scenario: A drive of the host

- **WHEN** the head of `timber_d1` at size 3 is written
- **THEN** its checkpoint's first lines are `boomdrive.dev/timber/d1`, `3` and the root, and its one signature is under `boomdrive.dev/timber/d1`

#### Scenario: The drive local

- **WHEN** the head of `timber_local` is written by a host named `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** its checkpoint's origin is `boomdrive.dev/timber/local/hst-21fe31dfa154a261626bf854046fd227`

### Requirement: The host's machine key signs each head

The host's signer, the key that `[signing]` names or the given host
key, SHALL sign each head, and a head SHALL be written only where the
signer's public half is a standing `ssh-ed25519` key of a machine of
the domain; otherwise the act's answer SHALL warn, naming the key's
fingerprint and `timber keys add --machine`
(`only-an-owner-adds-or-revokes-a-machines-key`).

#### Scenario: A host whose key is a machine's

- **WHEN** the host's signer's public half is the standing key of the machine `delta`, and a publish is recorded
- **THEN** the head's checkpoint verifies under that key

#### Scenario: A host whose key no machine holds

- **WHEN** the domain holds no machine whose standing key is the host's signer's, and a publish is recorded
- **THEN** the ledger takes no entry, the publish answers as it would, and its answer warns naming the key's fingerprint and `timber keys add --machine`

#### Scenario: A revoked machine key

- **WHEN** the machine `delta`'s key was revoked, and the host signing with it records a publish
- **THEN** the ledger takes no entry, and the answer warns naming the key

### Requirement: A head names its host by its signing key

A head's host SHALL be `hst-` and the first 32 hexadecimal digits, in
lower case, of the SHA-256 of the 32 bytes of its signing key's
public half, the form in which the cloud names a host by its key.

#### Scenario: The host of a head

- **WHEN** a head is signed by an `ssh-ed25519` key whose public half's SHA-256 begins `21fe31dfa154a261626bf854046fd227`
- **THEN** the entry's `host` is `hst-21fe31dfa154a261626bf854046fd227`

### Requirement: A host with no trust domain writes no head

Where the host holds no trust domain, its ledger holding no entry,
timber SHALL write no head, warn of none and make no store
`ledger_local`. Where a key entry of its ledger fails a check, timber
SHALL write no head and warn, naming the entry.

#### Scenario: A host where timber init never ran

- **WHEN** a host whose data folder holds no `ledger/host/` publishes a version
- **THEN** the publish answers as it would with no warning, and no `ledger/host/` is made

#### Scenario: A ledger with a key entry that fails a check

- **WHEN** entry 2 of the host's ledger fails a check, and the host publishes a version
- **THEN** the publish answers as it would, with a warning that names entry 2, and the ledger holds what it held

### Requirement: A host that attached writes no head into its ledger

Where an account's `host.toml` is in flume's configuration folder,
timber SHALL write no head into the host's ledger, which its earliest
attach froze, and the act's answer SHALL warn that the head waits for
the account's ledger
(`a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen`).

#### Scenario: A host attached to an account

- **WHEN** an account's `host.toml` is on a host that holds a trust domain, and a publish is recorded for the drive `local`
- **THEN** the ledger takes no entry, and the answer warns that the host's ledger takes no entry after its attach

### Requirement: A head that cannot be written leaves the act as recorded

A head that cannot be written SHALL leave the act recorded and its exit
as it would be; the act's answer SHALL carry a warning that names why,
and the next write SHALL write the head that covers it.

#### Scenario: The ledger held past the wait

- **WHEN** another process holds `ledger_local` for longer than 30 seconds while a publish is recorded, and a second publish is recorded after it lets go
- **THEN** the first publish exits 0 and warns naming `ledger_local`, and the ledger's one new entry is the head at the size after the second publish

### Requirement: A head signed by no host key is none

Where the host's signer is a key in a key service or a workflow
identity, timber SHALL write no head, and the act's answer SHALL warn
that only an `ssh-ed25519` host key signs a store's head.

#### Scenario: A key service's key

- **WHEN** the file's `[signing]` names `kms` with a key ARN, and a publish is recorded on a host that holds a trust domain
- **THEN** the ledger takes no entry, and the answer warns that only an `ssh-ed25519` host key signs a store's head

### Requirement: A head counts only by its checkpoint and its signer

The core SHALL count a head entry only where its checkpoint is a signed
note of its store's origin whose size and root are the entry's, signed
by a key standing for a machine at the entry's place; any other head
SHALL count for nothing, with why. This is the rule of a host's own ledger;
an account's ledger has its own signers of a head (`account-ledger-copy`).

#### Scenario: A checkpoint of another root

- **WHEN** the ledger holds a head whose checkpoint's root is not the entry's root
- **THEN** the head counts for nothing, naming the root

#### Scenario: A key revoked before the head

- **WHEN** the ledger holds a head signed by a machine key that an earlier entry revoked
- **THEN** the head counts for nothing, naming the revocation's entry

### Requirement: A head that was not checked holds nothing

Whoever reads a store's head checks its signature. timber SHALL check each
head of a ledger, a computer's own or an account's, before the head holds any
act, and a head that was not checked SHALL hold nothing. A ledger that holds
a head says who wrote it, and proves nothing of its signature
(`each-store-writes-its-signed-head-into-the-ledger`).

#### Scenario: A head whose signature does not verify

- **WHEN** a ledger holds a head over `chuck`'s move whose checkpoint verifies by no key that signs that store's heads
- **THEN** the head holds nothing, and the move waits for one that does

### Requirement: Only a head that counts holds an act

An act SHALL count for good only by a head that counts and that is of the
store's own tree (`act-standing`), and any other head SHALL leave each act under it as it stood
(`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`).

#### Scenario: A move under a head that does not count

- **WHEN** the owner's signed move waits in the drive `local`, and the ledger then takes a head over it whose checkpoint no key signed
- **THEN** the move still waits, and the channel's name does not move

### Requirement: timber ledger stores lists each store's newest head

`timber ledger stores` SHALL list each store and drive whose head the
ledger holds and counts: the store, its drive, its newest head's size
and root, its entry, when it was written and the machine that signed
it; and each head that counts for nothing, with why. It SHALL bind
nothing and write nothing.

#### Scenario: Two drives

- **WHEN** the ledger holds two heads of `timber_local` and one of `timber_d1`, each signed by `delta`, and `timber ledger stores` runs
- **THEN** it prints the domain's digest, then one line for `timber` in `local` at the newer head's size, root, entry and time, signed by `delta`, and one for `timber` in `d1`, and exits 0

#### Scenario: A head that counts for nothing

- **WHEN** the ledger holds a head whose checkpoint is signed by no machine's key, and `timber ledger stores` runs
- **THEN** it prints that entry as counting for nothing, with why

### Requirement: timber ledger stores answers as JSON on request

`timber ledger stores --json` SHALL answer the domain's digest and each
store's newest head with its store, drive, size, root, entry, time and
machine, and each head that counts for nothing with its entry and why,
as one JSON document.

#### Scenario: One head as JSON

- **WHEN** the ledger holds one head of `timber_local` and `timber ledger stores --json` runs
- **THEN** it prints one JSON document naming the domain, and one store `timber` in `local` with the head's size, root, entry, time and machine

### Requirement: timber ledger stores with no domain is absent

`timber ledger stores` on a host whose ledger holds no entry SHALL
answer absent, naming `timber init`, and exit 4.

#### Scenario: No domain

- **WHEN** `timber ledger stores` runs on a host where `timber init` never ran
- **THEN** it exits 4 naming `timber init`, and no `ledger/host/` is made
