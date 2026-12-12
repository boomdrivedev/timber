# Proposal

## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user
chooses one of the two licenses
(`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). timber's tree
carries MIT alone: `LICENSE`, the Cargo workspace's `license`, the
flake's two `meta.license` and the Claude Code plugin's manifest each
say MIT, and the copyright line names "agentplot", which is no legal
person and which `each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`
replaces with MadSwan LLC. No file says how a contribution comes in,
which `a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2` asks of
`CONTRIBUTING.md`. And no check reads the licenses of the crates that
timber's build takes, so a crate under GPL-3.0, or one with no license,
could bind timber's license unseen
(`a-tools-dependencies-leave-its-license-free@76620f367e51`).

boom and flume made the change first, and this change follows them: the
same two license files, the same cargo-deny release, and flume's root
task, its cases and its `deny.toml`, less CC0-1.0, which timber's graph
does not hold, and with one exception for `option-ext`, under MPL-2.0
(design 3).

## What Changes

- `LICENSE` becomes `LICENSE-MIT`, under the line `Copyright (c) 2026
  MadSwan LLC`, 2026 the year of the tree's first commit, and
  `LICENSE-APACHE` holds the Apache License, Version 2.0, as the Apache
  Software Foundation gives it. Both are boom's files byte for byte.
  `treefmt.nix` excludes both by name.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's
  `license`, which each of the six crates takes; the `meta.license` of
  the flake's `timber` and `timber-verify-wasm`, with `mit` and `asl20`;
  the Claude Code plugin's `plugin.json`; and `site/package.json`.
- The README's license section names the two licenses and MadSwan LLC.
  `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and
  `git commit -s`. CLAUDE.md says where the licenses are and which task
  reads the dependencies'.
- `root:lint-cargo-deny` runs cargo-deny's licenses check over the
  workspace, for every target and every feature, against the list
  `deny.toml` holds. It fails a crate with no license or with only
  licenses off the list, and is tagged `check-static`, so each branch's
  gate runs it (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`).
  `root:lint-cargo-deny-cases` runs cargo-deny with that `deny.toml`
  over scratch workspaces that take a crate on the list or off it.
- `devenv.nix` pins cargo-deny 0.20.2, nixpkgs' build, and
  `root:toolchain` holds `cargo deny` to that pin
  (`tools-at-their-pinned-versions`).

Out of scope: the licenses of the site's packages and of the flake's
inputs (design: Non-Goals). No later change waits on this one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: the root's `lint-cargo-deny` is one of the static checks,
  and the gate fails a crate whose license would bind timber's.

## Impact

- `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `CONTRIBUTING.md`,
  `CLAUDE.md`.
- `Cargo.toml`, `flake.nix`, `nix/packages/timber-verify-wasm.nix`,
  `plugins/claude-code/.claude-plugin/plugin.json`, `site/package.json`.
- `deny.toml`, `check-licenses-cases.sh`, `moon.yml`, `devenv.nix`,
  `check-toolchain.sh`, `treefmt.nix`.
- No change to timber's behavior, its stores, its served pages or its
  module.
- `.claude/skills/openspec-*`, OpenSpec's own skills as the pinned
  openspec writes them, keep the `license: MIT` OpenSpec gives them. The
  binary tier's scratch crates keep the `license = "MIT"` of their
  fixtures.
