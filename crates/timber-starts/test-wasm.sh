#!/bin/sh
# Builds timber-starts as the WebAssembly module that the cloud and the page
# run, for size, with the one recipe of timber's modules
# (crates/timber-verify/build-wasm.sh), into wasm/timber-starts of the target
# directory, and replays every case file of the rule against it in bun. The
# crate's native tests hold the same files to the machine's build
# (a-tools-webassembly-module-has-one-recipe-built-for-size).
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

target=$(cargo metadata --format-version 1 --no-deps |
  sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
module="$target/wasm/timber-starts"
sh crates/timber-verify/build-wasm.sh timber-starts "$module"
TIMBER_STARTS_WASM="$module" bun test crates/timber-starts/module
