# store-heads Specification

## Purpose
timber's store's signed head in the host's trust domain's ledger: when
timber writes it, its event, checkpoint, origin, signer and host, the
cases that write none, its count in the ledger, and `timber ledger
stores`; and the head of another tool's store, which timber checks, signs
and writes.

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

### Requirement: No timer writes a head

timber SHALL write a head of its store only after a write to that store, and
its serving process SHALL write none by a timer
(`each-store-writes-its-signed-head-into-the-ledger`).

#### Scenario: A store that nobody writes to

- **WHEN** the serving process answers for two hours and nothing is written to `timber_local`
- **THEN** the ledger takes no head of `timber_local` in that time

### Requirement: Each head is a v1.HeadWritten

Each head SHALL be one `v1.HeadWritten` of the pinned published set,
naming the store `timber`, its drive, the host, the size, the root, the
checkpoint and the moment it was written. Its `writtenBy` SHALL be the host,
and timber SHALL write none that names the cloud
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
fingerprint and `timber init --key`, which registers it
(`only-an-owner-adds-or-revokes-a-machines-key`).

#### Scenario: A host whose key is a machine's

- **WHEN** the host's signer's public half is the standing key of the machine `delta`, and a publish is recorded
- **THEN** the head's checkpoint verifies under that key

#### Scenario: A host whose key no machine holds

- **WHEN** the domain holds no machine whose standing key is the host's signer's, and a publish is recorded
- **THEN** the ledger takes no entry, the publish answers as it would, and its answer warns naming the key's fingerprint and `timber init --key`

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

### Requirement: timber signs the head of another tool's store

timber SHALL take the size and the root of another tool's store on the same
computer, sign its head with the computer's machine key, and write it into
the host's ledger as one `v1.HeadWritten`
(`a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself`).
So timber alone holds that key and signs with it, as the computer's word
that its store stands there
(`timber-signs-only-what-its-own-party-observed`).

#### Scenario: A yes, its head and a revocation

- **WHEN** the owner's key signs a yes in Rollway's store, timber takes the store's head over it, and the key is then revoked
- **THEN** the yes counts for good at the head's entry

#### Scenario: A yes with no head before the revocation

- **WHEN** the owner's key signs a yes in Rollway's store, the key is revoked, and timber then takes the head over the yes
- **THEN** the yes does not count

### Requirement: A tool gives no text to sign

timber SHALL make a given head's checkpoint itself, from the store, its
drive, its size and its root. A request that holds a checkpoint, a
signature or any other field SHALL be `unreadable`.

#### Scenario: A head with a checkpoint

- **WHEN** a tool gives a head with the field `checkpoint`
- **THEN** the answer is `unreadable`, and nothing is signed

### Requirement: A given head is checked before it is signed

Before it signs, timber SHALL check that the store is not its own, that the
store and the drive are named in the form of a ledger's entry, that the root
is 32 bytes, that the host's own key stands for a machine of the domain, and
that the head goes on from the last one. Any other head SHALL be refused
with why, nothing SHALL be signed, and the ledger SHALL hold what it held.

#### Scenario: A name of another form

- **WHEN** a tool gives a head whose drive is `local/hst-0`
- **THEN** it is refused, saying that it names no drive

#### Scenario: A revoked key

- **WHEN** entry 4 revoked the host's machine key, and a tool gives a head
- **THEN** it is refused, naming entry 4 and `timber keys add --machine`

#### Scenario: A key that is no machine's

- **WHEN** the key that the host signs with stands for no machine of the domain, and a tool gives a head
- **THEN** it is refused, naming that key and `timber init --key`

### Requirement: A given head goes on from the last one of its store

Where the ledger holds a head of the store in its drive, a given head
SHALL be larger, and SHALL carry the subtrees up to a size of the newest
one or before and each event after it, from which weir's tree gives both
roots. timber SHALL keep none of the events. A refusal SHALL name the
newest head's entry, size and root.

#### Scenario: A head with its events

- **WHEN** the ledger holds Rollway's head at size 12, and a tool gives the head at size 15 with the subtrees at 12 and events 13 to 15
- **THEN** it is written

#### Scenario: A head with no event

- **WHEN** the ledger holds Rollway's head at size 12, and a tool gives the head at size 15 with no event
- **THEN** it is refused, and `last` names the head at size 12

#### Scenario: A rewritten store

- **WHEN** the ledger holds Rollway's head at size 12, and a tool gives a head at size 15 of a tree whose first 12 events are others
- **THEN** it is refused, saying that it does not go on from the last head

### Requirement: A store's first head is held to what comes with it

A store's first head SHALL be held to the subtrees and events that come with
it, and one that comes with none SHALL be taken as it is given: timber then
writes what the tool says, and an act counts by it only where the store's own
tree has its root at its size.

#### Scenario: A first head whose events give another root

- **WHEN** the ledger holds no head of Rollway's, and a tool gives one at size 3 with events that give another root there
- **THEN** it is refused, and nothing is signed

#### Scenario: A first head with no event

- **WHEN** the ledger holds no head of Rollway's, and a tool gives one at size 3 with no event
- **THEN** it is written as it is given

### Requirement: A given head that the ledger holds is written once

Where the ledger holds a head that counts, of the store and drive at the
given size and root, timber SHALL answer its entry and write none. Two
tools that give a head at once SHALL each be answered by its own entry.

#### Scenario: The same head twice

- **WHEN** a tool gives the head at size 12 twice
- **THEN** both answers name one entry, and the second says that it wrote none

#### Scenario: Two tools at once

- **WHEN** Boom and Rollway each give a head at the same moment
- **THEN** the ledger holds both, one after the other

### Requirement: A head is given on the socket or by the command

The serving process SHALL take a head as `store_head` on
`drive-store.sock` from protocol 13 on, and `timber ledger head
--json` SHALL take it from standard input where none runs, with the same document
(`every-record-is-readable-with-no-timber-process-running`).

#### Scenario: A process and none

- **WHEN** a tool gives a head on the socket, the process ends, and the tool gives the same head to the command
- **THEN** both documents name the entry that holds it

### Requirement: A given head that is not taken is a warning to its tool

Where timber did not take a head, its answer SHALL say in `warning` that
the head is not in the ledger, and why, so the tool's own act stands and
the next head that timber takes covers it. Where the host has no ledger,
the answer SHALL be `absent`, naming `timber init`, with no warning.

#### Scenario: An attached host

- **WHEN** an account's `host.toml` is on the host, and a tool gives a head
- **THEN** the answer is `refused`, and its warning says that the ledger takes no entry after its attach

#### Scenario: No ledger

- **WHEN** a tool gives a head on a host where `timber init` never ran
- **THEN** the answer is `absent`, the command exits 4, and no `ledger/host/` is made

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
