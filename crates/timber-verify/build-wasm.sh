#!/bin/sh
# Builds the crate that its first argument names, timber-verify or
# timber-starts, as the WebAssembly module that a JavaScript host loads, for
# size from the lock, and writes its bindings into the folder that its second
# argument names. It is the one recipe of timber's modules: each module's test
# (test-wasm.sh of its crate), the flake's package timber-verify-wasm and the
# archive of the rule of when (crates/timber-starts/dist-wasm.sh) build with
# it, so the module that the cloud and the page run is one that a test replays
# (a-tools-webassembly-module-has-one-recipe-built-for-size).
#
# It fails unless the tools that it would run are at the tree's pins: the
# wasm-bindgen CLI at the release of the crate that Cargo.lock locks, and
# wasm-opt at the release of the binaryen that wasm-opt/bun.lock locks, which
# devenv.nix asserts of the shell's too (tools-at-their-pinned-versions).
# Where the host has no wasm-opt, as on the pool, bun installs that lockfile
# into the target folder.
set -eu

fail() {
  echo "build-wasm: $*" >&2
  exit 1
}

if [ "$#" -ne 2 ]; then
  echo "usage: crates/timber-verify/build-wasm.sh <crate> <folder>" >&2
  exit 2
fi
crate=$1
case $2 in
/*) out=$2 ;;
*) out="$PWD/$2" ;;
esac
# cargo names the module's file for the crate, with `_` for each `-`.
module=$(printf '%s' "$crate" | tr - _)
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
target=$(cargo metadata --format-version 1 --no-deps |
  sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
[ -n "$target" ] || fail "cargo names no target folder"

pinned=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
[ -n "$pinned" ] || fail "Cargo.lock pins no wasm-bindgen"
said=$(wasm-bindgen --version) || fail "wasm-bindgen did not answer --version"
[ "$said" = "wasm-bindgen $pinned" ] ||
  fail "wasm-bindgen is ${said#wasm-bindgen }, where Cargo.lock pins $pinned"

lock=crates/timber-verify/wasm-opt/bun.lock
pinned=$(sed -n 's/^ *"binaryen": \["binaryen@\([0-9.]*\)".*/\1/p' "$lock")
[ -n "$pinned" ] || fail "$lock pins no binaryen"
installed=
if ! command -v wasm-opt >/dev/null 2>&1; then
  installed=$target/wasm-opt
  mkdir -p "$installed"
  cp crates/timber-verify/wasm-opt/package.json "$lock" "$installed/"
  bun install --cwd "$installed" --frozen-lockfile --ignore-scripts ||
    fail "bun did not install $lock"
fi
wasm_opt() {
  if [ -n "$installed" ]; then
    # bun runs it, since its first line names node, which no pin gives.
    bun --bun "$installed/node_modules/binaryen/bin/wasm-opt" "$@"
  else
    wasm-opt "$@"
  fi
}
# wasm-opt names itself by the first number of the package's release.
said=$(wasm_opt --version) || fail "wasm-opt did not answer --version"
case "$said " in
"wasm-opt version ${pinned%%.*} "*) ;;
*) fail "wasm-opt is ${said#wasm-opt version }, where $lock pins $pinned" ;;
esac

# The profile wasm of Cargo.toml, optimised for size and stripped of its
# debug data.
cargo build --profile wasm --locked -p "$crate" --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir "$out" \
  "$target/wasm32-unknown-unknown/wasm/$module.wasm"

# wasm-opt for size, over the module that wasm-bindgen wrote. It reads the
# features that rustc used from the module's section target_features, then
# strips that section, the names and the producers, so the module holds no
# custom section.
wasm_opt -Oz --strip-debug --strip-producers --strip-target-features \
  "$out/${module}_bg.wasm" -o "$out/${module}_bg.wasm"
echo "build-wasm: $out/${module}_bg.wasm is $(wc -c <"$out/${module}_bg.wasm" | tr -d ' ') bytes"
