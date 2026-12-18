# versioning Specification

## Purpose
What timber's tree, its packages and its CI say of timber's version: the
tree carries none, the flake's packages name none, CI holds the binary
to the revision it was built from, and timber makes no version, tag or
release of its own, since timber's publish names and tags each version.

## Requirements

### Requirement: No file of the tree carries timber's version

`Cargo.toml` SHALL give no version, in `[workspace.package]` or in any
crate's `[package]`. `plugins/claude-code/.claude-plugin/plugin.json`
and each entry of `.claude-plugin/marketplace.json` SHALL give no
`version`. `plugins/herdr/herdr-plugin.toml`, whose `version` herdr
requires, SHALL give `unversioned`. `root:versions` SHALL fail naming
each file that gives a version (`no-file-of-a-tree-carries-a-version`).

#### Scenario: The tree as it lands

- **WHEN** `root:versions` reads the tree, whose `Cargo.lock` gives the `0.0.0` that cargo writes for each of timber's crates
- **THEN** it passes

#### Scenario: A manifest that gives a version

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, `version = "0.0.0"` to `Cargo.toml`'s `[workspace.package]` and to the `timber` crate's `[package]`, `"version": "0.1.0"` to the plugin's manifest and to the marketplace's entry, and `version = "0.1.0"` to the herdr manifest
- **THEN** `root:versions` fails over each copy, naming the file and the version it gives

### Requirement: The flake's packages name no version

timber's flake's packages `default` and `timber-verify-wasm` SHALL name
no version and read none from `Cargo.toml`. `default` SHALL give its
build the flake's revision as `TIMBER_REVISION`, which
`timber --version` names
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Each system's packages

- **WHEN** `nix:test` evaluates the flake's packages for each system it gives
- **THEN** `default` is named `timber`, gives no `version` and gives `TIMBER_REVISION` the flake's revision, and `timber-verify-wasm` gives no `version` ("The packages name no version" in `nix/tests/version.nix`)

### Requirement: timber makes no version, tag or release of its own

No workflow line SHALL write a version, make or push a tag, or make a
GitHub release: timber's publish, in `ci.yml`'s `publish` job, tags
each version, and the installation `github` makes each GitHub release.
`cliff.toml` SHALL name no output, so timber takes no release commit,
and no `[bump]`, which `[version]` gives.
`root:versions` SHALL fail naming each such line
(`a-versions-tag-names-the-commit-that-main-landed`,
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`).

#### Scenario: The workflows and git-cliff's file as they land

- **WHEN** `root:versions` reads `.github/workflows/` and `cliff.toml`
- **THEN** no line runs `git tag` but to list tags, pushes a `refs/tags/` ref or a tag, runs `gh release` or names `set-version`, and `cliff.toml` names no `output` and holds no `[bump]`

#### Scenario: A workflow that tags, and a changelog for git-cliff to write

- **WHEN** `root:versions-cases` gives, each in a copy of the tree, a job of `ci.yml` the line `git tag "$TAG"`, a job the line `gh release create "$TAG"`, `cliff.toml`'s `[changelog]` the line `output = "CHANGELOG.md"`, and `cliff.toml` a `[bump]` table
- **THEN** `root:versions` fails over each copy, naming the file and the line

#### Scenario: The publish job tags through timber alone

- **WHEN** `root:versions` reads `ci.yml`'s `publish` job, which runs `timber publish` and `timber follow`
- **THEN** it passes, since no line of the job tags or releases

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

### Requirement: withVersion writes the version beside the binary

Each system's package `default` SHALL give `withVersion`, which takes
three release numbers and gives the package `timber` at that version:
each file of the package copied, `bin/timber` the same bytes, and
`bin/timber.version` holding the version. It SHALL compile nothing. A
text that is not three release numbers SHALL fail its evaluation, naming
it (`whatever-installs-timber-writes-timber-version-beside-its-binary`).

#### Scenario: A version's tag

- **WHEN** `nix:test` evaluates `packages.<system>.default.withVersion "98.76.54"` for each system
- **THEN** its `pname` is `timber`, its `version` is `98.76.54`, its build copies the package's files and writes `98.76.54` to `bin/timber.version`, and it builds nothing of timber's ("withVersion writes the version beside the binary" in `nix/tests/version.nix`)

#### Scenario: Not a version

- **WHEN** `nix:test` evaluates `packages.<system>.default.withVersion "0.88"`
- **THEN** the evaluation fails, naming `0.88`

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
