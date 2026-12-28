# Proposal

## Why

timber's first pool runs on the new pin (#102 on main `88c6fcd`,
pool/forge/73 and 74) failed `cli:dist-aarch64-linux` and
`cli:dist-x86_64-linux` 112 ms into `crates/timber/dist.sh`. The pool's
machines are set up by proto alone, with no Nix and no devenv
(`a-pool-names-the-setup-of-its-machines@0f8ba9b0548e`). `dist.sh`
built with plain `cargo build` and took the musl C compiler from
devenv.nix, which no pool has.

The person accepted
`the-linux-archives-build-with-zig-from-the-trees-pins@abbffdfad5ef`:
each family tool's Linux archives build with zig and cargo-zigbuild,
which `.prototools` pins, so a host and a proto pool link them with the
same compiler. timber's main does not do it yet.

## What Changes

- `.prototools` pins zig 0.17.1 and cargo-zigbuild 0.24.1 beside moon
  and Rust. zig comes by proto's own Zig plugin, which checks the
  release against ziglang.org's index, and cargo-zigbuild by proto's
  cargo backend, `cargo install` of the release from crates.io. Both are
  built into proto 0.63.1, so a pool's `proto install` takes them from
  a config it has not been told to trust, where a plugin of `[plugins]`
  or a setting of `[tools.*]` would be skipped.
- The musl targets stay `rust-toolchain.toml`'s alone. proto 0.63.1's
  Rust plugin reads no target from any file, and rustup adds each target
  the file lists at the first cargo in the tree.
- `dist.sh` builds each archive with `cargo zigbuild --release --locked
  -p timber --target <musl target>` on a host and on a pool alike. It
  fails unless the zig and cargo-zigbuild it runs are the pinned
  releases, and keeps its checks of the host's system, the revision line
  and the absent program interpreter.
- devenv.nix gives no musl C compiler: the `CC_`, `AR_` and linker
  variables it set on Linux go. Its shell gives zig and cargo-zigbuild
  through proto, as it gives moon and Rust.
- `check-toolchain.sh` (`root:toolchain`) holds zig and cargo-zigbuild
  to their pins on each host.

Out of scope:

- The Linux archives of sluice and the other tools the decision binds:
  each takes it in a unit of its own.
- The Rust a pool's proto installs. On deneb, `proto install` of proto
  0.63.1 in a scratch home, run in a tree that holds this
  `rust-toolchain.toml`, left Rust 1.99.1 with clippy and rustfmt and no
  rustc or cargo, and `cargo` then failed at once. devenv.nix's
  `timber:proto:install` installs the toolchain with rustup first, so a
  host never meets it. A pool's equipping is sluice's, so its fix is a
  unit of sluice's, which this change waits on for the archives to pass
  on the pool.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: each Linux archive is built by `cargo zigbuild` with the
  zig and cargo-zigbuild that `.prototools` pins.

## Impact

- `.prototools`, `rust-toolchain.toml` (its comment alone).
- `crates/timber/dist.sh`.
- `devenv.nix`.
- `check-toolchain.sh` and the comment of `root:toolchain` in
  `moon.yml`.
