## MODIFIED Requirements

### Requirement: The policy for a channel names its promoters, its askers and its binding

The policy for a channel SHALL name its promoters, who may sign the
policy's move of it (a-channel-move-is-signed-by-whoever-makes-it), and
its approvers, the teams of the account it names
(`every-gate-names-its-approvers-as-members`); where the channel names
none, it SHALL say so and answer each member the policy lets claim a
promotion as one that may sign a person's move (C.10). The policy for a
channel bound to another SHALL name the channel it is bound to (83).

#### Scenario: A bound channel's policy

- **WHEN** policy-for is asked for `stable`, bound to `beta`
- **THEN** it names `beta` as the channel it is bound to, its promoters and its approvers

#### Scenario: A channel that names a team

- **WHEN** policy-for is asked for `rc`, whose policy names the team `@release` as its approvers
- **THEN** it names `@release` as `rc`'s approvers, and no member as one that may sign a person's move of it

#### Scenario: A channel that names no approvers

- **WHEN** policy-for is asked for `stable`, which names no approvers, and the policy lets `main`, a workflow, and `chuck` and `dana`, members, claim a promotion
- **THEN** it answers that `stable` names no approvers, and `chuck` and `dana` as the signers that may sign a person's move of it

### Requirement: The drive store records each channel's gate with its policy

The drive store SHALL record, with each channel of a policy it is given, the
channel's promotion policy, the claims a move into it requires and the
teams it names as its approvers, each `@<name>`, and SHALL answer the policies it
holds with each channel's gate as recorded
(`a-stores-gate-records-use-the-gates-words`, 65, 136). A policy
recorded before the gate's words SHALL answer each of its channels with
no promotion policy, no claim and no approver.

#### Scenario: A policy's gates recorded and read back

- **WHEN** a policy of revision `4f2a9c1` on `main` declaring `beta` of `lib`, auto and requiring a verdict of `test` from `landing`, and `stable` of `lib`, manual, bound to `beta`, requiring that verdict and naming the team `@release` as its approvers, is recorded, and the policies are asked
- **THEN** the record answers held, and the drive store answers that policy as it was given, each channel with its promotion policy, its claims in order and its approvers

#### Scenario: A declared policy's JSON

- **WHEN** a declared policy whose `stable` is manual, requires a verdict of `test` from `landing` and names the team `@release` as its approvers is written as JSON and read back
- **THEN** `stable` holds `"policy": "manual"`, `"require"` with that verdict's kind, check and signers, and `"approvers": ["@release"]`, and reads back the same

#### Scenario: A channel recorded with no gate

- **WHEN** a declared policy's JSON whose channel holds no `policy`, `require` or `approvers` is read
- **THEN** the channel reads as having no promotion policy, no claim and no approver

### Requirement: A policy that changes a channel's gate is another policy

The drive store SHALL count each channel's gate in what a policy declares, so
a policy that differs from the repository's newest only in a channel's
promotion policy, its claims or its approvers SHALL be written, and one
whose gates are the newest's SHALL be answered held and written once
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: stable made auto by a later landing

- **WHEN** a policy whose `stable` is manual is recorded for revision `4f2a9c1`, and the same policy with `stable` auto for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers two policies, the first naming `4f2a9c1` and `stable` manual, the second `7b0e3d9` and `stable` auto

#### Scenario: An approver added

- **WHEN** a policy whose `stable` names the team `@release` is recorded, and then the same policy whose `stable` names `@release` and `@ops`
- **THEN** the drive store answers two policies, the second naming both teams

#### Scenario: A policy recorded before the gate's words

- **WHEN** the drive store holds a policy recorded before the gate's words, and the same installations and channels are recorded with their gates
- **THEN** the record answers held, and the drive store answers two policies, the second with each channel's gate

#### Scenario: The same gates declared by two landings

- **WHEN** a policy whose `stable` is manual with the team `@release` as its approvers is recorded for revision `4f2a9c1` and then for revision `7b0e3d9`
- **THEN** both answer held, and the drive store answers one policy, naming `4f2a9c1`
