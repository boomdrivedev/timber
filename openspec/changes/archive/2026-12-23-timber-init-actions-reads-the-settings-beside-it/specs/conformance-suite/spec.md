# Spec Delta

## ADDED Requirements

### Requirement: The policy's group holds the workflow's policy

The policy's group SHALL hold a policy to answering what the checkout
declares for timber's workflow, its rig declaring in the checkout, and at
no revision, one channel pattern, one installation applied in CI and one
commit of timber's action, over the fake policy and over the policy file;
its scenario SHALL cite 136.

#### Scenario: A checkout's policy at no revision

- **WHEN** the rig's checkout declares the pattern `alpha/*` moved by `bolt/*`, the installation `cache`, following `beta` and applied by the CI service `github-actions`, and the action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`, and its landed revision declares none of them
- **THEN** the workflow's policy answers the three, and installations at the landed revision answers none
