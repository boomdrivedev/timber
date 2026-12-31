#!/bin/sh
# The archive of timber's rule of when as WebAssembly, which a version carries
# and the cloud and the page take by its hash: the module, its bindings for a
# JavaScript host and the types of each, packed alone into
# crates/timber-starts/dist/timber-starts-wasm.tar.gz, the task's one output,
# which timber's publish takes from the cache entry that the pool pushed.
#
# test-wasm.sh builds the module once and replays the case files against it,
# and the files that it tested are the ones packed here
# (each-file-is-built-once-and-taken-everywhere-by-its-digest). Where the build
# or a case fails, or a file is missing, no archive stays, an earlier one
# neither. No file of it names a version.
#
# Usage: sh crates/timber-starts/dist-wasm.sh
set -eu

fail() {
  echo "dist-wasm: $*" >&2
  exit 1
}

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

archive=crates/timber-starts/dist/timber-starts-wasm.tar.gz
rm -f "$archive"
target=$(cargo metadata --format-version 1 --no-deps |
  sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
[ -n "$target" ] || fail "cargo names no target folder; it packed nothing"
built=$target/wasm/timber-starts
rm -rf "$built"

sh crates/timber-starts/test-wasm.sh || fail "the module's test failed; it packed nothing"

set -- timber_starts_bg.wasm timber_starts_bg.wasm.d.ts timber_starts.js timber_starts.d.ts
for file in "$@"; do
  [ -f "$built/$file" ] || fail "the build left no $file; it packed nothing"
done

# macOS's tar would pack each file's extended attributes as a file of its own,
# but for COPYFILE_DISABLE.
mkdir -p crates/timber-starts/dist
COPYFILE_DISABLE=1 tar -czf "$archive" -C "$built" "$@" || {
  rm -f "$archive"
  fail "tar could not pack the module"
}
echo "dist-wasm: $archive holds $*, the module of $(wc -c <"$built/timber_starts_bg.wasm" | tr -d ' ') bytes"
