## ADDED Requirements

### Requirement: nix:build holds the flake's binary to the commit it built

`nix:build`, tagged `check-flake`, SHALL build the flake's `default`
package with `nix build .#default` and fail unless the binary's
`timber --version` names the commit built as its revision. It SHALL
read no version of the package
(`timbers-binary-names-its-revision-and-its-build`). CI's build job
SHALL run it, and no gate SHALL require it.

#### Scenario: The build task

- **WHEN** `root:versions` reads `nix/moon.yml` and `.github/workflows/ci.yml`
- **THEN** the task `build` runs `nix build .#default` and fails unless `timber --version` begins `timber revision $(git rev-parse HEAD), built by `, it runs no `nix eval` of the package's version, and CI's build job runs `moon run nix:build`

#### Scenario: A build task that holds the binary to nothing

- **WHEN** `root:versions-cases` removes, in a copy of the tree, the build task's line that matches `timber --version` to the commit, or CI's build job's `moon run nix:build`
- **THEN** `root:versions` fails over each copy, naming `nix/moon.yml`'s build task or `ci.yml`'s build job

## MODIFIED Requirements

### Requirement: Each commit since the newest tag is conventional

`root:commits`, tagged `check-static`, SHALL check that each commit
since the newest `v*` tag by version is a Conventional Commit, as
`.versionrc` says one is, since timber's publish names each version
from those commits
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).
It SHALL run the commit hook's convco with `--config .versionrc`
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: The conventional job

- **WHEN** `root:versions` reads the root project's `moon.yml`
- **THEN** the task `commits` runs `convco check --config .versionrc` over the range that starts at the first of `git tag --list 'v*' --sort=-v:refname`, with no `git describe`

#### Scenario: A range that starts elsewhere

- **WHEN** `root:versions-cases` gives, in a copy of the tree, the commits task's range a start of `git describe --tags --abbrev=0`
- **THEN** `root:versions` fails over the copy, naming `moon.yml`'s commits task

## REMOVED Requirements

### Requirement: CI holds main's binary to the commit it built

**Reason**: No job runs a `--version` check by its own commands
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

**Migration**: CI's build job runs `nix:build`, as "nix:build holds the
flake's binary to the commit it built" gives.
