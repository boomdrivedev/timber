# domain-ledger Specification

## Purpose
The trust domain's ledger as timber's store `ledger_local`: its schema,
the cloud's published one at a pinned commit, the Rust that weir writes
from it, its folder and its opening in timber's data, and each entry's
leaf.

## Requirements

### Requirement: The ledger's schema is the cloud's published one

The ledger SHALL take the `ledger` schema that Boomdrive Cloud defines
and publishes, `stores/ledger/` of the commit of `boomdrivedev/schemas`
that the shell pins and names in `TIMBER_PUBLISHED_SCHEMAS`, and
timber's repository SHALL hold no schema of the ledger
(`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`,
`timbers-ledger-is-one-object-for-each-account`).

#### Scenario: The schema's one copy

- **WHEN** the repository's tree and the shell's `TIMBER_PUBLISHED_SCHEMAS` are read
- **THEN** the variable names the pinned commit's folder, whose `stores/ledger/` holds the schema, and the tree holds no schema of the ledger

### Requirement: The owner's entries hold a security key or a plain SSH key

timber SHALL write each entry of an owner's key as `v1.LocalDomainMade`,
`v1.LocalOwnerKeyRegistered` or `v1.LocalOwnerKeyRevoked`, whose key is
a security key or a plain SSH key
(`timbers-ledger-is-one-object-for-each-account`,
`timbers-key-store-decides-which-key-signs`).

#### Scenario: A plain key in the ledger

- **WHEN** `timber init --key <file>` makes a domain, the file's public half an `ssh-ed25519` key
- **THEN** entry 1 of `ledger_local` is a `v1.LocalDomainMade` that holds that key

### Requirement: The ledger has one version

timber SHALL read and write each event of the ledger in the schema's one
version, and SHALL refuse a ledger that holds an event the schema does not
name
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: An event of another version

- **WHEN** `ledger_local` holds a `v4.LocalDomainMade` at entry 1, and it is read
- **THEN** the ledger is unreadable, naming entry 1 and the event

### Requirement: An event says who stands for it in one field

The ledger's commit SHALL refuse an event that lacks the field that says who
stands for it, `vouchedBy`, `givenBy`, `writtenBy` or `removedBy`, one whose
kind is none, one that lacks a property of its kind, and one that holds a
property that its kind lacks.

#### Scenario: Two kinds mixed

- **WHEN** a `v1.HeadWritten` whose `writtenBy` is the kind `cloud` with a `host` is committed
- **THEN** the commit is refused, and the store takes nothing of it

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
in `ledger/host/` of timber's data folder, since the host holds its only
copy (`a-history-that-only-its-host-holds-lives-in-the-data-folder`). It
SHALL be opened through weir-resident, keep its entries across an opening
and never sync, whatever drive a command or `TIMBER_DRIVE` names
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`).

#### Scenario: The ledger opened again

- **WHEN** `timber init --key <file>` makes a domain with `TIMBER_DRIVE=d1`, and the same command runs again
- **THEN** the store is the folder `ledger/host/stores/ledger_local/` of timber's data folder, timber's state folder holds no ledger, the second run reads the first entry, and no store `ledger_d1` is made

### Requirement: A ledger in the state folder is moved to the data folder once

Where `stores/ledger_local/` of timber's state folder holds the ledger, its
first opening SHALL move it, whole, to its place in the data folder, and
open it there. The move SHALL wait, as an opening does, while a process
holds the store, and SHALL write over nothing: a ledger in both places
SHALL be unreadable naming both, each left as it was. Making a binding
SHALL move nothing
(`a-history-that-only-its-host-holds-lives-in-the-data-folder`).

#### Scenario: A domain made before

- **WHEN** the state folder's `stores/ledger_local/` holds a domain of two entries, and `timber keys` runs
- **THEN** it lists that domain, the data folder's `ledger/host/` holds both entries, and the state folder holds the ledger no more

#### Scenario: A ledger in each place

- **WHEN** both folders hold a ledger, and `timber keys` runs
- **THEN** it is unreadable naming both folders, and neither is changed

#### Scenario: Two file systems

- **WHEN** the data folder lies on another file system than the state folder's ledger
- **THEN** the ledger is copied whole beside its new place, renamed into it, and only then taken from the state folder

### Requirement: A move of the ledger that was cut short is finished

A move of the ledger between folders that ended part way SHALL be finished
by the next opening, where the copy in the new place carries the move's mark
and holds the same files. Two commands that open the ledger at once SHALL
move it once.

#### Scenario: A move cut short

- **WHEN** a command ended after the copy was renamed into its new place and before the state folder's ledger was taken away, and `timber keys` runs
- **THEN** the move is finished, the domain is listed, and the state folder holds the ledger no more

### Requirement: A command opens the ledger alone and waits its turn

A command SHALL open `ledger_local` alone, with no backend, for its own
length, SHALL wait up to 30 seconds for the store that another process
holds, and SHALL then answer unreadable naming `ledger_local`.

#### Scenario: The ledger held past the wait

- **WHEN** one process holds `ledger_local` for longer than 30 seconds and `timber init --key <file>` runs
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

### Requirement: A public key is no secret in the ledger

timber SHALL name to weir's check of a commit each field of the pinned
set's events that holds a public key, a passkey's credential, a signature,
a nonce, a tree's root or a head's checkpoint, so none is refused as a
secret. It SHALL find each such field that has a shared type of the schema
by that type
(`every-member-sees-every-public-key-and-each-change`).

#### Scenario: Every published example is taken

- **WHEN** each example of each event of the pinned set is committed to `ledger_local`
- **THEN** the store takes each one

### Requirement: A secret in a public field of the ledger is refused

timber SHALL refuse every form of secret but a mixed run in a field that
holds what is public, naming the field and never its value
(`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A private key in the place of a public one

- **WHEN** an event whose `key` holds a private key's text is committed to `ledger_local`
- **THEN** the commit is refused as holding a secret in `/key`, the refusal repeats none of the text, and the store holds nothing of it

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
holds an act SHALL be the first of the act's store and drive that counts
(`store-heads`), whose size is at least the act's number, and which is of
the store's own tree (`act-standing`).

#### Scenario: A head beside key events

- **WHEN** `ledger_local` holds the owner's key at entry 1, a machine's at entry 2, a head of `timber` in `local` at size 5 that the machine's key signed at entry 3, and the revocation of that key at entry 4
- **THEN** an act numbered 5 that the key signed counts for good at entry 3, and one numbered 6 counts for nothing, naming entry 4

#### Scenario: Only a counted head

- **WHEN** `ledger_local` holds a head of `timber` in `local` at size 5 whose checkpoint no machine's standing key signed, and no other head
- **THEN** an act numbered 5 waits, and counts for nothing once its key is revoked

#### Scenario: Keys unchanged

- **WHEN** `timber keys` lists a ledger that holds a store's head between two key events
- **THEN** it lists the keys that it lists without the head

### Requirement: A store's head is a v1.HeadWritten of the ledger

timber SHALL write a store's head into `ledger_local` as the published
`v1.HeadWritten`, each field as the head holds it and its `writtenBy` the
host, and SHALL read each `v1.HeadWritten` that a host wrote back as that
head, its checkpoint byte for byte
(`a-local-trust-domains-ledger-takes-the-clouds-one-ledger-schema`). The
ledger SHALL refuse a head whose `writtenBy` is the cloud, and one that it
holds already SHALL count for nothing and refuse nothing.

#### Scenario: A head by the cloud

- **WHEN** a `v1.HeadWritten` whose `writtenBy` is the cloud is committed to `ledger_local`
- **THEN** the commit is refused naming `/writtenBy/is`

#### Scenario: The first head of a store that started over

- **WHEN** a `v1.HeadWritten` that a host wrote names in `startedOverFrom` the size and root of its store's head before
- **THEN** it reads back as the head that it is without that field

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

A read of `ledger_local` on a host whose data folder holds no
`ledger/host/`, and whose state folder keeps no last head of it, SHALL
answer no entry and make no folder; only an append SHALL make the store.

#### Scenario: A read on a fresh host

- **WHEN** the ledger is read on a host whose data folder holds no `ledger/host/` and whose state folder holds no `last-head.json`
- **THEN** it answers no entry, and no `ledger/host/` is made

### Requirement: timber gives every entry of the host's own ledger, whole

timber SHALL give a tool on the same computer that asks every entry of
`ledger_local` from the first, as the store's log holds it: its number,
parent, name, fields, client and session. Where a key entry fails a
check, the answer SHALL be `unreadable`, naming the entry, and give none
(`a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself`).

#### Scenario: A line for each entry

- **WHEN** a person runs `timber ledger entries`
- **THEN** it prints a line for each entry with its number, its name, its time and its leaf

#### Scenario: A ledger with a security key and one with a plain key

- **WHEN** a ledger's first entry holds a security key, or a plain one, and a tool asks for its entries
- **THEN** it reads every entry from number 1 in order, and the leaf that it computes from each is the store's own

#### Scenario: A key entry that fails a check

- **WHEN** entry 2 registers a key that no standing owner key signed for, and a tool asks for the entries
- **THEN** the answer is `unreadable`, naming entry 2, why, that a backup of timber's data folder brings the ledger back, and that a person then revokes again each key that they revoked since that backup was made

#### Scenario: A head that is not proved

- **WHEN** entry 2 is a store's head that no machine's standing key signed, and a tool asks for the entries
- **THEN** entry 2 is given as written with the rest

### Requirement: A part of the ledger is never given as the whole

Where the number or the tree's root of the entries that the log gives is
not that of the store's head, or the log numbers an entry below 0, the
answer to `ledger` SHALL be `unreadable` and give no entry.

#### Scenario: A log that lacks an entry

- **WHEN** the log gives 4 entries and the store's head is at 2, and a tool asks for the entries
- **THEN** the answer is `unreadable`, saying that the log gives 4 entries and the store's head is at 2

### Requirement: The ledger is read from its log

timber SHALL read the entries of `ledger_local`, for each decision and for
each tool that asks, from the store's log, whose events the store's head
covers, and from no table of the store.

#### Scenario: A table that lacks an entry

- **WHEN** the log holds 2 entries, the store's table of entries lacks the second, and the ledger is read
- **THEN** both entries are read

### Requirement: A ledger that lost its end is refused

timber SHALL keep the first entry's digest, the size and the tree's root of
`ledger_local`, as it last read or wrote it, in `ledger/host/last-head.json`
of its state folder. Where the entries do not give that root at that size, each
read and each append SHALL be `unreadable`, and an append SHALL write nothing.
A ledger that goes on from there SHALL be taken, and its head kept
(`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`).

#### Scenario: An older backup put back

- **WHEN** entry 5 revokes a key, and a backup of the ledger's folder that was made at entry 4 is put back
- **THEN** the ledger is `unreadable`, saying that it ends at entry 4 and that entry 5 is missing, and the key signs nothing that counts

#### Scenario: Entries after the last head

- **WHEN** a process ends after it wrote entry 5 and before it kept the head, and the ledger is read again
- **THEN** its 5 entries are read, and the head at entry 5 is kept

#### Scenario: A new ledger

- **WHEN** a person moves `ledger/host/` of the data folder away, and `timber init --key <file>` runs
- **THEN** a new ledger begins, and its head is kept in the place of the old one's

#### Scenario: A last head that does not read

- **WHEN** `last-head.json` is there and does not read
- **THEN** the ledger is `unreadable`, naming the file

### Requirement: Only a last head that is not there counts as none kept

timber SHALL hold that no last head is kept only where `last-head.json` is not
there, or where a file stands in the place of a folder on the way to it, below
which nothing can lie. For every other error of the read, such as a missing
permission or a folder in the file's place, the ledger SHALL be `unreadable`,
naming the file, whether the ledger is there or gone.

#### Scenario: A first ledger beside a state folder that cannot be used

- **WHEN** a file stands in the place of the folder `ledger/` of the state folder, the computer has no ledger, and a first entry is appended
- **THEN** the ledger begins, and the append says that the last head could not be kept

#### Scenario: A ledger beside a state folder that cannot be used

- **WHEN** the ledger holds an entry, a file stands in the place of the folder `ledger/` of the state folder, and the ledger is read
- **THEN** its entry is read, and the read says that no head was kept and that the last head could not be kept

#### Scenario: A last head that may not be read

- **WHEN** `last-head.json` is there and timber has no permission to read it, or a folder stands in its place
- **THEN** each read and each append is `unreadable`, naming the file, and no ledger begins

### Requirement: A last head is kept once each entry up to it is taken

timber SHALL keep a head of `ledger_local` as its last only where each entry up
to it passes its checks, on a read and on an append.

#### Scenario: An entry that fails its check

- **WHEN** the ledger was last read at entry 4, entry 5 fails its check, and a backup that was made at entry 4 is put back
- **THEN** the ledger is `unreadable` naming entry 5 while it holds it, and the backup is taken

### Requirement: A refusal of a ledger that lost its end says what to do

The refusal SHALL name what is missing, the folder that a backup brings back,
and the file that a person moves away to have the ledger taken as it is. It
SHALL say that they then revoke again each key that they revoked since that
backup was made (`a-key-the-ledger-has-held-is-never-registered-in-it-again`).

#### Scenario: What a refusal names

- **WHEN** a ledger that was last read at entry 5 is put back at entry 4, and `timber keys` runs
- **THEN** it exits 3 naming entry 5, the data folder's `ledger/host/`, `last-head.json` and the keys to revoke again

### Requirement: A computer that kept no last head says so once

Where the ledger holds entries and `last-head.json` is not there, timber SHALL
take the ledger, keep its head, and say once that it had kept none and that a
person who put the ledger back from a backup revokes again each key that they
revoked since. Where the head cannot be written, timber SHALL say so and fail
neither the read nor the append.

#### Scenario: An emptied state folder

- **WHEN** timber's state folder is emptied, and the ledger is read twice
- **THEN** both reads give its entries, and the first alone says that no head was kept

### Requirement: Whoever asks hears what the ledger tells

What the ledger tells a person and that refuses nothing SHALL be given with the
answer, once. A command SHALL give it on standard error, or, with `--json`, in
the `warnings` of its document of the entries, of the key that signs or of a
given head. The serving process SHALL give it in the `warnings` of each
document on `drive-store.sock`, and on the page that a person opened.

#### Scenario: A tool asks through the serving process

- **WHEN** `last-head.json` is not there, and a tool asks the question `ledger` on the socket twice
- **THEN** both answers give the entries, and the first alone says in `warnings` that no head was kept

### Requirement: An answer with no place for words leaves them to the next

Where a served layout or a `status.json` reads a ledger with no last head kept,
the serving process SHALL keep none and say nothing, so the next answer that
gives such words says it.

#### Scenario: An answer that no person reads

- **WHEN** `last-head.json` is not there, a package manager reads a served layout, and a person then opens the repository's page
- **THEN** the page says that no head was kept

### Requirement: The serving process and the command give one document

The serving process SHALL answer the questions `ledger` and
`signing_key` on `drive-store.sock` from protocol 12 on, and `timber
ledger entries --json` and `timber keys signing --json` SHALL print the
same documents where none runs
(`every-record-is-readable-with-no-timber-process-running`). Each
document SHALL name its `version`.

#### Scenario: A process and none

- **WHEN** a tool asks a question on the socket, the process ends, and the tool runs the question's command
- **THEN** the two documents are equal

### Requirement: The ledger's answer has no limit of length

The serving process SHALL write the answer to `ledger` on one line, and
timber SHALL give every entry, however long the line is.

#### Scenario: A ledger that grows

- **WHEN** an entry is written into the ledger and a tool asks for its entries again
- **THEN** the answer is one line, longer by that entry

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
