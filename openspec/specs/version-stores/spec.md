# version-stores Specification

## Purpose
Where a drive's version is read, and where a later claim about it is
written: the store that the version's publish record names, opened for
the checkout's repository. It also says what a reader answers where the
drive store holds no record, or where the recorded store no longer
serves the version.

## Requirements

### Requirement: A version is read in the store its record names

A version's record is the publish that the drive store holds of it. Each
reader of a version SHALL read its index in the store that the record
names. The readers are a move's check, an apply, a target handed the
version, and verify. No reader SHALL read the version in the store that
the command binds for writing
(`a-published-version-stays-where-it-was-published`).

#### Scenario: A version published before the registry changed

- **WHEN** the record of `0.1.0` of `lib` names the store `first`, the command's bound store is `second`, and `stable` is promoted to `0.1.0`
- **THEN** `0.1.0`'s index and its claims are read in `first`, and `second` is asked nothing of `0.1.0`

#### Scenario: An apply of a version in another store

- **WHEN** the head of `stable`'s chain names index `D`, the record whose index is `D` names the store `first`, and the bound store is `second`
- **THEN** the apply judges `D` in `first`, and hands the target `D` with the store `first`

### Requirement: A version in timber's own registry is read whatever the account names now

Where a version's record names timber's own registry, a job and an
attached host SHALL sign in there as themselves to read it, whatever
registry the account names now (`host-bindings`). An upload there SHALL
be the cloud's to refuse. A credential of one registry SHALL be sent to no
other (`an-outside-registry-is-reached-with-the-callers-own-credential`).

#### Scenario: A deploy after the change

- **WHEN** `0.1.0` was published to `registry.timber.dev/acme/shop` as a private version, `stable` is at it, the account then names `ghcr.io/acme-inc`, and an installation on `stable` is applied in a job or on an attached host
- **THEN** `0.1.0` is read at `registry.timber.dev` with the sign-in of the job or the host, and is deployed

#### Scenario: Going back after the change

- **WHEN** `stable` is at `0.2.0`, published to `ghcr.io/acme-inc/shop`, and is promoted to `0.1.0`, whose upload the cloud refuses at `registry.timber.dev`
- **THEN** the promotion stands in the chain, its answer names `registry.timber.dev` and the cloud's words, and `0.1.0` is what the next apply deploys

#### Scenario: The first publish after the change

- **WHEN** the account names `ghcr.io/acme-inc`, the newest record names `registry registry.timber.dev/acme/shop`, and a landing is published whose cache entries are in that registry alone
- **THEN** they are read there, and the version is published to `ghcr.io/acme-inc/shop`

#### Scenario: The account names timber's registry again

- **WHEN** the account goes back to timber's registry, and `stable` is promoted to `0.2.0`, whose record names `registry ghcr.io/acme-inc/shop`
- **THEN** `0.2.0` is read at `ghcr.io` with the caller's own login, and a new version is published to `registry.timber.dev/acme/shop`

### Requirement: A record's store is opened for the checkout's repository

A reader SHALL open the store that a record names, `registry <host>/<root>`
or `layout <path>`, as the host's file binds that store, for the
repository that the checkout is of. It SHALL make no repository. A
record's store that reads as neither SHALL be answered unreadable,
naming it, and SHALL be read nowhere else.

#### Scenario: A registry recorded

- **WHEN** a record names `registry localhost:5000/r1`, and the checkout's `origin` is `https://github.com/Acme/Site.git`
- **THEN** the version's index is read from the repository `r1/acme/site` of `localhost:5000`

#### Scenario: A layout recorded

- **WHEN** a record names `layout /srv/timber`, and no layout is at that path
- **THEN** the reader is answered unreadable naming `/srv/timber`, and nothing is made

#### Scenario: A store of no form

- **WHEN** a record names the store `tape /dev/st0`
- **THEN** the reader is answered unreadable naming `tape /dev/st0`, and no other store is asked

### Requirement: A version with no record is read as its drive allows

Where the drive store holds no record of a version, a reader of a drive
of no account SHALL read the version in the store that the command
binds, as before records. A reader of an account's drive, which binds no
store for reading, SHALL answer absent, naming the version's tag.

#### Scenario: A drive of no account

- **WHEN** the drive `local`'s store holds no record of `0.1.0`, and the host's bound store names `v0.1.0` at index `D`
- **THEN** `timber verify 0.1.0` reads `D` in the bound store

#### Scenario: An account's drive

- **WHEN** in a job of the drive `d1`, the drive store holds no record of `0.9.0`, and `timber promote 0.9.0 --to stable` runs
- **THEN** the answer is absent naming `v0.9.0`, and nothing is asked to be signed or appended

### Requirement: A recorded store that no longer serves the version refuses it

A move of a channel and an apply whose version's recorded store answers
its index absent SHALL be refused. The move may be asked, signed or made
by the policy. The refusal SHALL name that store and the index, and it
SHALL be recorded as a refused act. The move or apply SHALL append,
attach and hand over nothing.

#### Scenario: An owner deleted the version

- **WHEN** the record of `0.1.0` names `registry localhost:5000/r1` and index `D`, `r1` holds no `D`, and `timber promote 0.1.0 --to stable` runs
- **THEN** it is refused naming `localhost:5000/r1` and `D`, the drive store records the refused promotion, and nothing is appended

#### Scenario: An apply of a version the store lost

- **WHEN** the head of `stable` names index `D`, whose record names a store that holds no `D`, and an installation on `stable` is applied
- **THEN** the apply is refused naming that store and `D`, the target is asked to apply nothing, and the refused apply is recorded

### Requirement: A later claim is attached only in its version's store

A promotion's claim and an installation's report SHALL be attached beside
the index they are about, in the store that the index's record names,
and in no other store. Where that store refuses the write, the answer SHALL
name its refusal, naming it, and nothing SHALL be written elsewhere
(`an-attestation-is-kept-only-beside-its-digest`).

#### Scenario: A promotion's claim

- **WHEN** the record of `0.1.0` names the store `first`, the command's bound store is `second`, and `stable` is promoted to `0.1.0`
- **THEN** the promotion's claim is attached beside `0.1.0`'s index in `first`, and `second` holds no claim of it

#### Scenario: A report

- **WHEN** an installation on `stable` is applied at index `D`, whose record names the store `first`
- **THEN** the report is attached beside `D` in `first` alone

#### Scenario: A store that takes no write

- **WHEN** the record of `0.1.0` names a store that refuses every write, and `stable` is promoted to `0.1.0`
- **THEN** the promotion stands in the chain, its answer names that store's refusal, and no other store holds its claim

### Requirement: An earlier move's refused claim holds back no other store

A store that refuses the claim of an earlier move SHALL hold back no write
to the store of the head's version where that is another one. The answer
SHALL say how the head's store followed, with that refusal beside it
(`a-published-version-stays-where-it-was-published`).

#### Scenario: An earlier move's store that takes no write

- **WHEN** `stable` was promoted to `0.1.0`, whose store `first` refuses every write, and is promoted to `0.2.0`, recorded in the store `second`
- **THEN** the promotion's claim is attached beside `0.2.0`'s index in `second`, `stable`'s name there names that index, and the answer says that the store followed and names `first`'s refusal beside it

### Requirement: A channel's name is moved in the store of its version

After a move, the channel's name SHALL name the head's index in the
store that the record of the head's version names. The channel's name
in any other store SHALL be left as it is.

#### Scenario: A channel moved across two stores

- **WHEN** `stable` is at `0.1.0`, recorded in the store `first`, and is promoted to `0.2.0`, recorded in the store `second`
- **THEN** `stable`'s name in `second` names `0.2.0`'s index, and its name in `first` still names `0.1.0`'s

### Requirement: A record's store is opened for its cache entries

A carry SHALL open the store that a record names as a reader opens it,
for the checkout's repository and making nothing, and bound for the
build profile's cache repository, so it reads a cache entry's name there
(52, 135, `a-published-version-stays-where-it-was-published`). It SHALL
write nothing in that store.

#### Scenario: A registry recorded, opened for its cache

- **WHEN** a record names `registry localhost:5000/r1`, the checkout's `origin` is `https://github.com/Acme/Site.git`, and the build profile is `moon`
- **THEN** a cache entry's name is resolved in the repository `r1/acme/site/cache/moon` of `localhost:5000`, and nothing is put there

#### Scenario: A store of no form, opened for its cache

- **WHEN** a record names the store `tape /dev/st0`, and it is opened for its cache entries
- **THEN** the carry is answered unreadable naming `tape /dev/st0`, and no other store is asked

### Requirement: A version that a bump took is read in the store its commit names

timber SHALL read a version that a bump took in the registry and root
that the commit names, for the repository it names, with the credential
the host holds for that registry. It SHALL resolve the version's name
there, take only the digest the commit names, and write nothing.

#### Scenario: Another repository of the same registry

- **WHEN** a commit of `acme/site` took `lint:lint-v0.2.0` of `acme/tools` at digest `D` from `registry.example.com/acme`
- **THEN** `D` is read from the repository `acme/acme/tools/lint` of `registry.example.com`, and nothing is written there

#### Scenario: A name that moved

- **WHEN** the store holds `lint:lint-v0.2.0` at a digest other than `D`
- **THEN** the version is answered refused, naming both digests

### Requirement: A version's previous index is read where the version was

A store that read an index SHALL read the index it names as the previous
one from the same place, with no name asked for it.

#### Scenario: Walking back through a registry

- **WHEN** `lint:lint-v0.4.0`'s index names the previous index `P`, and `P` is read next
- **THEN** `P` is asked first of the repository that `lint:lint-v0.4.0` was read in
