# Design

## Context

See proposal.md for why. Today these parts carry or make timber's
version:

- `Cargo.toml`'s `[workspace.package]` gives `version = "0.0.0"`, and
  each of the six crates takes it with `version.workspace = true`.
  `Cargo.lock` gives `0.0.0` for each of them.
- `plugins/claude-code/.claude-plugin/plugin.json` gives `"version":
  "0.0.0"`, and `plugins/herdr/herdr-plugin.toml` gives `version =
  "0.0.0"`. The marketplace's entry gives none.
- `flake.nix` reads the workspace's version from `Cargo.toml` and gives
  it to the packages `default` and `timber-verify-wasm`.
  `nix/tests/verify-wasm.nix` holds the module to it.
- CI's `build` job holds the package to `0.0.0`. Its `version`,
  `binaries` and `release` jobs reckon the next version with
  `next-version.sh`, make a release commit with `release-commit.sh` and
  `set-version.sh`, tag it, build the binaries from it and publish the
  GitHub release. A workflow-wide group `release` makes the pushes' runs
  take turns.
- `root:versions`, `root:release` and `root:next-version` check those
  scripts and that workflow. `cliff.toml` holds the notes' template and a
  `[bump]`, and `devenv.nix`'s `release-preview` runs `git cliff
  --unreleased --bump`.

`timber --version` already prints `timber revision <revision>, built by
<compiler> for <target>`. `crates/timber/build.rs` takes the revision
from `TIMBER_REVISION`, else the checkout's HEAD, else `unknown`. No code
of timber's reads `CARGO_PKG_VERSION`, so timber reads no version at run
time.

timber's publish names a version under the rule that `.config/timber.toml`'s
`[version]` gives, or the given rule where the file is absent: the prefix
`v`, the initial version `0.1.0`, and both of git-cliff's bump settings
true. It renders the notes under the `cliff.toml` of the version's
revision (`a-versions-notes-are-rendered-by-the-version-rules-tool`).
timber's repository has no `.config/timber.toml`.

The claims that bind this change:

- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`
- `timbers-binary-names-its-revision-and-its-build@0961172594e9`
- `a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`

## Goals / Non-Goals

**Goals:**

- No file of timber's tree that a person or a script writes carries a
  version of timber.
- Nothing of timber's tree makes a version, a tag or a release. Only
  timber's publish names and tags a version.
- The checks that held the old release hold the new state, so a later
  change cannot bring a version back without a check failing.
- timber's tree takes the same form as each tool's change of this name,
  so a reader of one tool reads the others.

**Non-Goals:**

- Releasing timber through its own publish (proposal.md, Impact).
- A version beside timber's binary. The ruling
  `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
  binds boom, flume, sluice and weir, whose binaries read one. timber's
  binary reads none.
- The projections' handling of a consumer's manifest that names no
  version. The cargo, npm and file projections already write the
  version into each package they pack.

## Decisions

### 1. The manifests name no version, and Cargo's lock keeps its own `0.0.0`

`Cargo.toml`'s `[workspace.package]` keeps `edition` and `license` and
loses `version`. Each crate's `[package]` loses `version.workspace =
true`. Cargo reads a package with no version as `0.0.0`, so `Cargo.lock`
does not change. That line is cargo's record of a crate with no version.
No one writes it, and it names no release. This follows
`no-file-of-a-tree-carries-a-version`: a manifest leaves its version out
where its ecosystem allows it. `root:versions` does not read
`Cargo.lock`.

`plugins/claude-code/.claude-plugin/plugin.json` loses its `version`.

This is weir's, flume's and sluice's form
(`weir-names-no-version-in-its-tree-and-takes-no-release-commit`,
`flume-reads-its-version-beside-its-executable-and-names-none-in-its-tree`).

- Not taken: untracking `Cargo.lock`. `--locked` builds and the flake's
  `cargoLock` need it.

### 2. The herdr manifest gives `unversioned`

herdr refuses a manifest with no `version`. So
`plugins/herdr/herdr-plugin.toml` gives `version = "unversioned"`, a word
that names no version, as flume's and sluice's herdr manifests do.
`plugins/herdr/tests/manifest.sh` keeps `version` among the keys that
herdr requires and reads no form of it.

- Not taken: leaving the key out. herdr would refuse the plugin.
- Not taken: keeping `0.0.0`. The rule names `0.0.0` in a tracked file
  as a break.

### 3. The flake's packages name no version

- `packages.<system>.default` takes `name = "timber"` in place of `pname`
  and `version`, since a `pname` needs a `version` beside it. It keeps
  `env.TIMBER_REVISION = self.rev or self.dirtyRev or "unknown"`.
- `nix/packages/timber-verify-wasm.nix` takes `name =
  "timber-verify-wasm"` and no `version` argument. The flake passes it
  none.
- The flake reads nothing of `Cargo.toml`.

`nix/tests/version.nix`, a new file of `nix:test`, gives the case "The
packages name no version": for each system, `default`'s `name` is
`timber`, it gives no `version`, and its `TIMBER_REVISION` is the tested
flake's revision; `timber-verify-wasm` gives no `version`. The tests'
`self` has no `rev`, so the revision there is `unknown`.
`nix/tests/verify-wasm.nix` loses its case "The WebAssembly module is at
the tree's version".

- Not taken: sluice's and flume's `withVersion`, which copies the
  package and writes `bin/<tool>.version` beside the binary. Their
  binaries read that file. timber's binary reads none, so the file would
  name a version to no reader. millpond's and headwater's flakes give
  none either. The Boomdrive set takes timber's version from its pin's
  tag in its own change.

### 4. CI makes no version, tag or release

- `.github/workflows/ci.yml` loses the jobs `version`, `binaries` and
  `release`, and its workflow-wide `concurrency`, which only made the
  pushes' runs reckon their versions in turn.
- The `build` job keeps `nix build .#default` and its check that
  `timber --version` begins `timber revision $(git rev-parse HEAD),
  built by `. It loses its `nix eval` of the package's version.
- The `conventional` job keeps its range from the newest `v*` tag by
  version. The tags up to `v0.16.0` name release commits off `main`,
  each one's parent a commit of `main`, so the range is still what `main`
  took since. A tag that timber's publish makes names a commit of `main`.
- The opening comment says that timber's publish names and tags each
  version, and that timber's own CI makes none.

### 5. `cliff.toml` is the notes' template alone

`cliff.toml` keeps `[changelog]`, with no `output`, and `[git]`. It loses
`[bump]`. Its opening comment says that timber's publish renders
timber's notes under it, that it names no output so timber takes no
release commit, and that timber's version rule gives the bump.

- `tag_pattern` stays in `[git]`. `release-preview` reads it to find the
  newest tag.
- `release-preview` runs `git cliff --unreleased --strip all`: the notes
  of the commits since the newest tag. Its description says that
  timber's publish names the version.

The rule that names timber's versions is the given one until timber
declares itself to its own publish. The given rule bumps the major
version on a breaking change, and `cliff.toml`'s `[bump]` gave
`breaking_always_bump_major = false`. The later change that declares
timber writes `breaking_always_bump_major = false` in
`.config/timber.toml`'s `[version]`, so the numbering goes on as it was.

- Not taken: keeping `[bump]` in `cliff.toml`. timber's publish reads the
  bump from the policy's `[version]`, never from `cliff.toml`, so a
  `[bump]` there would be a second rule that names no version. flume and
  weir drop theirs.
- Not taken: a `.config/timber.toml` that gives only `[version]` now. It
  would declare timber a component of no outputs, which is the later
  change's to declare whole.

### 6. One check holds what the tree and CI say of the version

`check-versions.sh [<root>]` is boomdrivedev/flume's at `af6fa276`, for
timber's files. It reads the tree at `<root>`, the repository by
default, and fails with one line for each finding, naming the file:

- a `version` in `Cargo.toml`'s `[workspace.package]` or a crate's
  `[package]`;
- a `version` in the Claude Code plugin's manifest or in an entry of the
  marketplace;
- a herdr manifest whose `version` is not `unversioned`;
- a `[bump]` in `cliff.toml`, or an `output` in its `[changelog]`;
- a workflow line, but a comment, that runs `git tag` but to list, pushes
  a tag, runs `gh release` or names `set-version`.

Two checks of `ci.yml` that `check-release.sh` made move into it, each
reading one job's block:

- the `build` job runs `nix build .#default`, matches `timber --version`
  to `timber revision $(git rev-parse HEAD), built by `, and runs no
  `nix eval` of `.version`;
- the `conventional` job's range starts at `git tag --list 'v*'
  --sort=-v:refname`, and it runs no `git describe`.

`check-versions-cases.sh` is flume's at `65ea091a`, for timber's files.
It plants each break of the spec `versioning`'s scenarios in a scratch
copy of the files that `root:versions` reads, runs `check-versions.sh`
over the copy, and fails where a case passes or its words do not name
the file. `root:versions` and `root:versions-cases` are `check-fast`
tasks of the root, whose inputs are the files they read.

`set-version.sh`, `release-commit.sh`, `next-version.sh`,
`check-next-version.sh` and `check-release.sh` go, with the tasks
`root:release` and `root:next-version`.

- Not taken: keeping `root:release` for the two checks of `ci.yml`. One
  task then holds everything that the tree and CI say of timber's
  version.
- Not taken: a check that no root script writes a version. A script
  that CI runs to write one is a workflow line that names it, and the
  rule names `set-version.sh`.

### 7. The plugin validates as a package names it

Claude Code's `plugin validate --strict` fails a plugin manifest with no
version, and the marketplace's validation fails on it too.
`plugins/validate.sh <folder>` is boomdrivedev/flume's at `450ee442`,
for timber's plugins. It copies the plugin, or the marketplace with each
plugin folder it lists, into a scratch folder. It writes `"version":
"0.1.0"` into each manifest and entry that names none, and runs
`plugins/claude.sh plugin validate --strict` over the copy.

- `plugin-claude-code:validate` runs `../validate.sh .`, with the script
  among its inputs.
- `plugins/check-marketplace.sh` validates the marketplace through it,
  and `root:marketplace` takes it among its inputs.

- Not taken: a version in the manifest. The rule names it a break.
- Not taken: validating without `--strict`. Every other warning would
  pass too.

### 8. The pages name the rules that hold

`README.md` loses the rows of `set-version.sh` and `release-commit.sh`,
and its paragraph on CI's releases says that timber's publish names and
tags each version from the Conventional Commits, and that timber's tree
names none. The comments of `Cargo.toml`, `flake.nix`,
`nix/packages/timber-verify-wasm.nix`, `nix/tests/verify-wasm.nix`,
`nix/check.sh`, `moon.yml`, `ci.yml`, `cliff.toml` and `devenv.nix` cite
the claims of Context. No comment cites the superseded
`timbers-own-github-release-tags-a-release-commit` or
`a-build-takes-its-version-from-its-tree`. No page of the site describes
timber's own release, so the site does not change.

### 9. The decision is a claim

The propose stage proposes this design's decision to Boom as
`timber-names-no-version-in-its-tree-and-takes-no-release-commit`, as
each tool's change of this name did, citing this change's commit.

## Risks / Trade-offs

- [timber makes no new release until the later change lands] → The
  releases `v0.1.0` to `v0.16.0` stay, and each pool and action that
  installs timber from a GitHub release takes one of them. The bolt does not land until timber
  releases through its own publish.
- [The Boomdrive set's tests read `packages.timber.version`] → The set's
  change of this name takes timber's version from its pin's tag. Until
  it lands, the set pins a timber before this change.
- [`Cargo.lock` holds `0.0.0` for each crate] → It keeps the letter of
  `no-file-of-a-tree-carries-a-version` only as far as cargo's lock
  allows, as weir's and flume's do.
- [The given rule bumps the major version on a breaking change] → No
  version is named until the later change, which writes the setting
  that `[bump]` gave (decision 5).
- [A Claude Code release that warns of something else in the copy] →
  `validate.sh` writes only a version where none is named, so any other
  warning still fails the check.

## Migration Plan

- Nothing of a host's state moves. A host that runs a timber of an
  earlier release keeps it.
- The rollback is a revert of the change.
