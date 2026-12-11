#!/bin/sh
# Builds timber-verify as the WebAssembly module that a page loads, for
# size from the lock, and writes its bindings for a JavaScript host into
# the folder that its one argument names, with the wasm-bindgen CLI that
# devenv.nix and the flake pin. It is the module's one recipe: the
# module's test and the flake's package timber-verify-wasm both build with
# it, so the module that the cloud runs is the one that the test replays
# (booms-flake-gives-booms-webassembly-judge-as-a-package).
set -eu
if [ "$#" -ne 1 ]; then
  echo "usage: crates/timber-verify/build-wasm.sh <folder>" >&2
  exit 2
fi
case $1 in
/*) out=$1 ;;
*) out="$PWD/$1" ;;
esac
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

# The profile wasm of Cargo.toml, optimised for size and stripped of its
# debug data (booms-webassembly-judge-is-built-for-size).
cargo build --profile wasm --locked -p timber-verify --target wasm32-unknown-unknown
target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
wasm-bindgen --target web --out-dir "$out" \
  "$target/wasm32-unknown-unknown/wasm/timber_verify.wasm"

# wasm-opt for size, with the binaryen that devenv.nix and the flake take
# from the flake's nixpkgs, over the module that wasm-bindgen wrote. It
# reads the features that rustc used from the module's section
# target_features, then strips that section, the names and the
# producers, so the module holds no custom section.
wasm-opt -Oz --strip-debug --strip-producers --strip-target-features \
  "$out/timber_verify_bg.wasm" -o "$out/timber_verify_bg.wasm"
