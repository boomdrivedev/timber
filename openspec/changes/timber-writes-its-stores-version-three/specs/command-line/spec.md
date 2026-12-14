## MODIFIED Requirements

### Requirement: Policy shows the policy in force

`timber policy` SHALL take `--branch` (by default `main`) and
`--json`, and SHALL print, at the branch's landed head, the policy for
acceptance, the claims each version requires, and the policy for a
layout, and every channel the channels answer lists, the givens beside
the repository's own, each with its component, its policy, its binding,
whether it takes prereleases, the claims its policy requires, its
promoters and who may sign a person's move of it (C.10, 131, 82).

#### Scenario: The givens beside a line

- **WHEN** `timber policy --json` runs in a repository whose landed head holds a policy file with `[acceptance]` and `[channels.stable]` requiring a rebuild
- **THEN** the printed JSON is the core's answer value for value, listing `beta` auto with releases alone and `stable` manual and bound to `beta` requiring the rebuild, and the exit is 0

#### Scenario: No given held off

- **WHEN** `timber policy` runs at a head whose file writes no channel and declares no component
- **THEN** it shows `beta`, auto, and `stable`, manual and bound to `beta`, and nothing held off, since the shipped givens hold no channel off, and with `--json` the same channels answer, value for value with the core's

#### Scenario: The givens held off, beneath the table

- **WHEN** the policy's channels answer holds two givens held off, `canary`, which would be auto with prereleases and which `[channels.canary]` switches on, and `extended`, which would be manual and bound to `stable` and which `[channels.extended]` switches on
- **THEN** beneath the channels in force it shows `canary`, auto, prereleases too, switched on by `[channels.canary]`, and `extended`, manual, bound to `stable`, switched on by `[channels.extended]`, and with `--json` the same channels answer, held givens and all, value for value with the core's

#### Scenario: A given switched on leaves the held part

- **WHEN** the policy's channels answer lists `canary` among the channels in force and holds `extended` alone off
- **THEN** `canary` is shown among the channels in force and not beneath them, and `extended` alone is shown held off

#### Scenario: alpha and its approvers shown

- **WHEN** `timber policy` runs at a head whose file holds `[channels.alpha]` naming `prereleases = true`, and `[channels.stable]` naming `approvers = ["@release"]`
- **THEN** it shows `alpha` auto with prereleases, and `stable` manual, signed for a person by a member of `@release`, saying timber reads no team's members, so no one counts, and with `--json` `stable`'s approvers name `@release`

#### Scenario: A channel that names no approvers shown

- **WHEN** `timber policy` runs at a head whose file lets `main` and `desk` claim a promotion and names no `approvers`
- **THEN** it shows `beta` and `stable` each promoted by `main` and `desk`, and signed for a person by any member that may claim a promotion, and names no gate

#### Scenario: No layout policy

- **WHEN** `timber policy` runs at a head whose file holds no `[layout]`
- **THEN** the layout is shown absent naming the audience, the channels are shown, and the exit is 0

#### Scenario: A head not landed

- **WHEN** the landing answers that the branch has not landed its head
- **THEN** it exits 1 naming the branch and the revision, and the policy is not asked

### Requirement: Policy shows the counted approvers and each change that waits

`timber policy` SHALL show who may sign a person's move of each channel
as its counted approvers: a member of each team it names, saying timber
reads no team's members, or any member that may claim a promotion.
Beneath the table it SHALL show each change that waits: the head's
revision and the policy's digest, and for each channel what it adds,
removes or changes and who may sign it. With `--json`, it SHALL print
the core's answer, the statement to sign among it.

#### Scenario: A change that waits shown

- **WHEN** `timber policy` runs at a head that lets `alice` claim a promotion beside `chuck`, `stable` naming no approvers and its counted approver `chuck`, with no signed policy over it
- **THEN** it shows `stable` signed for a person by any member that may claim a promotion, and beneath the table the head's revision and the policy's digest, `alice` added to `stable` and `chuck` as who may sign it

#### Scenario: The statement in JSON

- **WHEN** `timber policy --json` runs at the same head
- **THEN** the printed JSON is the core's answer value for value, holding the statement of the kind `policy_change` over the head's policy file, and the exit is 0

#### Scenario: Nothing waits

- **WHEN** `timber policy` runs at a head whose approvers of each channel are its counted approvers
- **THEN** it shows no change that waits

## REMOVED Requirements

### Requirement: Policy shows each approver as a member under its root

**Reason**: A channel's approvers are teams of the account, never members `[signers]` lists, so no approver is shown as a member under a root (`every-gate-names-its-approvers-as-members`).

**Migration**: `timber policy` shows the teams a channel names, or any member that may claim a promotion where it names none, as `Policy shows the counted approvers and each change that waits` says.
