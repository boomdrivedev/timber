## ADDED Requirements

### Requirement: CI builds the flake and runs no layer of checks

timber's CI, `.github/workflows/ci.yml`, SHALL run on each push to
`main` and on each pull request. Its job `build`, the one job that
installs Nix, SHALL build the flake on Linux and on macOS by
`moon run nix:build`. CI SHALL run no layer of checks and no commit
check (`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: The workflow

- **WHEN** `.github/workflows/ci.yml` is read
- **THEN** it runs on pushes to `main` and on pull requests, its jobs are `landing`, `build` and `publish`, and `build` runs `devenv shell -- moon run nix:build` on `ubuntu-latest` and on `macos-latest`, with each action named by a full commit hash

#### Scenario: The gate requires no job of CI's

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** each branch it names requires moon's tasks by the tag `#check-static`, and no check of CI's

## REMOVED Requirements

### Requirement: CI builds the flake and runs the fast layer

**Reason**: No job runs a tier of checks by its own commands, and the
fast layer runs by hand under the person's ruling of 2026-12-03
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

**Migration**: `moon run ':#check-fast'` in the devenv shell, by hand.
CI's build job runs `nix:build`, as "CI builds the flake and runs no
layer of checks" gives.
