# Spec Delta

## ADDED Requirements

### Requirement: The fake landing names the results a test sets

The fake landing SHALL answer the results, the empty set or the earlier
landing that a test sets for a revision, read a result in a form of its own that a test
writes, and give a command that names the branch, the revision and the
check, and SHALL record each asking.

#### Scenario: A result set

- **WHEN** a test sets a result of `app:build` for a revision, and the landing is asked for the revision's results
- **THEN** it answers that result, and the record has the asking

#### Scenario: Nothing set

- **WHEN** a test sets none
- **THEN** the answer is that no landing says anything of results

### Requirement: The fake store leaves signed results out of its listing

The fake store SHALL list no name under `cache/runs/` among its cache
entries, and SHALL let a test read the moment that each name under
`cache/` was made at.

#### Scenario: A result beside an entry

- **WHEN** a signed result and a build's entry are named in the fake store
- **THEN** the listing has the build's entry alone, and the result's moment is the fake's clock
