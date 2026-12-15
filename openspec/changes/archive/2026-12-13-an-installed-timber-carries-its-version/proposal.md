# Proposal

## Why

timber packs each of its two Linux archives in the `file` ecosystem, as
its own bytes (`.config/timber.toml`), and a file package's bytes never
hold its version (the file-projection spec, "The version is never in
the bytes"). So whatever installs timber writes the version that it
installed beside the binary
(`a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`,
point 1, and `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, in the
words of their proposed versions `a33ec83c0784` and `18dd08b92756`).
sluice's and flume's flakes do this with `withVersion`, which writes
`<tool>.version` beside the binary, and sluice's setup skill and its
pools write `sluice.version` beside what they unpack.

Two of timber's installers write no version on
`bolt/timber-is-released-by-its-own-publish`:

- The flake's package names no version, and nothing gives timber's
  package at a version. A host or a set that takes timber's flake at a
  version's tag installs a timber whose version is in no file.
- The self-hosting guide's three Actions steps download the latest
  release's archive, by no tag, and write no version beside `timber`.

So a pool's or a host's installed timber has no version, and a check of
an installed timber's version has no file to read.

## What Changes

- **The flake gives timber at a version.** `packages.<system>.default`
  gives `withVersion "<x.y.z>"`, which copies the package's files and
  writes the version to `bin/timber.version`. It compiles nothing, and it
  refuses a text that is not three release numbers, naming it. This is
  the form of sluice's and flume's `withVersion`, so the Boomdrive set
  writes one kind of file for each tool.
- **The guide's installs write the version.** Each step of the
  self-hosting guide that installs timber from a release names the
  latest release's tag. It downloads that tag's archive and writes the
  tag's version, with no `v`, to `timber.version` beside `timber`. The
  guide's module section says that the flake's package names no version,
  and shows `withVersion` with the version of the tag taken.
- **The README says where the version is.** An install from a release's
  archive writes `timber.version` beside `timber`, as the flake's
  `withVersion` does.
- timber's binary reads no version and still names its revision and its
  build (`timbers-binary-names-its-revision-and-its-build@0961172594e9`).
  `a-tool-reads-its-version-from-the-package-that-installed-it` binds
  boom, flume, sluice and weir, which read their version at run time.
  timber writes its version for the installers and checks that read it.
- `dist.sh`, the two archives and the file projection stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: the flake's package gives `withVersion`, which writes the
  version beside the binary.

## Out of scope

- `ci.yml`'s `publish` job and `sluice.yml`'s run job run timber with
  `nix run github:boomdrivedev/timber/<tag>`. They run the flake's
  package once and install nothing, and nothing reads their version.
  `root:release` holds the two tags equal by their text.
- Boomdrive's flake, which takes timber's flake at a tag and reads
  `packages.timber.version` in its `nix/tests/timber.nix`. Once its pin
  moves to a tag that timber's publish names, it takes
  `withVersion` with that tag's version. That is Boomdrive's change, told
  to the orchestrator.
- timber-action, which installs no timber yet. Its install, when it has
  one, writes `timber.version` beside the binary.
- `devenv.nix`'s sluice 0.93.2, which compiles its own version. The
  change that moves its pin to a sluice that reads `sluice.version`
  writes that file.
- The amendments of the two claims, which are the design agent's.

## Impact

- `flake.nix`: `withVersion` on each system's package.
- `nix/tests/version.nix`: the case "withVersion writes the version
  beside the binary".
- `site/src/content/docs/guides/self-hosting.mdx`: each install from a
  release names its tag and writes `timber.version`, and the module
  section shows `withVersion`.
- `README.md`: one sentence on `timber.version`.
- A host that installs timber with the module's given package keeps a
  timber with no version, as now.
