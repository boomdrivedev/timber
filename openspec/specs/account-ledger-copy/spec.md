# account-ledger-copy Specification

## Purpose
The host's copy of an account's ledger as timber keeps it: opened and
synced by the serving process, its signed head taken, and read through
weir's one reader, so that every check of a person's signature reads the
keys and the stores' heads that the account's ledger holds.

## Requirements

### Requirement: The serving process keeps a copy of each attached account's ledger

timber's serving process SHALL keep the host's copy of an account's
ledger, the store `ledger_<account>` in `ledger/<account>/` of timber's
state folder, since the cloud gives it back
(`a-history-that-only-its-host-holds-lives-in-the-data-folder`), for each
account whose `host.toml` attaches the host. It SHALL open a copy at the
first ask that needs it, and sync it for as long as it runs. It SHALL
write no event into a copy
(`each-account-has-one-ledger-of-its-keys-and-its-stores-heads`).

#### Scenario: A first ask opens the copy

- **WHEN** a host is attached to the account `acc_1`, and a command asks the serving process whose key signed a move
- **THEN** the state folder holds the copy in `ledger/acc_1/`, synced with the account's ledger, and the ledger takes no event from timber

#### Scenario: A host attached to no account

- **WHEN** no `host.toml` lies in the accounts folder, and a command asks the serving process for a key of the domain `sha256:4c1f…`
- **THEN** no copy of a ledger is opened, and the answer names that domain as one that the host holds no copy of

### Requirement: A copy in the state folder's stores is moved once

Where `stores/ledger_<account>/` of timber's state folder holds the copy of
an account's ledger, its first opening SHALL move it, whole, to
`ledger/<account>/`, with the last head that it took, and open it there. It
SHALL be moved as the host's own ledger is: never while a process holds it,
and over nothing.

#### Scenario: A copy kept before

- **WHEN** `stores/ledger_acc_1/` holds a copy that has taken a head, and a command asks for a key of that account's domain
- **THEN** the copy lies in `ledger/acc_1/` with the head it took, and `stores/` holds it no more

### Requirement: The copy's head is taken at a command's first ask

At a command's first ask of a copy, the serving process SHALL take the
ledger's newest signed head, and SHALL answer each ask of that command
from one read under the last head taken
(`a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took`). A
take that cannot reach the cloud SHALL leave the last head taken in use.
No timer SHALL take a head.

#### Scenario: A revocation reaches the next command

- **WHEN** the account's ledger takes the revocation of `casey`'s key after the copy's last take, and another command asks for that key
- **THEN** the answer names the key as revoked, with the entry that revoked it

#### Scenario: One read for a command

- **WHEN** a command asks who holds a key and then how an act of it stands, and the ledger takes the key's revocation between the two
- **THEN** both answers are read under one head, and the next command's name the revocation

#### Scenario: The cloud cannot be reached

- **WHEN** the copy took a head at entry 40, the cloud then cannot be reached, and a command asks for a key registered at entry 12
- **THEN** the answer is read under the head at entry 40

### Requirement: A head that does not extend the last is refused

A head that does not extend the last head the copy took SHALL make each
ask of the copy unreadable, naming the store, the head refused and
weir's words, until a take takes a head. No key SHALL be answered from
that copy meanwhile.

#### Scenario: A rewritten ledger

- **WHEN** the cloud answers a head of `ledger_acc_1` that does not extend the head the copy took, and a command asks for a key
- **THEN** the answer is unreadable naming `ledger_acc_1` and the head refused, and no key is answered

### Requirement: A copy that has taken no head is unreadable

An ask of a copy that has taken no head SHALL be unreadable, naming the
store and why no head was taken, and SHALL never be answered as a ledger
that holds no key (`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: A first opening with no cloud

- **WHEN** a host opens the copy of `ledger_acc_1` for the first time while the cloud cannot be reached, and a command asks for a key
- **THEN** the answer is unreadable naming `ledger_acc_1` and the cloud's failure, and not that no principal holds the key

### Requirement: The ledger is read through weir's one reader

timber SHALL read a copy of an account's ledger through weir's reader
alone, and SHALL hold no reading of its events of its own
(`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool`). A read that
weir refuses SHALL be unreadable, naming the entry and the event that
weir names, with its words.

#### Scenario: An event whose check fails

- **WHEN** the copy holds, at entry 7, a key event whose signature does not verify, and a command asks for any key
- **THEN** the answer is unreadable naming entry 7 and its event, with weir's words

### Requirement: An answer past an event timber does not know is unreadable

Where the read stops before an event that weir's reader does not know, an
answer that rests on entries before it alone SHALL stand, and any other
SHALL be unreadable, naming the entry and the event.

#### Scenario: A revocation could follow the unknown event

- **WHEN** the read stops before an unknown event at entry 50, no head up to it holds an act, and the act's standing is asked
- **THEN** the answer is unreadable naming entry 50 and the event

#### Scenario: An act settled before the unknown event

- **WHEN** the read stops before an unknown event at entry 50, and a head at entry 30 holds an act whose key was registered at entry 12 and not revoked before 30
- **THEN** the act counts for good at entry 30

### Requirement: A command asks the serving process for the ledger

A command SHALL read an account's ledger through the serving process,
starting it where none answers, and SHALL open no copy itself. Where the
process cannot be started or answers another version of the protocol, the
answer SHALL be unreadable, naming the ledger and why.

#### Scenario: No serving process

- **WHEN** no serving process runs on an attached host, and `timber apply prod` checks a person's move
- **THEN** the serving process is started, and the command reads the key from its answer

#### Scenario: A process that a newer timber started

- **WHEN** the serving process answers the protocol at another version, and a command needs a person's key
- **THEN** the command is unreadable naming the ledger and both versions

### Requirement: A command that checks no person's signature opens no ledger

A command SHALL ask for a ledger only once it holds a signature of a
person's form that no other signer of the policy made. A check of claims
that hosts and CI jobs signed SHALL open no ledger, whatever members the
policy lists.

#### Scenario: A CI job's publish

- **WHEN** the policy lists `casey` by a principal's id, and a CI job, which holds no copy of a ledger, publishes a version and checks `main`'s provenance
- **THEN** the publish is recorded, and no ledger is asked for

### Requirement: A pinned domain the host holds no ledger of is unreadable

A check that needs a pinned domain's keys SHALL find the domain among the
host's own, `ledger_local`, and the copy of each account that a
`host.toml` attaches. Where none has that first entry, the check SHALL be
unreadable, naming the signer, the root and the domain, and SHALL never
say that no one signed.

#### Scenario: A policy that pins another account

- **WHEN** `[roots.acme]` pins `sha256:4c1f…`, the host's one account has a ledger whose first entry is `sha256:77aa…`, and a move `casey` signed is checked
- **THEN** the check is unreadable naming `casey`, `acme` and `sha256:4c1f…`

#### Scenario: A CI job

- **WHEN** a CI job applies an installation whose channel's head is a person's move
- **THEN** the apply is unreadable naming the signer, the root and the domain, and the target is asked nothing

### Requirement: The policy's move needs no copy of the pinned domain's ledger

On a host with no copy of a pinned domain's ledger, a check of the policy's
move by a key SHALL count it by the policy alone, and warn (`move-checks`).
Where a `host.toml` does not read, the check SHALL be unreadable, since that
file can attach the domain's account.

#### Scenario: A host that no account attaches

- **WHEN** a host with no `host.toml` applies a move of `beta` that a listed `ssh` key signed, and the policy pins an account's domain
- **THEN** the move counts by the policy, and the answer warns that a revocation of the key can't be seen

#### Scenario: A host.toml that does not read

- **WHEN** the host's one `host.toml` is no table, and the same move is applied
- **THEN** the apply is unreadable naming the domain, and the target is asked nothing

### Requirement: Each head of an account's ledger is checked by timber

A head of an account's ledger SHALL hold an act only where its checkpoint is
a note of its store's origin whose size and root are the entry's, signed by a
key that the ledger holds for the host that the entry names, registered
before the head and not revoked before it. Any other head SHALL hold nothing
(`store-heads`).

#### Scenario: A head by its host's key

- **WHEN** `hst-a`'s key is registered at entry 4, and a head that names `hst-a` at entry 9 is signed by it
- **THEN** the head holds each act of the store's own tree up to its size

#### Scenario: A head by another host's key

- **WHEN** a head names `hst-a`, and the key of `hst-b` signed it
- **THEN** the head holds nothing

#### Scenario: A key registered after the head

- **WHEN** a head that names `hst-a` is at entry 4, and `hst-a`'s key is registered at entry 9
- **THEN** the head holds nothing

### Requirement: An hourly head is checked by the keys of the cloud's heads

A head that a store's object wrote, which names no host, SHALL hold an act
only where a key that the cloud lists for its heads signed its checkpoint.
A head by any other key SHALL hold nothing, and the answer SHALL name that
key by its fingerprint, the key's id in the signed note.

#### Scenario: An hourly head

- **WHEN** the cloud lists one key, and the ledger's hourly head of `timber_d1` at size 41 verifies by it
- **THEN** it holds each act of the store's own tree up to 41

#### Scenario: A head by a key that the list does not hold

- **WHEN** an hourly head that reaches the act is by a key that the cloud does not list
- **THEN** the head holds nothing, and the answer names the key by its fingerprint

### Requirement: The cloud lists the keys of its heads

The keys SHALL be read from the account's cloud where the ledger holds an
hourly head: the current key first and each earlier one after it, a line
each, one line or several. An answer with a line that does not read SHALL be
no list. The last list read SHALL serve while no other can be read. Where
none was read, an act that such a head reaches SHALL be unreadable naming
why, and never answered as one that waits.

#### Scenario: A list of one line, and of several

- **WHEN** the cloud answers one line, or two
- **THEN** the first line's key is the current one, and the second's an earlier one

#### Scenario: An answer that is no list

- **WHEN** the cloud answers two lines, and the second is no key
- **THEN** the last list read serves, and where none was read, an act that an hourly head reaches is unreadable naming the line

#### Scenario: A list never read

- **WHEN** the serving process has read no list, the cloud is out of reach, and an hourly head reaches the act
- **THEN** the act's standing is unreadable naming the head's entry

### Requirement: A later key's head ends each earlier key

Once a head by a later key of the cloud's list stands in the ledger,
whichever store's it is, no hourly head after it SHALL count by an earlier
key, and each head before it SHALL go on counting. The ledger's order alone
SHALL decide it, never a time.

#### Scenario: Heads by an earlier key and then by the current one

- **WHEN** the cloud lists two keys, the hourly head at entry 9 is by the earlier one, and the one at entry 12 is by the current one
- **THEN** both count, each by its own key

#### Scenario: A head by an earlier key after one by a later

- **WHEN** the ledger then takes an hourly head at entry 15 by the earlier key
- **THEN** the head at entry 15 holds nothing, and those at 9 and 12 go on counting
