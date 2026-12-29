# Spec Delta

## ADDED Requirements

### Requirement: The landing group holds a landing to the results it names

The landing group SHALL hold a landing that can name signed results to the
results of a new landing, to the landing after it that says nothing, to
its reading of a result's bytes, and to its command, which names the
revision and the check. A rig over a landing that names none SHALL give
its reason, and the group SHALL answer those scenarios not applicable.

#### Scenario: The fake landing

- **WHEN** the landing group runs over the fake landing
- **THEN** each of the four scenarios passes

#### Scenario: A plain branch

- **WHEN** the landing group runs over the branch landing
- **THEN** the four are answered not applicable with the rig's reason

### Requirement: The store group holds a store to its signed results

The store group SHALL hold each store to a signed result that reads back
by its name, that the listing of cache entries leaves out, and to a cache
entry that takes a later moment when it is named again where it is.

#### Scenario: The fake store

- **WHEN** the store group runs over the fake store
- **THEN** the three scenarios pass
