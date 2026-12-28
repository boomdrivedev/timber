## ADDED Requirements

### Requirement: The policy's group holds the installations each channel's followers see

The policy's group SHALL hold a policy to carrying the installations
each channel's followers see as declared, its rig declaring at a landed
revision two installations of one component and a channel whose
followers see both, over the fake policy and over the policy file; its
scenario SHALL cite 131 and 136.

#### Scenario: Stable's followers see two installations

- **WHEN** the rig declares `production`, following `stable`, and `staging`, following `beta`, with `stable`'s followers seeing `staging` and then `production`, at a landed revision
- **THEN** channels answers `stable` with `staging` and `production`, in that order, as the installations its followers see, and `beta` with none
