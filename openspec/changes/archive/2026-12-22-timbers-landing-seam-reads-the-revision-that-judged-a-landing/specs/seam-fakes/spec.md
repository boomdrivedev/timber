## ADDED Requirements

### Requirement: The fake landing names the judging revision a test scripts

The fake landing SHALL answer, for a revision a test lands on a branch
naming a judging revision, landed with that judging revision, and for a
revision landed naming none, landed with none, as last fetched as well
as from itself (C.5). It SHALL check no history: the test chooses the
revision it names.

#### Scenario: A landing scripted with its judging revision

- **WHEN** a test lands `7b0e3d9` on `main` naming `4f2a9c1` as its judging revision, and landed is asked of `7b0e3d9`
- **THEN** the fake landing answers landed with the judging revision `4f2a9c1`

#### Scenario: A landing scripted with none

- **WHEN** a test lands `4f2a9c1` on `main` naming no judging revision, and landed is asked of it
- **THEN** the fake landing answers landed with no judging revision

#### Scenario: The judging revision as last fetched

- **WHEN** the fake landing answers a revision landed with its judging revision, is made unreachable, and is asked again
- **THEN** it answers landed with the same judging revision from the copy
