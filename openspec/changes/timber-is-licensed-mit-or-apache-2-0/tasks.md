# Tasks

Every command runs inside the devenv shell, as written.

## 1. The licenses and the manifests

- [ ] 1.1 `LICENSE` becomes `LICENSE-MIT` under the line `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` holds the Apache License, Version 2.0, each byte for byte boom's; `treefmt.nix` excludes both by name (design: Context). Check: `devenv shell -- moon run root:format`.
- [ ] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, which each crate takes with `license.workspace = true`; the `meta.license` of `flake.nix`'s `timber` and of `nix/packages/timber-verify-wasm.nix` lists `mit` and `asl20`; `plugins/claude-code/.claude-plugin/plugin.json` and `site/package.json` state `MIT OR Apache-2.0`. Check: `devenv shell -- moon run nix:typecheck` and `devenv shell -- moon run plugin-claude-code:validate`.

## 2. The licenses of timber's crates

- [ ] 2.1 `devenv.nix` puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build, and `check-toolchain.sh` holds `cargo deny` to that version (design 6). Check: `devenv shell -- moon run root:toolchain`.
- [ ] 2.2 `deny.toml` lists the licenses that leave timber free, flume's less CC0-1.0, reads every target and every feature, allows MPL-2.0 for `option-ext` alone and clarifies LiveStore's crates to Apache-2.0 by their repository's `LICENSE`; `root:lint-cargo-deny` runs `cargo deny --locked --workspace --config deny.toml check licenses`, its inputs `deny.toml`, `Cargo.toml`, `Cargo.lock` and each crate's `Cargo.toml`, tagged `check-fast` and `check-static` (design 1 to 4). Check: `devenv shell -- moon run root:lint-cargo-deny`.
- [ ] 2.3 `check-licenses-cases.sh` runs cargo-deny with the tree's `deny.toml` over scratch workspaces whose crate takes a path crate under MIT, under MIT OR GPL-3.0, under GPL-3.0, with no license, under LGPL-2.1 by a feature alone, under AGPL-3.0 for another platform alone, and under MPL-2.0 named `option-ext` and named otherwise, and `root:lint-cargo-deny-cases` runs it, tagged `check-fast` (design 5). Check: `devenv shell -- moon run root:lint-cargo-deny-cases` and `devenv shell -- moon run root:lint-shellcheck`.
- [ ] 2.4 The delta of `the-gate` names `root:lint-cargo-deny` among the static checks and adds the requirement that no dependency binds timber's license. Check: `devenv shell -- moon run root:changes`.

## 3. The words

- [ ] 3.1 The README's license section names the two licenses and MadSwan LLC, and its table names `LICENSE-MIT`, `LICENSE-APACHE`, `deny.toml` and `CONTRIBUTING.md`; `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`; CLAUDE.md names the licenses and `root:lint-cargo-deny`. Check: `devenv shell -- moon run root:format`.
