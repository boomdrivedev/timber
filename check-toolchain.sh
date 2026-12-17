#!/bin/sh
# Every Rust tool the gate runs is the build .prototools pins, on every
# host (tools-at-their-pinned-versions): rust-toolchain.toml names the
# same version, and rustc, cargo, clippy and rustfmt each report it, with
# each target it lists; zig and cargo-zigbuild are the releases it pins
# beside them; the wasm-bindgen CLI is the release
# that Cargo.lock locks for the crate, and wasm-opt the binaryen release
# that devenv.nix takes from the flake and asserts. OpenSpec is the
# release devenv.nix pins
# (timbers-shell-declares-and-approves-its-mcp-servers), and cargo-deny
# the release root:lint-cargo-deny runs. It reads no
# Markdown file, OpenSpec's Claude Code skills among them, whose release
# is their writers' to keep (timbers-writers-keep-what-a-page-says). A
# tool found in another toolchain, a runner's rustup default say, fails
# here rather than holding the tree to another version's rules.
set -eu

fail() {
  echo "check-toolchain: $*" >&2
  exit 1
}

pin=$(sed -n 's/^rust *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$pin" ] || fail ".prototools pins no rust"
channel=$(sed -n 's/^channel *= *"\(.*\)"$/\1/p' rust-toolchain.toml)
[ "$channel" = "$pin" ] || fail "rust-toolchain.toml names ${channel:-no channel}, .prototools pins $pin"

rustc=$(rustc -vV)
[ "$(printf '%s\n' "$rustc" | sed -n 's/^release: //p')" = "$pin" ] ||
  fail "rustc is not $pin: $(rustc --version)"
[ "$(cargo -vV | sed -n 's/^release: //p')" = "$pin" ] ||
  fail "cargo is not $pin: $(cargo --version)"

# clippy and rustfmt carry the commit of the rustc they ship with.
commit=$(printf '%s\n' "$rustc" | sed -n 's/^commit-hash: \(.\{9\}\).*/\1/p')
same() {
  case $2 in
  *"($commit"*) ;;
  *) fail "$1 is not $pin's: $2" ;;
  esac
}
same clippy "$(cargo clippy --version)"
same rustfmt "$(rustfmt --version)"
echo "rustc, cargo, clippy and rustfmt are $pin"

# A program's answer to its version flag names `version`, the release
# pinned for it.
release() {
  name=$1
  version=$2
  shift 2
  said=$("$@" 2>&1) || fail "$name did not answer $*: $said"
  case " $said " in
  *[!0-9.]"$version"[!0-9.]*) echo "$name is $version" ;;
  *) fail "$name is not $version: $said" ;;
  esac
}

# The pinned Rust has each target rust-toolchain.toml lists, and the list
# holds these three. wasm32-unknown-unknown builds timber-verify as a
# WebAssembly module. The two musl targets are the Linux archives', static
# (crates/timber/dist.sh), as sluice's check-toolchain.sh holds them at
# 811d8affb: rustup installs them beside the toolchain on the host that
# builds an archive.
# The list is read from its `targets = [` to its `]`, on one line or many.
targets=$(awk '/^targets *= *\[/ { on = 1 } on { print } on && /\]/ { exit }' rust-toolchain.toml)
installed=$(rustup target list --installed)
for target in wasm32-unknown-unknown x86_64-unknown-linux-musl aarch64-unknown-linux-musl; do
  case $targets in
  *"\"$target\""*) ;;
  *) fail "rust-toolchain.toml lists no target $target" ;;
  esac
  printf '%s\n' "$installed" | grep -qx "$target" ||
    fail "the pinned Rust $pin has no target $target: run rustup toolchain install"
  echo "rust $pin has the target $target"
done

# zig and cargo-zigbuild, which build the Linux archives on a host and on
# a pool alike, are the releases .prototools pins
# (the-linux-archives-build-with-zig-from-the-trees-pins). The
# cargo-zigbuild asked is the one `cargo zigbuild` runs: cargo finds a
# subcommand in its home's bin before PATH, so a host's own there would
# stand in for the pinned one.
zig=$(sed -n 's/^zig *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$zig" ] || fail ".prototools pins no zig"
release zig "$zig" zig version
zigbuild=$(sed -n 's/^"cargo:cargo-zigbuild" *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$zigbuild" ] || fail ".prototools pins no cargo-zigbuild"
found=${CARGO_HOME:-$HOME/.cargo}/bin/cargo-zigbuild
[ -e "$found" ] || found=cargo-zigbuild
release cargo-zigbuild "$zigbuild" "$found" --version

# The wasm-bindgen CLI that devenv.nix pins writes timber-verify's
# bindings: the release of the crate wasm-bindgen that Cargo.lock locks,
# as the CLI reads only a module that the same release of the crate built
# (booms-judge-is-one-crate-that-the-page-runs-as-webassembly).
bindgen=$(awk '
  /^\[\[package\]\]$/ { name = "" }
  /^name = / { name = $3 }
  name == "\"wasm-bindgen\"" && /^version = / { gsub(/"/, "", $3); print $3; exit }
' Cargo.lock)
[ -n "$bindgen" ] || fail "Cargo.lock locks no wasm-bindgen"
release wasm-bindgen "$bindgen" wasm-bindgen --version

# wasm-opt, which builds the module for size: the binaryen release that
# devenv.nix takes from the flake's nixpkgs and asserts, the one that the
# flake's timber-verify-wasm runs (booms-webassembly-judge-is-built-for-size).
binaryen=$(sed -n 's/^ *assert flakePkgs\.binaryen\.version == "\(.*\)";$/\1/p' devenv.nix)
[ -n "$binaryen" ] || fail "devenv.nix asserts no version of binaryen"
release wasm-opt "$binaryen" wasm-opt --version

# OpenSpec is the release devenv.nix pins.
openspec=$(sed -n 's/^ *openspecVersion *= *"\(.*\)";$/\1/p' devenv.nix)
[ -n "$openspec" ] || fail "devenv.nix pins no openspec"
[ "$(openspec --version)" = "$openspec" ] ||
  fail "openspec is not $openspec: $(openspec --version)"
echo "openspec is $openspec"

# cargo-deny is the release devenv.nix pins. cargo finds a subcommand in
# CARGO_HOME's bin before PATH, so a host's own cargo-deny there would
# stand in for the shell's.
deny=$(sed -n 's/^ *cargoDenyVersion *= *"\(.*\)";$/\1/p' devenv.nix)
[ -n "$deny" ] || fail "devenv.nix pins no cargo-deny"
release cargo-deny "$deny" cargo deny --version
