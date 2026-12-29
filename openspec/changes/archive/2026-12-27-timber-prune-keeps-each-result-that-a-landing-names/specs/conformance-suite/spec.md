# Spec Delta

## MODIFIED Requirements

### Requirement: The store's group lists and removes cache entries

The store group SHALL hold, below its line, scenarios citing 145, 54 and
100: an entry listed with its push moment between the moments before and
after it was made; an entry removed, another entry and an artifact of the
same bytes left; a removal from where the name is not refused; one of an
entry pushed again refused; and a removal of no entry absent. Every store
rig SHALL bind its store for a build profile, the registry's for `moon`
(rule core.33).

#### Scenario: The group over the fake store

- **WHEN** the store group runs over the fake store
- **THEN** every cache scenario passes and names 145 among its clauses

### Requirement: The store group holds a store to its signed results

The store group SHALL hold each store to a signed result that reads back by
its name, that the listing of cache entries answers under its own name, and
that is removed as it was listed, and to a cache entry that takes a later
moment when it is named again where it is.

#### Scenario: The fake store

- **WHEN** the store group runs over the fake store
- **THEN** the four scenarios pass

### Requirement: Prune over the fakes

The core's cache group SHALL hold, below its line, scenarios citing 145, 22,
34 and 54: an entry past its time removed and one within kept; one with no
moment removed; the keeping time read at the landed revision; what a newest
landing names kept however old, and what a recent one names; nothing removed
where the newest landings, or one's verdicts, were read as last fetched; and
a version published and promoted read back whole after its entries are
removed.

#### Scenario: The cache group over the fakes

- **WHEN** the core's cache group runs over the fakes
- **THEN** every prune scenario passes, and none cites a clause outside Parts A and B

## ADDED Requirements

### Requirement: The landing group holds a landing to its recent landings

The landing group SHALL hold a landing that can name signed results to the
recent landings: one after the moment asked is answered with its date and
its results, one before it is not, and one of a deleted branch that another
branch holds is. A rig over a landing that names none SHALL give its reason,
and the group SHALL answer the scenario not applicable.

#### Scenario: The fake landing

- **WHEN** the landing group runs over the fake landing
- **THEN** the scenario passes

#### Scenario: A plain branch

- **WHEN** the landing group runs over the branch landing
- **THEN** the scenario is answered not applicable with the rig's reason
