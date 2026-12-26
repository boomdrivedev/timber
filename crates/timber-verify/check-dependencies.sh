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
#
# It also reads the crates that timber-verify takes itself, for each target:
# weir-tree is one, and tlog_tiles, signed_note and
# serde_json_canonicalizer, the libraries that a copy of weir-tree would
# take, are none, so timber holds no copy of a store's tree
# (a-capability-is-built-once-in-the-context-responsible-for-it). The
# missing weir-tree also catches a read that finds nothing.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

banned='git2 libgit2-sys rusqlite libsqlite3-sys tokio mio socket2 hyper reqwest ureq aws-config aws-sdk-kms'
owned_by_weir='tlog_tiles signed_note serde_json_canonicalizer'

# The names of the packages that the crate $1's normal dependencies take,
# one a line, for the target $2 where it names one, else the machine.
packages() {
  if [ $# -eq 2 ]; then
    cargo tree -p "$1" -e normal --prefix none --target "$2"
  else
    cargo tree -p "$1" -e normal --prefix none
  fi | awk '{ print $1 }' | sort -u
}

# The names of the crates that timber-verify takes itself, one a line, for
# the target $1 where it is given, else the machine.
taken() {
  if [ $# -eq 1 ]; then
    cargo tree -p timber-verify -e normal --depth 1 --prefix none --target "$1"
  else
    cargo tree -p timber-verify -e normal --depth 1 --prefix none
  fi | awk '{ print $1 }' | sort -u
}

failed=0
for target in machine wasm32-unknown-unknown; do
  if [ "$target" = machine ]; then
    found=$(packages timber-verify)
    direct=$(taken)
  else
    found=$(packages timber-verify "$target")
    direct=$(taken "$target")
  fi
  for package in $banned; do
    if printf '%s\n' "$found" | grep -qx "$package"; then
      echo "check-dependencies: timber-verify takes $package for $target" >&2
      failed=1
    fi
  done
  printf '%s\n' "$direct" | grep -qx weir-tree || {
    echo "check-dependencies: timber-verify does not take weir-tree itself for $target" >&2
    failed=1
  }
  for package in $owned_by_weir; do
    if printf '%s\n' "$direct" | grep -qx "$package"; then
      echo "check-dependencies: timber-verify takes $package itself for $target, which weir-tree takes for it" >&2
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
echo "timber-verify takes none of $banned, for the machine or wasm32-unknown-unknown; it takes weir-tree itself and none of $owned_by_weir; and timber takes git2 and tokio"
