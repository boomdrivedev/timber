# Spec Delta

## ADDED Requirements

### Requirement: The fake landing answers each branch's newest landing

The fake landing SHALL answer newest with each branch a test landed on,
at the revision it landed there last, and SHALL forget a branch a test
deletes, so newest no longer answers it. Once unreachable, it SHALL
answer newest from its copy as it answers landed (77, C.5).

#### Scenario: Landed twice and deleted

- **WHEN** a test lands `r1` and then `r2` on `main` and `r3` on `bolt/x`, then deletes `bolt/x`, and newest is asked
- **THEN** the fake answers `main` at `r2` alone, read from the landing itself
