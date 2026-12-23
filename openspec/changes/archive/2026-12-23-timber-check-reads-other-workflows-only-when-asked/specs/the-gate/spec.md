# Spec Delta

## MODIFIED Requirements

### Requirement: timber check reads timber's own checkout in a task of its own

`cli:policy` SHALL run `timber check --strict-workflows`, built from the
tree, over timber's own checkout. It SHALL be the one task with the tag
`check-timber`, its only tag. Its key SHALL change with the policy,
`.config/sluice.toml`, each workflow and the program's sources, its pin
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`). No gate
SHALL require it while `timber.yml` hands its credentials through the
action's input, which `timber check` refuses.

#### Scenario: The credentials of timber.yml

- **WHEN** `cli:policy` runs while `timber.yml` gives timber's action the input `credentials`
- **THEN** it fails with one refusal, naming `.github/workflows/timber.yml` and `jobs.timber.env`, and no gate required it

#### Scenario: The task

- **WHEN** moon lists the tasks tagged `check-timber`
- **THEN** it lists `cli:policy` alone, whose one tag it is

#### Scenario: A change to the policy

- **WHEN** `.config/timber.toml` changes, and nothing else
- **THEN** `cli:policy` runs again

#### Scenario: A change to a gate or a workflow

- **WHEN** `.config/sluice.toml` or a file of `.github/workflows/` changes, and nothing else
- **THEN** `cli:policy` runs again

#### Scenario: A change to the site

- **WHEN** a page under `site/` changes, and nothing else
- **THEN** `cli:policy` replays from moon's cache

#### Scenario: A workflow that runs a check

- **WHEN** a workflow `ci.yml` of timber's runs `cargo test`, and `cli:policy` runs
- **THEN** one of its refusals names `.github/workflows/ci.yml` and `cargo test`
