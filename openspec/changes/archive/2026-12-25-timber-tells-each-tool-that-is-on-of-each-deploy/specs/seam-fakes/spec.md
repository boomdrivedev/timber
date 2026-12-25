# Spec Delta

## ADDED Requirements

### Requirement: The fake policy answers the tools a test sets

The fake policy SHALL answer, at a revision and for the checkout, the tools
told of each deploy that a test set, and none where it set none. The call
SHALL be recorded and faultable as installations is.

#### Scenario: A tool set at one revision

- **WHEN** a test sets `tracker`, told of `site/production`, at one revision, and asks that revision and another
- **THEN** the first answer is `tracker` as set, and the second is none

### Requirement: The fake tools record what they are told

The fake tools SHALL record each state that a tool is told, in order among
the calls of the other seams, with the deploy and the names of the keys it
was handed, and each untold line. A test SHALL be able to make a tool take
nothing, with words of its own.

#### Scenario: A tool made to fail

- **WHEN** a test makes `tracker` take nothing, answering `503`, and an apply deploys
- **THEN** the fake records `started` and `succeeded` as tried, and two untold lines that hold `503`
