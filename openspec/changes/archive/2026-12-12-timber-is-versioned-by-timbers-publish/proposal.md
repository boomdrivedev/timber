# Proposal

## Why

timber still writes its own version. `main`'s tree names `0.0.0` in
four files, and CI tags a release commit off `main` in which
`set-version.sh` writes the version. The accepted rules forbid both: no
file of a tree carries a version, a version's tag names a commit that
`main` landed, git-cliff names each version in timber's publish, and a
release commit holds only git-cliff's outputs. design.md lists the
claims. timber's binary already names its revision and its build, and
timber reads no version at run time, so the change is in the tree, the
flake and CI. Each tool's change of this name makes the same change.

## What Changes

- **No file of the tree carries timber's version.** `Cargo.toml`'s
  `[workspace.package]` and each crate's `[package]` name none.
  `Cargo.lock` keeps the `0.0.0` that cargo writes for a crate with no
  version. The Claude Code plugin's manifest names none. The herdr
  plugin's manifest, whose `version` herdr requires, gives
  `unversioned`.
- **The flake's packages name no version.** The package `timber` gives
  its build the revision and reads nothing of `Cargo.toml`. The package
  `timber-verify-wasm` names no version either.
- **BREAKING** timber makes no version, tag or release of its own. CI's
  `version`, `binaries` and `release` jobs go, with the workflow's
  `release` group, `set-version.sh`, `release-commit.sh`,
  `next-version.sh`, `check-next-version.sh` and `check-release.sh`, and
  the tasks `root:release` and `root:next-version`. The releases made
  before this change, `v0.1.0` to `v0.16.0`, stay.
- **`cliff.toml` is the template of timber's notes.** It names no output,
  so timber takes no release commit, and it holds no `[bump]`, since
  timber's version rule gives the bump.
- **`root:versions` holds the tree and CI to this.** It fails where a
  manifest gives a version, where `cliff.toml` names an output or a
  `[bump]`, where a workflow line tags or releases, where CI's build job
  stops holding the binary to its commit, and where the conventional
  check stops starting at the newest tag. `root:versions-cases` plants
  each break.
- **The plugin's strict validation reads a versioned copy.** Claude
  Code's `plugin validate --strict` fails a manifest that names no
  version. So the plugin's check and the marketplace's check validate a
  copy whose manifest names a version, as a package writes it.
- `release-preview` shows the notes since the newest tag. README,
  comments and the flake name the rules that hold now.

## Capabilities

### New Capabilities

- `versioning`: what timber's tree, its packages and its CI say of
  timber's version. The tree carries none, the flake's packages name
  none, CI's build holds the binary to its revision, and timber makes no
  version, tag or release of its own: timber's publish names and tags
  each version.

### Modified Capabilities

- `release-version`: retired. Each requirement describes the release
  that timber's own CI made, from a release commit off `main`.
  `versioning` takes the parts that still hold.
- `claude-code-plugin`: the marketplace and the plugin validate over a
  copy whose manifest names a version.

## Impact

- Code: `Cargo.toml` and each crate's `Cargo.toml`; `Cargo.lock`;
  `flake.nix`, `nix/packages/timber-verify-wasm.nix`, `nix/tests` and
  `nix/check.sh`'s comment; `.github/workflows/ci.yml`; the root's
  scripts and `moon.yml`; `cliff.toml`; `devenv.nix`'s `release-preview`;
  both plugin manifests, `plugins/check-marketplace.sh`, the Claude Code
  plugin's `validate` task and a new `plugins/validate.sh`; `README.md`.
- No crate's code changes. `timber --version` already prints
  `timber revision <revision>, built by <compiler> for <target>`
  (`timbers-binary-names-its-revision-and-its-build@0961172594e9`), and
  the `command-line` spec holds it.
- Other repositories: the Boomdrive set's tests read timber's package
  version from timber's flake (`nix/tests/packages.nix`,
  `nix/tests/timber.nix`). After this change the package names none.
  The set's own change, `boomdrive-is-versioned-by-timbers-publish`,
  takes timber's version from its pin's tag.
- Out of scope, and the later change on
  `bolt/timber-is-released-by-its-own-publish` that it waits on: timber
  released by its own publish. That change declares timber to its own
  publish in `.config/timber.toml`, with the rule's
  `breaking_always_bump_major = false` that `cliff.toml`'s `[bump]` gave,
  has `main`'s gate build timber's binaries, runs `timber publish` and
  `timber follow` in a CI job on each landing of `main`, and makes
  timber's GitHub release follow `stable` with the Linux binaries that
  need no Nix (`timbers-own-github-release-follows-its-stable@2c147a9fe544`,
  `a-timber-release-runs-on-a-runner-with-no-nix@333abd580bb6`). The
  planner orders it. Until it lands, timber makes no new release, and
  the bolt does not land.
