## MODIFIED Requirements

### Requirement: A verdict of an output's task is asked of that output's artifact alone

A check SHALL tell an artifact's output where each counted provenance
of it that names a build names that one output (29). A required verdict
whose check is the task the policy names for outputs SHALL be asked of
their artifacts and of each built artifact told as no output it
declares; where one of them has no artifact told as it, of each built
artifact. It SHALL count for a told artifact only in the provenances
that told it (`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: Each output's own task

- **WHEN** the claims each version requires are provenance from `host` and the landing's verdicts of `lib-pack:make` and `lib-docs:make`, and each output carries the verdict of its own task alone
- **THEN** the version is counted

#### Scenario: A policy that asks no provenance

- **WHEN** the claims each version requires are the verdicts of both tasks alone
- **THEN** the move is refused naming the first output and the verdict of `lib-docs:make`

#### Scenario: A task whose output the version lacks

- **WHEN** the declarations at the head name a third output of `lib`, `lib-extra`, made by `lib-extra:make`, and a channel requires that task's verdict
- **THEN** the move is refused naming the first output and the verdict of `lib-extra:make`

#### Scenario: A task of two outputs, one lacking

- **WHEN** the declarations at the head name a third output of `lib`, `lib-extra`, made by `lib-pack:make`, and the claims each version requires are provenance from `host` and the verdicts of both tasks
- **THEN** the move is refused naming `lib-docs`'s artifact and the verdict of `lib-pack:make`

#### Scenario: An output the policy does not declare

- **WHEN** the declarations at the head name `lib-pack` alone as `lib`'s output, and the claims each version requires are provenance from `host` and the verdict of `lib-pack:make`
- **THEN** the move is refused naming `lib-docs`'s artifact and the verdict of `lib-pack:make`

#### Scenario: Two provenances that name different outputs

- **WHEN** `lib-pack`'s artifact carries a second provenance from `host` that names `lib-docs` and carries no verdict, and the claims each version requires are provenance from `host` and the verdicts of both tasks
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-docs:make`

#### Scenario: A verdict carried in another provenance

- **WHEN** `lib-pack`'s own provenance carries its task's verdict from a signer the policy does not name, and a provenance from `mallory` on each artifact carries the landing's verdict of `lib-pack:make` on another build
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-pack:make`

#### Scenario: sluice 0.135.0 moves to beta

- **WHEN** sluice 0.135.0's landing is published from its two pool records and followed, and the claims each version requires are main's provenance and the verdict of each Linux archive's task from `forge`
- **THEN** `beta` moves to the version's index, both verdicts among the claims that satisfied the policy
