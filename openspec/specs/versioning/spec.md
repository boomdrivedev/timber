# versioning Specification

## Purpose
What timber's tree, its packages and its CI say of timber's version: the
tree carries none, the flake's packages name none, the gate holds the
binary to the files it was built from, and timber makes no version, tag or
release of its own, since timber's publish names and tags each version.

## Requirements

### Requirement: No file of the tree carries timber's version

`Cargo.toml` SHALL give no version, in `[workspace.package]` or in any
crate's `[package]`. `plugins/claude-code/.claude-plugin/plugin.json`
and each entry of `.claude-plugin/marketplace.json` SHALL give no
`version`. `plugins/herdr/herdr-plugin.toml`, whose `version` herdr
requires, SHALL give `unversioned`
(`no-file-of-a-tree-carries-a-version`).

#### Scenario: The tree as it lands

- **WHEN** the tree's manifests are read
- **THEN** none gives a version of timber, and `Cargo.lock` gives the `0.0.0` that cargo writes for each of timber's crates

### Requirement: The flake's packages name no version

timber's flake's packages `default` and `timber-verify-wasm` SHALL name
no version and read none from `Cargo.toml`. The build of `default` SHALL
work out the tree id of the flake's source, by `source-tree.sh` of the
crate `weir-git-tree`, as `TIMBER_TREE`, which `timber --version` names.
No package SHALL read the flake's commit, so two commits of the same
files give one store path
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: Each system's packages

- **WHEN** `nix:test` evaluates the flake's packages for each system it gives
- **THEN** `default` is named `timber`, gives no `version`, takes `TIMBER_TREE` from the script over the flake's source, and `timber-verify-wasm` gives no `version` ("The packages name no version" in `nix/tests/version.nix`)

#### Scenario: Two commits of the same files

- **WHEN** `nix:test` evaluates the flake over one source at two commits, and with changes not committed
- **THEN** `default` is one derivation ("Two commits of the same files are one package" in `nix/tests/version.nix`)

### Requirement: timber makes no version, tag or release of its own

No workflow line SHALL write a version, make or push a tag, or make a
GitHub release: timber's publish, in `timber.yml`'s job, tags each
version, and the installation `github` makes each GitHub release.
`cliff.toml` SHALL name no output, so timber takes no release commit,
and no `[bump]`, which `[version]` gives
(`a-versions-tag-names-the-commit-that-main-landed`,
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`).

#### Scenario: The workflows and git-cliff's file as they land

- **WHEN** `.github/workflows/` and `cliff.toml` are read
- **THEN** no line runs `git tag` but to list tags, pushes a `refs/tags/` ref or a tag, runs `gh release` or names `set-version`, and `cliff.toml` names no `output` and holds no `[bump]`

#### Scenario: The publish job tags through timber alone

- **WHEN** `timber.yml`'s job is read
- **THEN** its one step is timber's action, and no line of the job tags or releases

### Requirement: Each commit since the newest tag is conventional

`root:commits`, tagged `check-static`, SHALL run git-cliff under
`cliff.toml`, whose `require_conventional` fails on a commit since the
newest `v*` tag that is not a Conventional Commit, since timber's
publish names each version from those commits
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).
It SHALL skip git's merges and reverts and the commit named
`sluice candidate`, in which sluice joins a base and a submission.

#### Scenario: A commit that is not conventional

- **WHEN** a commit since the newest tag has the subject `not a conventional commit`
- **THEN** `root:commits` fails

#### Scenario: Commits that git and sluice write

- **WHEN** the commits since the newest tag are conventional but for one whose subject starts `Revert "` and one named `sluice candidate`
- **THEN** `root:commits` passes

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

### Requirement: nix:build holds the flake's binary to the files it was built from

`nix:build`, tagged `check-flake`, SHALL build the flake's `default`
package with `nix build .#default` and fail unless the binary's
`timber --version` names the tree id that git gives the commit built. It
SHALL read no version of the package
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`). No gate SHALL
require it: it runs by hand, on a host with Nix
(`nix-users-take-each-tool-from-the-boomdrive-flake`).

#### Scenario: The build task

- **WHEN** `nix/moon.yml` is read
- **THEN** the task `build` runs `nix build .#default` and fails unless `timber --version` begins `timber tree $(git rev-parse 'HEAD^{tree}'), built by `, and it runs no `nix eval` of the package's version

### Requirement: The package compiles timber's own crates alone

The flake SHALL compile every crate that timber takes from others in a
Nix build of its own, `packages.<system>.default.libraries`, which
depends on neither timber's own code nor the flake's revision and holds
nothing of timber's own crates. The package's build SHALL start from it
and refer to neither it nor the crates' sources.

#### Scenario: A line of timber's code changes

- **WHEN** `nix:test` evaluates the package for two trees that differ in one line of a crate and in the revision
- **THEN** `libraries` is one derivation in both, and the package is another in each ("The libraries of a change to timber's own code" in `nix/tests/libraries.nix`)

#### Scenario: Cargo.lock changes

- **WHEN** `nix:test` evaluates the package for a tree whose `Cargo.lock` differs
- **THEN** `libraries` is another derivation

### Requirement: nix:build fails where a library is compiled again

`nix:build` SHALL read the log of the package's build and fail, naming
each crate, where it compiled one that is not timber's. It SHALL keep
the libraries that it last built by one link outside the checkout, in
Nix's cache folder, so a clean-up of the store leaves them and takes the
ones before them. The package itself SHALL NOT make this check.

#### Scenario: A library in the log

- **WHEN** the log of the package's build has the line `Compiling serde v1.0.229`
- **THEN** `nix:build` fails, naming `serde`

#### Scenario: The kept libraries

- **WHEN** `nix:build` has run
- **THEN** `timber-libraries` in Nix's cache folder links to the libraries it used, and Nix counts the link as their root
