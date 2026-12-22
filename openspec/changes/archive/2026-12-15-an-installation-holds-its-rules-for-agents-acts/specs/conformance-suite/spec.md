## ADDED Requirements

### Requirement: The policy's group holds each installation's rules for agents' acts

The policy's group SHALL hold a policy to carrying each installation's
rules for agents' acts, its rig declaring at a landed revision one
installation whose acts go at once, one whose acts wait on approvers
and an access of their own, and a manual installation that writes no
rules, over the fake policy and over the policy file; its scenario SHALL
cite 136.

#### Scenario: Three installations' rules for agents' acts

- **WHEN** the rig declares `cache`, following `beta`, its agents' acts `auto`; `stage`, following `beta`, its agents' acts `manual`, waiting on `@ops`, with the access `30m`; and `prod`, manual and following `stable`, approved by `@release`, writing no rules for agents' acts, at a landed revision
- **THEN** installations answers `cache` with its agents' acts `auto`, naming no approver and no access; `stage` with its agents' acts `manual`, waiting on `@ops`, with the access `30m`; and `prod` with its agents' acts `manual`, waiting on `@release`, with no access
