# Proposal

## Why

A plugin's check ships as an archive on a GitHub release with its
SHA-256 beside it, which proto and mise check as they install it
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs@32233150d964`).
The release that timber makes holds the archives and no checksum file, so
neither tool has one to check.

## What Changes

- **A checksum file beside each file.** For each output that a release's
  `files` names, apply also uploads `<file>.sha256`. It holds the SHA-256
  of the bytes that timber uploads and the file's name, as
  `shasum -a 256` prints them. No setting turns it on or off.
- **It is an asset as any other.** Apply uploads it before the release is
  published, replaces one of other bytes, and leaves one that the release
  holds already. So a second apply of a version uploads nothing. A release
  that `draft = true` holds takes the files too.
- **Two assets of one name are refused.** A table whose `files` names both
  `<file>` and `<file>.sha256` is unreadable, since both would be the asset
  `<file>.sha256`.
- What holds now stays: a release is made only for its version's tag, which
  GitHub must hold at the version's commit, and no asset is removed
  (`a-github-release-is-made-only-for-its-versions-tag`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `github-release-target`: the checksum files that apply attaches, what
  they hold, and the table that is refused for two assets of one name.

## Out of scope, and what each waits on

- The packslip, `packslip.sigstore.json`, that a release carries too. It
  waits on the change that builds
  `a-github-release-carries-a-packslip-that-the-publish-signed@947e314dcde0`,
  whose publish must sign the file first.
- A plugin's own file for proto, which names the checksum files' addresses.
  The plugin's author writes it, once a timber version carries this change.
- Releases made before this change. Each takes its checksum files when its
  version is next applied.

## Impact

- `crates/timber-command/src/profiles/target/github_release/`: `mod.rs` and
  `tests.rs`.
- `crates/timber-command/tests/end_to_end/live/github_release.rs`, the proof
  that a person runs by hand.
- `site/src/content/docs/guides/integrations/targets.mdx`, "A GitHub
  release".
- The definition `github_release.toml`, its runs of `gh`, the settings, the
  seams and the dependencies do not change.
- Claims kept: `a-github-release-target-runs-gh-with-a-token-read-at-use`
  (accepted at `c4eaa2fadd46`, which keeps the checksum file of the brief's
  `6944063dfe8c`) and `a-github-release-is-made-only-for-its-versions-tag`
  (accepted at `f4c9879ba44a`, which keeps the rule of the brief's
  `129ab12bd42a`).
