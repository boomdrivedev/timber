# Spec Delta

## ADDED Requirements

### Requirement: An ask names a start that is held

An ask SHALL count for nothing where it names no start of the installation that
counts, its own id among them, also where the store holds none, as where every
deploy of the installation came before timber recorded starts.

#### Scenario: An ask with no start held

- **WHEN** staging runs `beta`'s B by a report, no start of it is held, and at 10:10 an ask names its own id or another as its start
- **THEN** the ask counts for nothing, and the rule answers nothing
