# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The fake policy answers the commit of timber's action a test sets`
- TO: `### Requirement: The fake policy answers the workflow's policy that a test sets`

## MODIFIED Requirements

### Requirement: The fake policy answers the workflow's policy that a test sets

The fake policy SHALL answer, for timber's workflow, the channel
patterns, the installations and the commit of timber's action that a
test sets for the checkout, and none of each where the test sets none. It
SHALL answer none of what a test sets at a revision there. It SHALL
record each call and let a test script its answer unreadable.

#### Scenario: A commit set

- **WHEN** a test sets `ac1f56638787cfcb935fb41984584ae95ca201f5` as timber's action's commit, and the core makes the workflow
- **THEN** the fake policy answers that commit, and its calls hold the one ask, which names no revision

#### Scenario: An installation at a revision alone

- **WHEN** a test declares an installation at a revision, and sets nothing for the checkout
- **THEN** the workflow's policy names no installation
