# Spec Delta

## ADDED Requirements

### Requirement: An ask names itself where no start is held

Where the store holds no start of the installation that counts, as where every
deploy of it came before timber recorded starts, an ask that names its own id as
its `start` SHALL count, the first of them alone. Under a pattern it SHALL count
for nothing, since a start alone says which channel is meant.

#### Scenario: An ask with no start held

- **WHEN** staging runs `beta`'s B by a report, no start of it is held, and at 10:10 an ask names its own id as its start
- **THEN** the rule answers a start of B at try 1 that carries the ask, a second such ask counts for nothing, and once the start's run converged the rule answers nothing

#### Scenario: An ask with no start held, under a pattern

- **WHEN** staging follows `alpha/*`, runs `alpha/a`'s B by a report with no start held, and an ask names its own id
- **THEN** the ask counts for nothing
