# Spec Delta

## MODIFIED Requirements

### Requirement: A `ci` binding names a CI service the cloud starts

A `ci` binding SHALL name `github-actions`, whose job the cloud starts, or
`codebuild`, a build in the team's own AWS account. Any other SHALL make the channels and the installations
unreadable, naming the installation's table and the service, and saying
that a CI service that nothing here starts is bound as a `schedule`
(`an-apply-runs-wherever-the-operator-binds-it`).

#### Scenario: GitLab named as the CI

- **WHEN** `[installations.site]` names `runs = { ci = "gitlab" }`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `gitlab`, saying that a CI service that nothing here starts is bound as a `schedule`

#### Scenario: A build in the team's AWS account

- **WHEN** `[installations.site]` names `runs = { ci = "codebuild" }`, and `[ci.codebuild]` names a project and a region
- **THEN** the installations answer `site` applied by the CI service `codebuild`

### Requirement: Only an installation applied in CI names a setup

A `setup` that names a setup, on an installation whose `runs` does not name
`ci = "github-actions"` or that writes no `runs`,
SHALL make the channels and the installations unreadable, naming the
installation's table and `setup`, and saying that only an installation that
`github-actions` applies names a setup: a kind's host and a scheduler's machine
keep their own tools, and a build's image holds its own (`an-installation-applied-in-ci-names-its-setup`).

#### Scenario: A kind's installation naming a setup

- **WHEN** `[installations.cache]` names `runs = { kind = "timber/apply" }` and `setup = "proto"`
- **THEN** the channels and the installations are unreadable naming `[installations.cache]` and `setup`, saying only an installation that `github-actions` applies names a setup

#### Scenario: A build's installation naming a setup

- **WHEN** `[installations.site]` names `runs = { ci = "codebuild" }` and `setup = "proto"`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: An installation naming a setup and no `runs`

- **WHEN** `[installations.site]` names `channel = "stable"` and `setup = "proto"`, and no `runs`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `setup`

#### Scenario: A scheduler's installation naming no setup

- **WHEN** `[installations.close]` names `runs = { schedule = "dagu" }` and `setup = []`
- **THEN** the installations answer `close` applied by the scheduler `dagu`, naming no setup
