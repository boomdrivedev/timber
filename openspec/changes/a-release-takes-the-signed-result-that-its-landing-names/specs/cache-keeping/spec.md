# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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

### Requirement: A move of the store carries each named result with its files

Where a publish binds another store than the newest record names, its carry
SHALL read each signed result that a newest landing names from the bound
store or else from the store left, and carry each file that the result
gives for the named check, and then the result. A result that neither
holds SHALL be answered not held, and the carry SHALL go on.

#### Scenario: A result in the store left

- **WHEN** only the store left holds the newest landing's result and its file
- **THEN** the bound store holds the file and then the result, and the version is offered from them

#### Scenario: A bolt's result that is gone

- **WHEN** neither store holds the result that `bolt/x`'s newest landing names, and `main` is published
- **THEN** it is answered not held, and `main`'s version is offered
