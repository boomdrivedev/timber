#!/bin/sh
# Fails where the log of the program's Nix build names a crate that is not
# timber's as compiled. `libraries` holds every other one compiled, so such
# a line says that the two builds differ, and that each landing compiles
# that crate again:
#   sh nix/check-build-log.sh <log>
# Run from the repository's root. nix:build runs it, and no installer of
# timber does.
set -eu

log=$1
own=$(sed -n 's/^name = "\(.*\)"$/\1/p' crates/*/Cargo.toml)
# cargo colors its lines in a Nix build too.
escape=$(printf '\033')
compiled=$(sed "s/$escape\[[0-9;]*m//g" "$log" | sed -n 's/^ *Compiling \([^ ]*\) v.*/\1/p' | sort -u)

# The program is compiled in each build, so a log without it is not
# cargo's as this check reads it.
if ! printf '%s\n' "$compiled" | grep -qx timber; then
  echo "nix:build: the build's log names no compiling of timber, so it shows nothing of the libraries" >&2
  exit 1
fi
others=$(printf '%s\n' "$compiled" | grep -vxF "$own" || true)
if [ -n "$others" ]; then
  echo "nix:build: the program's build compiled crates that \`libraries\` holds compiled:" >&2
  printf '%s\n' "$others" | sed 's/^/  /' >&2
  echo 'nix:build: the set named shared in flake.nix is what the two builds share' >&2
  exit 1
fi
