## MODIFIED Requirements

### Requirement: timber makes no version, tag or release of its own

No workflow line SHALL write a version, make or push a tag, or make a
GitHub release: timber's publish, in `timber.yml`'s job, tags each
version, and the installation `github` makes each GitHub release.
`cliff.toml` SHALL name no output, so timber takes no release commit,
and no `[bump]`, which `[version]` gives.
`root:versions` SHALL fail naming each such line
(`a-versions-tag-names-the-commit-that-main-landed`,
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`).

#### Scenario: The workflows and git-cliff's file as they land

- **WHEN** `root:versions` reads `.github/workflows/` and `cliff.toml`
- **THEN** no line runs `git tag` but to list tags, pushes a `refs/tags/` ref or a tag, runs `gh release` or names `set-version`, and `cliff.toml` names no `output` and holds no `[bump]`

#### Scenario: A workflow that tags, and a changelog for git-cliff to write

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, a job of `timber.yml` the line `git tag "$TAG"`, a job the line `gh release create "$TAG"`, `cliff.toml`'s `[changelog]` the line `output = "CHANGELOG.md"`, and `cliff.toml` a `[bump]` table
- **THEN** `root:versions` fails over each copy, naming the file and the line

#### Scenario: The publish job tags through timber alone

- **WHEN** `root:versions` reads `timber.yml`'s job, whose one step is timber's action
- **THEN** it passes, since no line of the job tags or releases

### Requirement: nix:build holds the flake's binary to the commit it built

`nix:build`, tagged `check-flake`, SHALL build the flake's `default`
package with `nix build .#default` and fail unless the binary's
`timber --version` names the commit built as its revision. It SHALL
read no version of the package
(`timbers-binary-names-its-revision-and-its-build`). Main's gate SHALL
require it, on deneb.

#### Scenario: The build task

- **WHEN** `root:versions` reads `nix/moon.yml`
- **THEN** the task `build` runs `nix build .#default` and fails unless `timber --version` begins `timber revision $(git rev-parse HEAD), built by `, and it runs no `nix eval` of the package's version

#### Scenario: A build task that holds the binary to nothing

- **WHEN** `root:versions-cases` removes, in a copy of the tree, the build task's line that matches `timber --version` to the commit
- **THEN** `root:versions` fails over the copy, naming `nix/moon.yml`'s build task
