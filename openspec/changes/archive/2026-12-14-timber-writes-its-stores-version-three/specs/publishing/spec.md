## MODIFIED Requirements

### Requirement: A publish hands the drive store each channel's gate

A publish SHALL read, at the landed revision, the policy for acceptance
and for each channel in force, and hand the drive store each channel with its
promotion policy, the claims each version requires followed by the
channel's own, and each team it names as its approvers
(`a-stores-gate-records-use-the-gates-words`,
`every-gate-names-its-approvers-as-members`, 65, 136). An absent
acceptance SHALL require no claim, as a check of a move reads it.

#### Scenario: A manual stable recorded with its gate

- **WHEN** a revision whose acceptance requires a verdict of `test` from `landing`, and whose `stable` is manual, requires a review from `qa` and names the team `@release` as its approvers, is published as `0.2.0` of `lib`
- **THEN** the fake drive store records the policy before the publish of `0.2.0`, naming `stable` manual, requiring the verdict and then the review, with the approvers `@release`

#### Scenario: No acceptance declared

- **WHEN** a revision whose file holds no `[acceptance]`, and whose `beta` writes no line, is published
- **THEN** the fake drive store records the policy naming `beta` auto, requiring no claim and naming no approver
