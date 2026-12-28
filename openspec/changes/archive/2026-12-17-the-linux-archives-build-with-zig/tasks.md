# Tasks

Every command runs inside the devenv shell, as written, from the place's
root. The decision the change carries is accepted in Boom already,
`the-linux-archives-build-with-zig-from-the-trees-pins@abbffdfad5ef`, so
it proposes no claim. deneb builds no Linux binary, so no task here runs
a dist task to its end: main's gate runs both on timber's pool, at the
submission of the branch.

## 1. The pins and the build

- [x] 1.1 `.prototools` pins `zig = "0.17.1"` and
  `"cargo:cargo-zigbuild" = "0.24.1"` beside moon and Rust, and its
  comment says that they link the Linux archives on a host and on a pool
  alike, and that the musl targets are `rust-toolchain.toml`'s, which
  rustup adds at the first cargo in the tree. `rust-toolchain.toml`'s
  channel stays `.prototools`' Rust pin. Check: `devenv shell -- moon run
  root:toolchain`, which holds the channel to the pin.
- [x] 1.2 `check-toolchain.sh` fails unless `zig version` answers the zig
  pin and the cargo-zigbuild that `cargo zigbuild` runs, from its home's
  bin before PATH, answers the cargo-zigbuild pin. Check: `devenv shell
  -- moon run root:toolchain`, which names `zig is 0.17.1` and
  `cargo-zigbuild is 0.24.1`.
- [x] 1.3 `crates/timber/dist.sh` builds with `cargo zigbuild --release
  --locked -p timber --target <musl target>`, fails unless zig and
  cargo-zigbuild are the pinned releases, naming both, and keeps its
  checks of the host's system, the revision line and the program
  interpreter. Its opening comment says how it builds and cites the
  decision. Check: `devenv shell -- sh crates/timber/dist.sh
  x86_64-linux` exits non-zero on deneb naming `x86_64-linux` and
  `aarch64-darwin`, and with stand-ins for `uname` (Linux, aarch64) and
  `cargo` first on PATH, `sh crates/timber/dist.sh aarch64-linux` passes
  the pin checks and runs `cargo zigbuild --release --locked -p timber
  --target aarch64-unknown-linux-musl`, and fails naming `0.17.1` and
  `0.16.0` with `zig = "0.16.0"` in `.prototools`.
- [x] 1.4 `devenv.nix` gives no musl C compiler: the module that set
  `CC_`, `AR_` and the linker of the host's musl target on Linux goes,
  with its bindings. Its shell gives zig and cargo-zigbuild from proto.
  Check: `devenv shell -- moon run root:toolchain` and `sluice exec main`,
  whose format and lint tasks read `devenv.nix`.

## 2. The change

- [x] 2.1 Validate the change. Check: `devenv shell -- openspec validate
  the-linux-archives-build-with-zig --strict` and `devenv shell -- moon
  run root:changes`.
- [x] 2.2 Archive the change with `openspec archive
  the-linux-archives-build-with-zig`. Check: `devenv shell -- moon run
  root:specs`.

## 3. The gate

- [x] 3.1 Run the gate's layer over the change. Check: `sluice exec main`.
