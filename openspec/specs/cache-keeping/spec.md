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
It SHALL then read the keeping time from the policy at that revision
(65, rule core.22). Any answer but a time SHALL end prune with that
answer, the store not asked and nothing removed.

#### Scenario: A revision not landed

- **WHEN** prune is asked for a revision its branch has not landed
- **THEN** it is refused naming the branch and the revision, and neither the policy nor the store was asked

#### Scenario: A policy that cannot be read

- **WHEN** the policy at the landed revision answers the keeping time unreadable
- **THEN** prune answers that, and the store was asked nothing

### Requirement: An entry past its keeping time is removed

Prune SHALL remove each cache entry that no branch's newest landing
names whose push moment, plus the keeping time in days, is at or before
the moment it runs, and SHALL keep every other, naming when its time
passes (145).

#### Scenario: One entry past its time and one within

- **WHEN** the policy gives thirty days, one entry was pushed thirty-one days before prune runs and another twenty-nine days before
- **THEN** the first is answered removed, the second kept naming the moment a day after, and only the first is gone from the store

#### Scenario: A keeping time the file writes

- **WHEN** the policy file writes `keep_days = 7` and an entry was pushed eight days before prune runs
- **THEN** that entry is removed, and the answer says the keeping time is seven days and written

#### Scenario: A keeping time of none

- **WHEN** the policy file writes `keep_days = 0`
- **THEN** prune removes every entry the store lists that no branch's newest landing names

### Requirement: An entry with no push moment is removed

Prune SHALL remove a cache entry the store lists with no push moment
that no branch's newest landing names, since it was pushed before push
moments were written, and SHALL answer it removed with no moment (145,
54).

#### Scenario: An entry from before

- **WHEN** the store lists an entry with no push moment that no branch's newest landing names
- **THEN** prune removes it and answers it removed, pushed before push times were kept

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

Prune SHALL ask the store only to list and remove cache entries, and
SHALL ask nothing of the drive store, a signer, a projection or a target.
Every name, digest and claim outside the cache space SHALL read back as
before, and prune SHALL keep nothing (145, 54, 22, 34, 61).

#### Scenario: A released version beside old entries

- **WHEN** a version is published, accepted and promoted, its cache entries are past their time, and prune runs
- **THEN** the entries are removed, every name the store held outside `cache/` resolves to the digest it did, every claim on those digests is listed as before, and the drive store, the signers, the projections and the targets were asked nothing

### Requirement: Prune reads each branch's newest landing before the store

After the keeping time, prune SHALL ask the landing for each branch's
newest landing and for the verdicts of each, or the signed results that it
names, before the store lists or removes an entry (145, 77, 78,
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`).
Any answer but those SHALL end prune with that answer, and nothing removed.

#### Scenario: Newest landings that cannot be read

- **WHEN** the landing answers the newest landings unreadable
- **THEN** prune answers that, and the store was asked nothing

#### Scenario: One branch's verdicts that cannot be read

- **WHEN** the landing answers the newest landing of `main` and of `bolt/x`, and the verdicts of `bolt/x`'s unreadable
- **THEN** prune answers that unreadable answer, and the store was asked nothing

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

Where a branch's newest landing names signed results, the cache entries
that it names SHALL be those of each named check's build and of each file
that the result gives for that check, read from the result in the store by
its hash, whoever signed it. A result that cannot be read so, and a newest
landing that says nothing of its results where an earlier one does, SHALL
refuse a prune, with nothing removed.

#### Scenario: An entry that only a named result names

- **WHEN** `main`'s newest landing names a result whose `web:dist` made one file, and that file was pushed ninety days ago, beside another run's file of the same build under its own digest
- **THEN** prune answers the file's entry kept, named by `main`, and removes the other run's

#### Scenario: A result that is gone

- **WHEN** the store lacks a result that a newest landing names
- **THEN** prune is refused naming the check and the hash, and removes nothing

### Requirement: Another branch's words stop no prune

A newest landing of the branch pruned that says that a later landing of its
push names its results, or whose lines of them are in no form of the
landing's, SHALL refuse the prune, with nothing removed. Such a landing of
another branch SHALL name no entry, and SHALL stop no prune.

#### Scenario: The branch pruned

- **WHEN** `main` is pruned, and its newest landing says `later-entry` or has a line in another form
- **THEN** the prune is refused or unreadable, and removes nothing

#### Scenario: Another branch

- **WHEN** `main` is pruned, and `bolt/x`'s newest landing says either
- **THEN** the prune goes on, and keeps each entry that `main`'s newest landing names
