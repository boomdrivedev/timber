## MODIFIED Requirements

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
- **THEN** each branch it names requires moon's tasks by the tags `#check-static` and `#check-fast`, and no check of CI's
