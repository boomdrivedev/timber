# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A check is named on a verdict alone`
- TO: `### Requirement: A check is named on a verdict or a required check alone`

## MODIFIED Requirements

### Requirement: A check is named on a verdict or a required check alone

A `require` entry naming `check` SHALL be of kind `verdict` or `check`;
one of any other kind naming `check` SHALL be unreadable naming the
table, the kind and `check`, since a check is the landing's name of a
verdict and no check of a move reads one on another kind.

#### Scenario: A review naming a check

- **WHEN** `[channels.stable]` requires `{ kind = "review", check = "cli:test", signers = ["qa"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]`, `review` and `check`

## ADDED Requirements

### Requirement: A channel requires a check of a version by its name

A `require` entry of kind `check` SHALL name the check by its task, its
project and its name, as a verdict's check does, and the signers that count for it. One naming no `check` SHALL be
unreadable naming the table, the kind and `check`, and one naming
`suite`, `installation` or `soak_time` SHALL be unreadable naming the
table, the kind and that key.

#### Scenario: stable's two checks

- **WHEN** `[channels.stable]` requires `{ kind = "check", check = "cli:test-tools", signers = ["forge"] }` and then the same of `cli:test-e2e`
- **THEN** the policy for `stable` answers two required checks, `cli:test-tools` and `cli:test-e2e`, in that order, each counted from `forge`

#### Scenario: An entry naming no check

- **WHEN** `[channels.stable]` requires `{ kind = "check", signers = ["forge"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]`, the kind `check` and the key `check`

#### Scenario: A check naming an installation

- **WHEN** `[channels.stable]` requires a `check` entry that names `installation = "staging"`
- **THEN** the policy file is unreadable naming `[channels.stable]`, the kind `check` and `installation`

### Requirement: A required check names a task and never a tag

A `require` entry of kind `check` whose `check` starts with `#` SHALL be
unreadable naming the table and the name, and saying that a check is
named by its task, since a signed result names tasks and never a tag
(`timber-asks-for-the-checks-that-a-channel-requires-of-a-version`).

#### Scenario: A check naming a tag

- **WHEN** `[channels.stable]` requires `{ kind = "check", check = "#check-tools", signers = ["forge"] }`
- **THEN** the policy file is unreadable naming `[channels.stable]` and `#check-tools`, and says that a check is named by its task

### Requirement: A required check is answered as asked of the version once

The profile SHALL answer each required check as asked of the version once
and of no artifact, read from its kind alone. The file SHALL gain no key
for it.

#### Scenario: A check beside a rebuild

- **WHEN** `[channels.stable]` requires the check `cli:test-tools` from `forge` and then a rebuild from `box`
- **THEN** the policy for `stable` answers the check asked of the version once and the rebuild asked of built artifacts alone, in that order

### Requirement: A check is required by a channel alone

An entry of kind `check` SHALL be read in a channel's table and in the
`require` of an installation that makes a channel. In `[acceptance]`,
`[layout]` or `[upstream]` it SHALL be unreadable naming the table and
the kind, since each of those is judged of a version's files.

#### Scenario: Acceptance requiring a check

- **WHEN** `[acceptance]` requires a `check` entry of `cli:test-tools` from `forge`
- **THEN** the policy file is unreadable naming `[acceptance]` and the kind `check`

#### Scenario: A canary's check

- **WHEN** the installation `eu` comes after `us` and its `require` holds a `check` entry of `cli:test-e2e` from `forge`
- **THEN** the policy for the channel `eu` requires that check

### Requirement: A channel that takes each publish requires no check

A `check` entry in the table in force of an auto channel bound to no
other SHALL be unreadable naming the table and the check, since that
channel takes each publish at once, before a check of the version runs. A
manual channel, or one bound to another, MAY require one.

#### Scenario: beta requiring a check

- **WHEN** `[channels.beta]`, auto and bound to no other, requires the check `cli:test-tools`
- **THEN** the policy file is unreadable naming `[channels.beta]` and `cli:test-tools`

### Requirement: No signer is named for the kind check

A signer whose `kinds` hold `check` SHALL be unreadable naming the
signer's table and the kind: a signer makes a verdict, and `check` is
what a channel requires. The signers of a required check SHALL be read as
those of a verdict are, each counted by its own `kinds` and `checks`.

#### Scenario: A signer of the kind check

- **WHEN** `[signers.forge]` holds `kinds = ["check"]`
- **THEN** the policy file is unreadable naming `[signers.forge]` and `check`

#### Scenario: A signer that may claim the verdict

- **WHEN** `[signers.forge]` holds `kinds = ["verdict"]` and `checks = ["cli:test-tools"]`, and `stable` requires the check `cli:test-tools` from `forge`
- **THEN** the policy for `stable` names `forge` for it, who may claim a verdict of `cli:test-tools`
