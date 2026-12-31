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

### Requirement: A workflow whose publish runs elsewhere runs on the dispatch alone

Where the checkout's policy names `codebuild`, a kind or a scheduler for its
publish, the workflow SHALL run on `workflow_dispatch` alone, with no `push` and
no `delete`, and its job SHALL name no condition. Its header SHALL name what
starts a publish (`a-publish-names-what-runs-it-as-an-apply-does`).

#### Scenario: A publish in AWS and a deploy on GitHub

- **WHEN** the policy names `codebuild` for its publish, declares `alpha/*` moved by `bolt/*`, and an installation that `github-actions` applies
- **THEN** the workflow's `on` holds `workflow_dispatch` with its inputs and nothing else, the job names no `if`, and the header names `codebuild`

#### Scenario: The publish goes back to GitHub

- **WHEN** the policy names `github-actions` again, and `timber init actions --force` runs
- **THEN** the file is the one that a policy with no `[publish]` gives

## ADDED Requirements

### Requirement: The job ends within an hour

The job SHALL name `timeout-minutes: 60`, so no run of an apply in it goes on after
its start lapsed (`one-apply-of-an-installation-runs-at-a-time`).

#### Scenario: The job's bound

- **WHEN** `timber init actions` writes the workflow
- **THEN** its one job holds `timeout-minutes: 60`
