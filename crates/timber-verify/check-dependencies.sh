#!/bin/sh
# timber-verify, the crate of the check of a drive's export, takes no git
# binding, no SQLite binding, no async runtime, no network client and no
# cloud SDK, for the machine or for wasm32-unknown-unknown, so it builds
# wherever the binary or the page runs it, as Boom's judge does
# (booms-judge-crate-takes-no-sqlite-runtime-or-network;
# booms-judge-is-one-crate-that-the-page-runs-as-webassembly). It reads the
# packages of the crate's normal dependencies, by cargo tree, and names
# each such package that it finds and the target that takes it. The same
# read of timber must find git2 and tokio, which timber takes, so a read
# that finds nothing never passes.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

banned='git2 libgit2-sys rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest ureq aws-config aws-sdk-kms'

# The names of the packages that the crate $1's normal dependencies take,
# one a line, for the target $2 where it names one, else the machine.
packages() {
  if [ $# -eq 2 ]; then
    cargo tree -p "$1" -e normal --prefix none --target "$2"
  else
    cargo tree -p "$1" -e normal --prefix none
  fi | awk '{ print $1 }' | sort -u
}

failed=0
for target in machine wasm32-unknown-unknown; do
  if [ "$target" = machine ]; then
    found=$(packages timber-verify)
  else
    found=$(packages timber-verify "$target")
  fi
  for package in $banned; do
    if printf '%s\n' "$found" | grep -qx "$package"; then
      echo "check-dependencies: timber-verify takes $package for $target" >&2
      failed=1
    fi
  done
done

found=$(packages timber)
for package in git2 tokio; do
  printf '%s\n' "$found" | grep -qx "$package" || {
    echo "check-dependencies: the read of timber finds no $package, which timber takes: the read finds nothing" >&2
    failed=1
  }
done

[ "$failed" -eq 0 ] || exit 1
echo "timber-verify takes none of $banned, for the machine or wasm32-unknown-unknown, and timber takes git2 and tokio"
