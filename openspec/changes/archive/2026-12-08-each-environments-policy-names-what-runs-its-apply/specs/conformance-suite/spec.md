## MODIFIED Requirements

### Requirement: The policy's environments

The policy's group SHALL hold a policy to 136, its rig declaring at a
landed revision a waiting environment and one that moves on its own,
each with a target's profile and settings, the one that moves on its own
applied by a kind and the waiting one naming nothing that runs its
apply; its scenarios SHALL cite 136, and 136 SHALL leave the register in
the commit whose scenario first cites it (rule core.33).

#### Scenario: Environments declared

- **WHEN** the rig declares `cache`, following `beta` with a target and applied by the kind `timber/apply`, and `prod`, manual and following `stable` and approved by one signer, naming nothing that runs its apply, at a landed revision
- **THEN** environments answers both, `prod` following the channel made for it and waiting on that signer, each with its target and what runs its apply as declared

#### Scenario: None declared

- **WHEN** environments is asked at a revision that declares none
- **THEN** it answers an empty list, not absent

## ADDED Requirements

### Requirement: Apply over the fakes whatever runs it

The apply group SHALL hold a scenario that applies an environment
applied by the CI service `github-actions` as the group applies one
naming nothing that runs its apply, citing 88 and 136
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: An environment applied by CI, applied over the fakes

- **WHEN** the group's `cache` is applied by the CI service `github-actions`, its channel's head carries every claim its policy requires, and the fake target runs another digest
- **THEN** the fake target records the same calls and one apply of the head's index, as for `cache` naming nothing, and the answer names them
