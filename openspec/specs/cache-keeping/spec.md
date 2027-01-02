# cache-keeping Specification

## Purpose
Removes a repository's cache entries once the keeping time its policy
gives has passed since their push, thirty days unless the policy says
otherwise, through `timber prune`, and never anything accepted or
released, the record of versions claimed or the ledger (145, 54, 22,
34).

## Requirements

### Requirement: Prune reads the keeping time at a landed revision

Prune SHALL ask the landing first and refuse a revision its branch has
not landed, naming both, before the policy or the store is asked (14).
It SHALL then read the keeping time from the policy at that revision, or,
where another branch than the default one landed it, at the default
branch's newest landing (65, rule core.22). Any answer but a time SHALL end
prune with that answer, the store not asked and nothing removed.

#### Scenario: A revision not landed

- **WHEN** prune is asked for a revision its branch has not landed
- **THEN** it is refused naming the branch and the revision, and neither the policy nor the store was asked

#### Scenario: A policy that cannot be read

- **WHEN** the policy at the landed revision answers the keeping time unreadable
- **THEN** prune answers that, and the store was asked nothing

#### Scenario: A bolt with a shorter time

- **WHEN** `main`'s policy gives thirty days, `bolt/x`'s gives fourteen, an entry was pushed twenty days ago, and prune runs with `--branch bolt/x`
- **THEN** the entry is kept, naming the moment ten days after, and the answer says thirty days

### Requirement: An entry past its keeping time is removed

Prune SHALL remove each cache entry, a build's or a signed result, that no
branch's newest landing and no recent landing names or may name, whose push
moment, plus the keeping time, is at or before the moment it runs. It SHALL
keep every other, naming when its time passes (145).

#### Scenario: One entry past its time and one within

- **WHEN** the policy gives thirty days, one entry was pushed thirty-one days before prune runs and another twenty-nine days before
- **THEN** the first is answered removed, the second kept naming the moment a day after, and only the first is gone from the store

#### Scenario: A keeping time the file writes

- **WHEN** the policy file writes `expire_after = "7d"` and an entry was pushed eight days before prune runs
- **THEN** that entry is removed, and the answer says the keeping time is seven days and written

#### Scenario: A keeping time of none

- **WHEN** the policy file writes `expire_after = "0s"`
- **THEN** prune removes every entry the store lists that no branch's newest landing names

#### Scenario: A signed result past its time

- **WHEN** the policy gives thirty days, no landing names a signed result, and it was pushed thirty-one days before prune runs
- **THEN** it is answered removed, and its name is gone from the store

### Requirement: An entry with no push moment is removed

Prune SHALL remove a cache entry the store lists with no push moment that no
branch's newest landing and no recent landing names or may name, since nothing
says that its keeping time has not passed, and SHALL answer it removed with no
moment (145, 54).

#### Scenario: An entry with no moment

- **WHEN** the store lists an entry with no push moment that no branch's newest landing names
- **THEN** prune removes it and answers it removed, with no moment

### Requirement: Each entry is answered on its own

An entry the store answers otherwise than listed SHALL be carried as
answered and not removed. Each removal SHALL be answered on its own,
one never stopping the next, and a removal answered absent SHALL be
gone already (54, rule core.19).

#### Scenario: One entry that cannot be read

- **WHEN** the store lists two entries past their time and a third it answers unreadable
- **THEN** the two are removed, the third is answered unreadable with the store's words, and no removal of it was asked

#### Scenario: A removal refused

- **WHEN** the store refuses the removal of one of two entries past their time
- **THEN** that entry is answered with the store's refusal, and the other is removed

#### Scenario: An entry gone before its removal

- **WHEN** an entry the store listed is gone by the time prune removes it
- **THEN** it is answered gone already, and prune goes on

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

### Requirement: Prune acts on no landing read as last fetched

Where the landing answers the newest landings, or the verdicts of any
one of them, from its copy as last fetched, prune SHALL answer
unreadable with the remote's words and when the copy was fetched, the
store asked nothing and nothing removed (145, 77,
`each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store`).

#### Scenario: Newest landings from the copy

- **WHEN** `bolt/x` lands after the landing last answered, a passing verdict names an entry pushed thirty-one days before prune runs, and the remote then does not answer
- **THEN** prune answers unreadable with the remote's words and the time of the copy, and the store was asked nothing and still holds the entry

#### Scenario: One revision's verdicts from the copy

- **WHEN** the newest landings of `main` and `bolt/x` and the verdicts of `bolt/x`'s are read from the remote, and the verdicts of `main`'s from the copy
- **THEN** prune answers unreadable with the remote's words, and the store was asked nothing

### Requirement: An entry a branch's newest landing names is kept

Prune SHALL keep each cache entry whose name holds the build identity
alone, or that and the digest of a file, that a passing verdict
of a branch's newest landing names, on main or on a bolt, however long
ago it was pushed, and SHALL answer it kept naming each such branch
(145, 54,
`each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store`).
A failing verdict, and a verdict of an older landing alone, SHALL keep
nothing.

#### Scenario: Two files of one build

- **WHEN** the store holds two entries of one build identity, each under the identity and its own file's digest, both pushed ninety days before prune runs, and a passing verdict of `main`'s newest landing names one of the digests
- **THEN** the entry at that digest is kept, and the other is removed

#### Scenario: A bolt held past the keeping time

- **WHEN** the policy gives thirty days, and a passing verdict of `bolt/x`'s newest landing names an entry pushed ninety days before prune runs
- **THEN** that entry is answered kept, named by `bolt/x`, and the store still holds it

#### Scenario: An entry two branches name

- **WHEN** passing verdicts of the newest landings of `main` and `bolt/x` both name one entry pushed before push moments were written
- **THEN** that entry is answered kept, named by `main` and `bolt/x`, and is not removed

#### Scenario: An older landing's entry

- **WHEN** a passing verdict of `main`'s landing before its newest names an entry pushed thirty-one days before prune runs, and no newest landing names it
- **THEN** that entry is removed

#### Scenario: A failing verdict's entry

- **WHEN** only a failing verdict of `main`'s newest landing names an entry pushed thirty-one days before prune runs
- **THEN** that entry is removed

#### Scenario: A deleted bolt

- **WHEN** `bolt/x` is deleted, and its last landing's passing verdict names an entry pushed thirty-one days before prune runs
- **THEN** that entry is removed

#### Scenario: A landing that records no verdicts

- **WHEN** the landing records no verdicts, and an entry was pushed thirty-one days before prune runs
- **THEN** that entry is removed, as an entry no landing names

### Requirement: A named result tells which entries a newest landing names

Where a branch's newest landing names signed results, the entries that it
names SHALL be each such result, however old, and each build and file that
the result gives for any of its checks, whoever signed it. A result whose
bytes give another hash or cannot be read, and a newest landing of the branch
pruned that says nothing of its results where an earlier one does, SHALL
refuse a prune, with nothing removed.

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

### Requirement: Another branch's words stop no prune

A newest landing of the branch pruned that says that a later landing of its
push names its results, or that has a line of them that cannot be read, SHALL
refuse the prune, with nothing removed. No such landing of another branch
SHALL stop a prune, and each of its lines that can be read SHALL name its
result.

#### Scenario: The branch pruned

- **WHEN** `main` is pruned, and its newest landing says `later-entry` or has a line in another form
- **THEN** the prune is refused or unreadable, and removes nothing

#### Scenario: Another branch

- **WHEN** `main` is pruned, and `bolt/x`'s newest landing says either
- **THEN** the prune goes on, and keeps each entry that `main`'s newest landing names

#### Scenario: A good line beside one that cannot be read

- **WHEN** `main` is pruned, and `bolt/x`'s newest landing, eighty days old, has a line that cannot be read and one that names a result pushed ninety days ago
- **THEN** that result and its files are answered kept, named by `bolt/x`

### Requirement: Another branch's silent or undated landing keeps what it can name

Where the newest landing of a branch that is not pruned says nothing of its
results and an earlier one does, prune SHALL go on, and keep what the
landing's passing verdicts name and what that earlier one names. A landing
whose date cannot be read SHALL count as a recent one on such a branch, and
on the branch pruned SHALL make the prune unreadable, naming it, with nothing
removed.

#### Scenario: A silent landing of another branch

- **WHEN** `main` is pruned, `bolt/x`'s newest landing says nothing of its results, and the one before it names a result pushed ninety days ago
- **THEN** the prune goes on, and that result, its files and each entry that a passing verdict of the newest landing names are kept, named by `bolt/x`

#### Scenario: An undated landing of another branch

- **WHEN** `main` is pruned, and a landing on `bolt/x` whose date cannot be read names a result pushed forty days ago
- **THEN** the result and its files are kept, named by that landing

#### Scenario: An undated landing of the branch pruned

- **WHEN** that landing is on `main`
- **THEN** the prune is unreadable naming the landing, and removes nothing

### Requirement: A line that cannot be read is said

Prune SHALL answer each line of a recent landing of the branch pruned that is
to name a signed result and cannot be read, with the landing and the line, and
go on. Where the line has a form that the landing does not know, prune SHALL
remove no signed result, and SHALL answer each whose time has passed as kept
since that landing may name it. A line that is plainly broken SHALL keep
nothing.

#### Scenario: A form that is not known

- **WHEN** `main` landed twenty days ago with a line in a form that is not known and one that names a result, landed again today, and the store holds another result and its file, both pushed forty days ago
- **THEN** the line is answered with that landing, the named result is kept, named by it, the other result is kept since that landing may name it, and the other's file is removed

#### Scenario: A broken line

- **WHEN** the line is plainly broken instead
- **THEN** it is answered with that landing, the named result is kept, and the other result is removed

#### Scenario: Another branch's line

- **WHEN** the line in a form that is not known is on an older landing of `bolt/x`, and `main` is pruned
- **THEN** the line is not answered, and it keeps no result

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

### Requirement: timber starts no prune

Prune SHALL run only as `timber prune`. No other command of timber, its
serving process among them, SHALL remove a cache entry or start a prune:
what runs the command is the operator's
(`only-prune-removes-from-the-store-and-only-cache-entries`,
`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A publish with old entries in the store

- **WHEN** the store holds an entry past its keeping time, and a landed revision is published
- **THEN** the publish answers as it would, and the store still holds the entry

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
