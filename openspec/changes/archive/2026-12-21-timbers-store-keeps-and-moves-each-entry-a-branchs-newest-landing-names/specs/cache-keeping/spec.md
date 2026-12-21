# Spec Delta

## ADDED Requirements

### Requirement: Prune reads each branch's newest landing before the store

After the keeping time, prune SHALL ask the landing for each branch's
newest landing and for the verdicts of each, before the store is asked
(145, 77, 78,
`prune-removes-each-cache-entry-once-its-keeping-time-has-passed`).
Any answer but those SHALL end prune with that answer, the store asked
nothing and nothing removed.

#### Scenario: Newest landings that cannot be read

- **WHEN** the landing answers the newest landings unreadable
- **THEN** prune answers that, and the store was asked nothing

#### Scenario: One branch's verdicts that cannot be read

- **WHEN** the landing answers the newest landing of `main` and of `bolt/x`, and the verdicts of `bolt/x`'s unreadable
- **THEN** prune answers that unreadable answer, and the store was asked nothing

### Requirement: An entry a branch's newest landing names is kept

Prune SHALL keep each cache entry whose build identity a passing verdict
of a branch's newest landing names, on main or on a bolt, however long
ago it was pushed, and SHALL answer it kept naming each such branch
(145, 54,
`each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store`).
A failing verdict, and a verdict of an older landing alone, SHALL keep
nothing.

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

## MODIFIED Requirements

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
