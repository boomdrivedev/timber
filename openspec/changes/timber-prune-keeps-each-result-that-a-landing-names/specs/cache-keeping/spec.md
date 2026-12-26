# Spec Delta

## MODIFIED Requirements

### Requirement: An entry past its keeping time is removed

Prune SHALL remove each cache entry, a build's or a signed result, that no
branch's newest landing and no recent landing names, whose push moment, plus
the keeping time in days, is at or before the moment it runs. It SHALL keep
every other, naming when its time passes (145).

#### Scenario: One entry past its time and one within

- **WHEN** the policy gives thirty days, one entry was pushed thirty-one days before prune runs and another twenty-nine days before
- **THEN** the first is answered removed, the second kept naming the moment a day after, and only the first is gone from the store

#### Scenario: A keeping time the file writes

- **WHEN** the policy file writes `keep_days = 7` and an entry was pushed eight days before prune runs
- **THEN** that entry is removed, and the answer says the keeping time is seven days and written

#### Scenario: A keeping time of none

- **WHEN** the policy file writes `keep_days = 0`
- **THEN** prune removes every entry the store lists that no branch's newest landing names

#### Scenario: A signed result past its time

- **WHEN** the policy gives thirty days, no landing names a signed result, and it was pushed thirty-one days before prune runs
- **THEN** it is answered removed, and its name is gone from the store

### Requirement: An entry with no push moment is removed

Prune SHALL remove a cache entry the store lists with no push moment that no
branch's newest landing and no recent landing names, since it was pushed
before push moments were written, and SHALL answer it removed with no moment
(145, 54).

#### Scenario: An entry from before

- **WHEN** the store lists an entry with no push moment that no branch's newest landing names
- **THEN** prune removes it and answers it removed, pushed before push times were kept

### Requirement: Prune removes cache entries and nothing else

Prune SHALL ask the store only to list and remove cache entries, and to read
the signed results that landings name. It SHALL ask nothing of the drive
store, a signer, a projection or a target. Every name, digest and claim
outside the cache space SHALL read back as before, and prune SHALL keep
nothing (145, 54, 22, 34, 61).

#### Scenario: A released version beside old entries

- **WHEN** a version is published, accepted and promoted, its cache entries are past their time, and prune runs
- **THEN** the entries are removed, every name the store held outside `cache/` resolves to the digest it did, every claim on those digests is listed as before, and the drive store, the signers, the projections and the targets were asked nothing

### Requirement: Prune reads each branch's newest landing before the store

After the keeping time, prune SHALL ask the landing for each branch's newest
landing, then for the recent landings that name results, and then for the
verdicts of each newest one, or the results that it names, before the store
lists or removes an entry (145, 77, 78,
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`). Any
answer but those SHALL end prune with that answer, and nothing removed.

#### Scenario: Newest landings that cannot be read

- **WHEN** the landing answers the newest landings unreadable
- **THEN** prune answers that, and the store was asked nothing

#### Scenario: One branch's verdicts that cannot be read

- **WHEN** the landing answers the newest landing of `main` and of `bolt/x`, and the verdicts of `bolt/x`'s unreadable
- **THEN** prune answers that unreadable answer, and the store was asked nothing

#### Scenario: Recent landings that cannot be read

- **WHEN** the landing answers the recent landings unreadable
- **THEN** prune answers that, and the store was asked nothing

### Requirement: A named result tells which entries a newest landing names

Where a branch's newest landing names signed results, the entries that it
names SHALL be each such result, however old, and each build and file that
the result gives for any of its checks, whoever signed it. A result whose
bytes give another hash or cannot be read, and a newest landing that says
nothing of its results where an earlier one does, SHALL refuse a prune, with
nothing removed.

#### Scenario: An entry that only a named result names

- **WHEN** `main`'s newest landing names a result whose `web:dist` made one file, and that file was pushed ninety days ago, beside another run's file of the same build under its own digest
- **THEN** prune answers the file's entry kept, named by `main`, and removes the other run's

#### Scenario: A result that is gone

- **WHEN** the store lacks a result that a newest landing names
- **THEN** prune answers it lost, naming the check, the hash and the landing, and goes on with every entry

#### Scenario: The result itself

- **WHEN** `main`'s newest landing is ninety days old, and names a result pushed ninety days ago
- **THEN** the result is answered kept, named by `main`, and the store still holds it

#### Scenario: A file of another check

- **WHEN** the result that `main`'s newest landing names for `web:dist` holds a file of `web:docs` too, which no line names, pushed ninety days ago
- **THEN** that file is answered kept, named by `main`

#### Scenario: A result with other bytes

- **WHEN** the bytes under the name of a result that a newest landing names give another hash
- **THEN** prune is refused naming both hashes, and removes nothing

## ADDED Requirements

### Requirement: What a recent landing names is kept

A recent landing is a landing commit whose date, plus the keeping time in
days, is after the moment prune runs, and that a branch or a tag still
reaches. Prune SHALL keep each signed result that one names, and each build
and file that the result gives, as it keeps those of a newest landing, and
SHALL answer an entry that no newest landing names as kept, naming the
newest of the recent landings that names it.

#### Scenario: A landing before the newest

- **WHEN** the policy gives thirty days, `main` landed twenty days ago and again today, and the earlier landing alone names a result, pushed forty days ago with its file
- **THEN** the result and the file are answered kept, naming the earlier landing

#### Scenario: A landing past the keeping time

- **WHEN** that earlier landing is thirty-one days old instead
- **THEN** the result and its file are removed

#### Scenario: A deleted bolt's landing

- **WHEN** `bolt/x` landed ten days ago by a result pushed forty days ago, then landed on `main`, whose own commit names another result, and was deleted
- **THEN** the result of `bolt/x`'s landing and its files are answered kept

#### Scenario: A shorter keeping time

- **WHEN** the policy gives fourteen days, and only a landing of twenty days ago that is no branch's newest names a result pushed forty days ago
- **THEN** the result is removed

### Requirement: A named result that the store lacks is said

Prune SHALL answer each signed result that a newest or a recent landing
names and the store lacks as lost, once, with its check, its system, its
hash and the newest landing that names it. It SHALL go on, since what the
result gave is not known, and a release of that landing is refused whatever
prune does.

#### Scenario: One lost among two

- **WHEN** a newest landing names two results, and the store lacks one of them
- **THEN** the lost one is named, the other and its files are kept, and an entry past its time that no landing names is removed

### Requirement: An entry pushed again since the listing stays

Prune SHALL have each entry removed only where the store, read right before
the removal, still holds it at the digest and the push moment that were
listed. One that has another moment by then SHALL stay, answered as pushed
again with that moment
(`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`).

#### Scenario: The same bytes uploaded again

- **WHEN** an entry past its time is listed, and the same bytes are pushed under its name before prune removes it
- **THEN** the entry is answered pushed again with the new moment, and the store still holds it

#### Scenario: A signed result uploaded again

- **WHEN** a signed result past its time is pushed again between the listing and its removal
- **THEN** it is answered pushed again, and the store still holds it

### Requirement: Prune refuses a clone that is not whole

Prune SHALL be refused, the store asked nothing and nothing removed, in a
shallow clone, in a partial clone, and in one that lacks a branch that its
remote holds: what such a clone does not show, a landing can still name.

#### Scenario: A shallow clone

- **WHEN** prune runs in a clone made with a depth of one
- **THEN** it is refused saying that the clone is shallow, and the store was asked nothing

#### Scenario: A branch that is missing

- **WHEN** the landing binds no remote, and the clone's remote holds `bolt/x`, which the clone does not
- **THEN** it is refused naming `bolt/x` and the remote, and the store was asked nothing
