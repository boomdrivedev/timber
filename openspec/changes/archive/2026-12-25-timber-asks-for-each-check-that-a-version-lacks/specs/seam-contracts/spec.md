# Spec Delta

## ADDED Requirements

### Requirement: The landing asks for checks at a landed revision

The landing SHALL take an ask for one or more named checks at a revision
of a branch, and SHALL answer, without waiting for them, where each
stands, once each and in the order asked: running, waiting, passed or
failed, with why where it gave one, and which landing answered. The answer
SHALL be no verdict, and SHALL change no answer of checks-at.

#### Scenario: Two checks asked for

- **WHEN** `shop:load-test` and `shop:accessibility` are asked for, the first starts and no machine may run the second
- **THEN** the answer gives `shop:load-test` running and `shop:accessibility` waiting with why, in that order

#### Scenario: An answer is no result

- **WHEN** the landing answers a check passed, and no signed result of it is recorded at the revision
- **THEN** checks-at answers no result of it

### Requirement: An ask that is not taken names its checks

An ask that the landing does not take SHALL be refused naming the
revision, each check asked for and one of four reasons: the landing runs
no check when asked, it signs no result, timber runs in a CI job, or the
landing refused, with its words verbatim. No check SHALL then have been
asked for. An ask that could not be read SHALL be unreadable, never
refused (58, 59).

#### Scenario: Each reason read back

- **WHEN** a refusal of each of the four reasons is written as JSON and read back
- **THEN** it is the refusal written, with its revision, its checks and its reason

#### Scenario: The landing's own refusal

- **WHEN** the landing refuses with the words `no task of 4f1c9ae has shop:scan`
- **THEN** the refusal names `shop:scan` and carries those words
