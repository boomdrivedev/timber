# Spec Delta

## ADDED Requirements

### Requirement: The acceptance asks no verdict of a check that makes no file

`[acceptance]` SHALL be refused where it requires the verdict of a check
that is the task of no output, naming the check: a landing names no result
of it, so no release can carry one, and the landing itself says that it
passed. As every
rule of the gates, it SHALL hold only in a checkout with sluice's policy.

#### Scenario: A check with no output

- **WHEN** `[acceptance]` requires the verdicts of `web:dist`, which makes `web.tar.gz`, and of `web:check`, which makes no output
- **THEN** it refuses, naming `[acceptance]` and `web:check`, and nothing of `web:dist`

### Requirement: A channel asks no verdict of a gate's check that makes no file

A channel's `require` SHALL be refused where it requires the verdict of a
check that main's gate or a bolt's gate requires by its name and that is
the task of no output, naming the channel and the check. A check that no
gate requires SHALL not be refused: it runs after the release, and timber
has its answer in its own store.

#### Scenario: A check of the gate

- **WHEN** main's gate requires `web:check`, which makes no output, and the channel `stable` requires its verdict
- **THEN** it refuses, naming the channel `stable` and `web:check`

#### Scenario: A suite asked for later

- **WHEN** the channel `stable` requires the verdict of `web:browser-suite`, which no gate requires
- **THEN** nothing of it is refused

#### Scenario: An output's own task

- **WHEN** the channel `stable` requires the verdict of `web:dist`, which the gate requires and which makes `web.tar.gz`
- **THEN** nothing of it is refused

### Requirement: Cache entries are kept for at least 14 days

`timber check` SHALL refuse a policy that keeps cache entries for less
than 14 days, naming the key and the days: an earlier pass answers a check
for 7 days, and its files have to outlive it. The given 30 days, and 14,
SHALL pass. No apply and no prune SHALL refuse it.

#### Scenario: Thirteen days

- **WHEN** the policy keeps cache entries for 13 days
- **THEN** it refuses, naming the key in `[cache]`, 13 and 14

#### Scenario: Fourteen days and none written

- **WHEN** the policy keeps them for 14 days, or writes no keeping time
- **THEN** nothing of it is refused
