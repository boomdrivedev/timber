# Spec Delta

## ADDED Requirements

### Requirement: The policy's group holds what starts a publish

The policy's group SHALL hold a policy to answering what starts a publish at the
revision that declares it: each of a CI service, a kind and a scheduler, a build
in AWS with its project and its region, and none at a revision that declares
none. It SHALL run over the fake policy and over the policy file.

#### Scenario: Two revisions

- **WHEN** the rig declares the CI service `codebuild` with a project and a region at one landed revision, and nothing at the one before
- **THEN** the policy answers the three at the first, and none at the other

## MODIFIED Requirements

### Requirement: The policy's group holds the workflow's policy

The policy's group SHALL hold a policy to answering what the checkout
declares for timber's workflow, its rig declaring in the checkout, and at
no revision, one binding of a publish, one channel pattern, one installation applied in CI and one
commit of timber's action, over the fake policy and over the policy file;
its scenario SHALL cite 136.

#### Scenario: A checkout's policy at no revision

- **WHEN** the rig's checkout declares a publish started by the scheduler `launchd`, the pattern `alpha/*` moved by `bolt/*`, the installation `cache`, following `beta` and applied by the CI service `github-actions`, and the action's commit `ac1f56638787cfcb935fb41984584ae95ca201f5`, and its landed revision declares none of them
- **THEN** the workflow's policy answers the four, and installations at the landed revision answers none
