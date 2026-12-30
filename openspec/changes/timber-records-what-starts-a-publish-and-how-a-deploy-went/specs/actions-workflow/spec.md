# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The workflow runs on the cloud's dispatch with its six inputs`
- TO: `### Requirement: The workflow runs on the cloud's dispatch with its inputs`

## MODIFIED Requirements

### Requirement: The workflow runs on the cloud's dispatch with its inputs

The workflow SHALL run on `workflow_dispatch` with the inputs the cloud's
dispatch sends and no other: `drive`, required, and, each optional,
`component`, `environment`, the installation's name, <!-- boom: allow environment -->
`channel`, `after`, `machine` and `start`, the start that the job's apply
runs under (`timber-runs-in-a-ci-job-by-its-own-action`).

#### Scenario: The dispatch's inputs

- **WHEN** `timber init actions` writes the workflow
- **THEN** `workflow_dispatch`'s `inputs` are `drive: {required: true}`, `component: {}`, `environment: {}`, `channel: {}`, `after: {}`, `machine: {}` and `start: {}`, in that order, and no other <!-- boom: allow environment -->

## ADDED Requirements

### Requirement: The job ends within an hour

The job SHALL name `timeout-minutes: 60`, so no run of an apply in it goes on after
its start lapsed (`one-apply-of-an-installation-runs-at-a-time`).

#### Scenario: The job's bound

- **WHEN** `timber init actions` writes the workflow
- **THEN** its one job holds `timeout-minutes: 60`
