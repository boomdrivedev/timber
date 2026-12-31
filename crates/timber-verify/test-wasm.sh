#!/bin/sh
# Builds timber-verify as the WebAssembly module that a page loads, for
# size, with the module's one recipe (build-wasm.sh), into
# wasm/timber-verify of the target directory, and holds the module to the
# example exports and the example channels in bun, as the crate's native
# tests hold the machine's build to them
# (booms-webassembly-judge-is-held-to-the-examples-by-bun).
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
module="$target/wasm/timber-verify"
sh crates/timber-verify/build-wasm.sh timber-verify "$module"
TIMBER_VERIFY_WASM="$module" bun test crates/timber-verify/module
