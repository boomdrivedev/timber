## ADDED Requirements

### Requirement: A verdict of an output's task is asked of that output's artifact alone

A check SHALL tell each artifact's output from the provenance that
tells it built (29). A required verdict whose check is the task that
the build declarations at the landed head name for an output SHALL be
asked of the artifacts told as that output alone. Where no artifact is
told as that output, it SHALL be asked of each built artifact. Every
other required claim SHALL be asked as before
(`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: Each output's own task

- **WHEN** the claims each version requires are provenance from `host` and the landing's verdicts of `lib-pack:make` and `lib-docs:make`, and each output carries the verdict of its own task alone
- **THEN** the version is counted

#### Scenario: A policy that asks no provenance

- **WHEN** the claims each version requires are the verdicts of both tasks alone
- **THEN** the move is refused naming the first output and the verdict of `lib-docs:make`

#### Scenario: A task whose output the version lacks

- **WHEN** the declarations at the head name a third output of `lib`, `lib-extra`, made by `lib-extra:make`, and a channel requires that task's verdict
- **THEN** the move is refused naming the first output and the verdict of `lib-extra:make`

#### Scenario: sluice 0.135.0 moves to beta

- **WHEN** sluice 0.135.0's landing is published from its two pool records and followed, and the claims each version requires are main's provenance and the verdict of each Linux archive's task from `forge`
- **THEN** `beta` moves to the version's index, both verdicts among the claims that satisfied the policy
