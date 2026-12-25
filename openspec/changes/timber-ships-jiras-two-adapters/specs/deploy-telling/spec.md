# Spec Delta

## ADDED Requirements

### Requirement: A tool's program gets the version's issues

A tell's program SHALL see `TIMBER_ISSUES`, the keys of the version's issues
(`version-issues`) in order with one space between them. It SHALL be unset
where the version has none. Where the version's commits cannot be read, it
SHALL be unset, the program SHALL be run, and the run SHALL say once that the
tool was told no issues, naming why.

#### Scenario: Two issues

- **WHEN** an apply deploys `1.2.0`, whose commits name `SHOP-142` and `SHOP-9`
- **THEN** the program sees `TIMBER_ISSUES=SHOP-9 SHOP-142` at each state

#### Scenario: No issue

- **WHEN** the version's commits name none, and `TIMBER_ISSUES` is set where timber runs
- **THEN** the program sees no `TIMBER_ISSUES`

#### Scenario: Commits that cannot be read

- **WHEN** the history lacks a commit of the version
- **THEN** the program is run for `started` and `succeeded` with no `TIMBER_ISSUES`, and the run names that commit once
