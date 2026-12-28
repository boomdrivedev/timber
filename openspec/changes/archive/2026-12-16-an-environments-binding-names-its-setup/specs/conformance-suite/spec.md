# Spec Delta

## ADDED Requirements

### Requirement: The policy's group holds each installation's setup

The policy's group SHALL hold a policy to carrying each installation's
setup as declared, its rig declaring at a landed revision one
installation applied in CI with one setup, one with two setups in the
order of their install, and one applied in CI naming none, over the
fake policy and over the policy file; its scenario SHALL cite 136.

#### Scenario: Three installations' setups

- **WHEN** the rig declares `cache`, following `beta`, applied by the CI service `github-actions` with the setup `proto`; `stage`, following `beta`, applied by the CI service `github-actions` with the setup `mise` and then `proto`; and `prod`, manual and following `stable`, applied by the CI service `github-actions` and naming no setup, at a landed revision
- **THEN** installations answers `cache` with the setup `proto`, `stage` with the setup `mise` and then `proto`, and `prod` naming no setup
