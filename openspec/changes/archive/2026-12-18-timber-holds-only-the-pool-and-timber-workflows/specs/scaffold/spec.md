## RENAMED Requirements

- FROM: `### Requirement: CI builds the flake and runs no layer of checks`
- TO: `### Requirement: The gate builds the flake, and no workflow runs a layer of checks`

## MODIFIED Requirements

### Requirement: The gate builds the flake, and no workflow runs a layer of checks

timber's repository SHALL keep no CI workflow of its own: its workflows
are sluice's pool and `timber.yml`. Main's gate SHALL require
`nix:build`, which builds the flake on deneb. No workflow SHALL run a
layer of checks or a commit check
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: The workflow

- **WHEN** `.github/workflows/` is listed
- **THEN** it holds `sluice.yml`, `sluice-pr.yml` and `timber.yml`, and no `ci.yml`

#### Scenario: The gate requires no job of CI's

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** each branch it names requires moon's tasks by the tags `#check-static` and `#check-fast`, `main` adds the archives' tasks and `nix:build`, and no branch requires a job of a workflow
