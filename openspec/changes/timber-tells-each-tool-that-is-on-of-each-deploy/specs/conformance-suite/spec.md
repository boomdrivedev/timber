# Spec Delta

## ADDED Requirements

### Requirement: The policy's group holds the tools told of each deploy

The policy's group SHALL hold a policy to answering, at a revision and for
the checkout, each tool that is told of deploys with its adapter, its
credential's name and the installations it is told of, and none where the
policy names none, over the fake policy and over the policy file.

#### Scenario: One tool told of one installation

- **WHEN** the rig declares `site/production`, `site/staging` and a tool told of `site/production` alone, with a credential
- **THEN** the policy answers that tool with its credential's name and `site/production` alone, and at a revision that declares no tool it answers none

### Requirement: Telling of a deploy over the fakes

The core's group for apply SHALL hold an apply to telling `started` before
the target is asked and `succeeded` after the report is recorded, to
`failed` where the target fails, and to one answer whether or not a tool
takes anything.

#### Scenario: A deploy told in order

- **WHEN** an apply deploys to an installation that one tool is told of
- **THEN** the fakes record `started`, the target's apply, the report's record and `succeeded`, in that order

#### Scenario: A tool that takes nothing

- **WHEN** the same apply runs with that tool made to fail
- **THEN** the apply's answer and its report are the same, but for the moment of each
