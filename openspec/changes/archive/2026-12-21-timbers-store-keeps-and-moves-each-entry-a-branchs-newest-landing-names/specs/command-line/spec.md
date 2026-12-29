# Spec Delta

## ADDED Requirements

### Requirement: Publish prints the cache entries it carried

`timber publish`'s text SHALL name, where its store moved, the store
left, the store bound and how many entries it carried and found held
already, with a line for each entry the store left did not hold, and
its `--json` SHALL carry the move as `moved` (57).

#### Scenario: The text of a carry

- **WHEN** a publish carries two entries and one is not held in the store left
- **THEN** the text names both stores, two entries carried, and the build identity the store left did not hold

## MODIFIED Requirements

### Requirement: Prune takes a landed revision and removes what has passed its time

`timber prune [revision] [--branch <name>] [--json]` SHALL ask the core
to prune at the revision, by default the local branch's head, with the
host's clock as the moment. Its text SHALL name the keeping time, each
branch's newest landing and each entry's answer, `--json` SHALL print
the answer as one document, and its exit SHALL be the worst of the
entries' answers (145, 57).

#### Scenario: The text of a prune

- **WHEN** prune removes one entry and keeps another
- **THEN** the text names the keeping time, the removed entry with its push moment, and the kept entry with the moment its time passes, and the exit is 0

#### Scenario: An entry that cannot be read

- **WHEN** one entry is answered unreadable and the rest are removed
- **THEN** the exit is unreadable's, and the JSON answer carries each entry's answer

#### Scenario: An entry a newest landing names

- **WHEN** prune keeps an entry that the newest landing of `bolt/x` names
- **THEN** the text names `bolt/x` at its newest revision, and the entry kept, named by `bolt/x`, and the exit is 0
