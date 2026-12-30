# Spec Delta

## ADDED Requirements

### Requirement: The fake drive store keeps starts and runs

The fake drive store SHALL keep each start, begin, end, lapse and ask in the order
given and answer an installation's events by it. A test SHALL be able to place
another writer's event before the core's own, hold a record as waiting for the
cloud, and script each record refused or unreadable.

#### Scenario: Another computer's begin first

- **WHEN** a test places another run's begin before the core's, and an apply runs under that start
- **THEN** the core's begin does not count, and the fake target records no call
