# Spec Delta

## ADDED Requirements

### Requirement: The text of a prune says why each entry stays

The text of `timber prune` SHALL name, for an entry that a recent landing
alone names, that landing's revision, and for one pushed again since it was
listed, its new moment. It SHALL have a line for each lost result with its
check, its system, its hash and the landing that names it. None of these
SHALL change the exit, and `--json` SHALL carry each (57).

#### Scenario: An entry that a recent landing names

- **WHEN** prune keeps a file that only the landing `1a2d` of ten days ago names
- **THEN** its line says that it is kept, named by the landing `1a2d`, and the exit is 0

#### Scenario: An entry pushed again

- **WHEN** an entry was pushed again between the listing and its removal
- **THEN** its line says that it is kept, pushed again, with the moment, and the exit is 0

#### Scenario: A lost result

- **WHEN** a landing names a result that the store lacks
- **THEN** a line names the check, the system, the hash and the landing, the JSON holds the same under `lost`, and the exit is 0

### Requirement: A prune in a clone that is not whole exits refused

`timber prune` in a clone that is shallow, partial or without a branch of
its remote SHALL exit as a refusal does, and its words SHALL say what the
clone lacks and how to make it whole (57).

#### Scenario: A shallow clone

- **WHEN** `timber prune` runs in a clone made with a depth of one
- **THEN** it exits 1, says that the clone is shallow and names `git fetch --unshallow`, and every entry is still in the store
