# Spec Delta

## ADDED Requirements

### Requirement: A followed channel reads in either form

The check SHALL read each move, policy record, index and claim that it is
given in the form of before and in the form that stays, and SHALL count
the two alike
(`verify-answers-a-claim-signed-under-timbers-old-type`).

#### Scenario: A channel that changes form

- **WHEN** a channel's first policy record, move, index and claims are in the form of before, and its second ones in the form that stays
- **THEN** both moves count, oldest first

#### Scenario: An index with an annotation missing

- **WHEN** an index of the type `application/vnd.timber.index.v1` names no `dev.timber.component`
- **THEN** it is unreadable, naming that annotation
