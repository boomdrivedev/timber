#!/bin/sh
# Takes everything of the named crates out of cargo's target folder, and
# fails where a file named for one of them is left:
#   sh drop-own-crates.sh <target> <crate>...
# cargo names a crate's files `<crate>-<hash>` in `.fingerprint` and
# `build`, `<crate>-<hash>` or `lib<crate>-<hash>` with `_` for `-` in
# `deps`, and by the crate alone in the profile's own folder. cargo-auditable,
# which nixpkgs builds with, adds `<crate>_audit_data.o`.
set -eu

target=$1
shift
for crate in "$@"; do
  under=$(printf '%s' "$crate" | tr - _)
  for name in "$crate" "$under"; do
    find "$target" -depth \( -name "$name" -o -name "$name-*" -o -name "$name.*" \
      -o -name "lib$name-*" -o -name "lib$name.*" -o -name "${name}_audit_data.o" \) -exec rm -rf {} +
  done
done
for crate in "$@"; do
  under=$(printf '%s' "$crate" | tr - _)
  left=$(find "$target" \( -name "*$crate*" -o -name "*$under*" \) | head -n 5)
  if [ -n "$left" ]; then
    echo "drop-own-crates: $crate is left in $target:" >&2
    printf '%s\n' "$left" >&2
    exit 1
  fi
done
