# Spec Delta

## MODIFIED Requirements

### Requirement: Policy shows the policy in force

`timber policy` SHALL take `--branch` (by default `main`) and `--json`,
and SHALL print the policy for acceptance, and at the branch's landed
head the policy for a layout and every channel the channels answer
lists, the givens beside the repository's own, each with its component,
its policy, its binding, whether it takes prereleases, the claims its
policy requires, its promoters and who may sign a person's move of it
(C.10, 131, 82).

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

### Requirement: Verify names a listing that no bound signer profile reads

`timber verify` SHALL answer unreadable, naming the signer and its
listing, where an entry it counts a claim through lists a signer whose
verifier no signer profile the host binds reads, and SHALL exit 3
(58, `a-listed-signer-that-cannot-be-read-is-unreadable`).

#### Scenario: A signer listed by a key named hello

- **WHEN** the built binary runs `timber verify 0.1.0 --json` on a host binding the host key and the key service, where the policy file at the branch's landed head, which is the version's revision, lists `[signers.x]` with `key = "hello"` among the signers its acceptance requires
- **THEN** it prints an unreadable answer naming `x` and `hello`, and exits 3

## ADDED Requirements

### Requirement: Policy shows the acceptance that judges the landed head's version

`timber policy` SHALL show the policy for acceptance as a new move to the
landed head's version is judged by it: the claims at that landing's
judging revision, or at the landed head where the landing names none,
each with its signers' entries at the landed head
(`each-check-of-a-move-works-out-the-acceptance`). It SHALL name
the revision the claims were read at, and `--json` SHALL carry it as
`acceptance_at`.

#### Scenario: A landing that adds a claim

- **WHEN** the branch's landed head `7b0e3d9` adds a review to `[acceptance]` and names `4f2a9c1` as its judging revision
- **THEN** `timber policy` shows acceptance without the review, saying it was read at `4f2a9c1`, which judged `7b0e3d9`, and with `--json` `acceptance_at` is `4f2a9c1`

#### Scenario: A head that names no judging revision

- **WHEN** the landed head's landing names no judging revision
- **THEN** the acceptance shown is the landed head's own, and `acceptance_at` is the landed head

#### Scenario: A signer the head no longer lists

- **WHEN** `4f2a9c1` requires provenance by `laptop` and by `main`, and the head lists `main` alone
- **THEN** acceptance shows the provenance by `main` alone

#### Scenario: No signer left

- **WHEN** `4f2a9c1` requires provenance by `laptop` alone, and the head does not list it
- **THEN** acceptance shows the provenance as counted by no signer

#### Scenario: A judging revision with no acceptance

- **WHEN** `4f2a9c1` holds no `[acceptance]`
- **THEN** the acceptance is shown absent naming `4f2a9c1`, the other parts are shown, and the exit is 0

### Requirement: Verify names the revision it read the policy at

`timber verify` SHALL name, in its first line and in its JSON as
`policy_at`, the revision it read the audience's policy at.

#### Scenario: Acceptance at a judging revision

- **WHEN** `timber verify 0.2.0` runs, and `0.2.0`'s landing names `4f2a9c1` as its judging revision
- **THEN** the first line says the policy for acceptance was read at `4f2a9c1`, and with `--json` `policy_at` is `4f2a9c1`
