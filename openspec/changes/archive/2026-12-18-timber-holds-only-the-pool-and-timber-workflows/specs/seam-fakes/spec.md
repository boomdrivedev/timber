## ADDED Requirements

### Requirement: The fake policy answers the commit of timber's action a test sets

The fake policy SHALL answer, at every revision, the commit of timber's
action that a test sets, and none where the test sets none. It SHALL
record each call and let a test script its answer unreadable.

#### Scenario: A commit set

- **WHEN** a test sets `ac1f56638787cfcb935fb41984584ae95ca201f5` as timber's action's commit, and the core makes the workflow
- **THEN** the fake policy answers that commit, and its calls name the revision
