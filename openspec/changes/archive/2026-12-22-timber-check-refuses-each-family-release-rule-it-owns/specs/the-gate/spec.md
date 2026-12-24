# Spec Delta

## MODIFIED Requirements

### Requirement: timber's own policy passes timber check in a task of its own

`cli:policy` SHALL run `timber check`, built from the tree, over timber's
own checkout. It SHALL carry the tag `check-timber` and no other, and no
other task SHALL carry that tag. Its key SHALL change with the policy,
`.config/sluice.toml`, each workflow and what the program is built from,
which is its pin
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).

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
