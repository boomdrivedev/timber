#!/bin/sh
# The nix project's type check and test
# (timbers-flake-gives-a-module-for-the-bindings-file): the nix devenv.nix
# pins, TIMBER_FLAKE_NIX, evaluates nix/tests, offline and read-only,
# against a dummy store whose store directory is none of the host's. So it
# computes every path and writes none, reads the flake's inputs where the
# devenv shell fetched them (TIMBER_FLAKE_INPUTS) as plain files, and
# needs neither the network nor the nix daemon, which the gate's sandbox
# denies. It reads the trees of Cargo.lock's git sources where the shell
# fetched them too (TIMBER_GIT_TREES), whose hashes the type check holds
# to the git crates' by sluice's check
# (a-tools-flake-takes-each-git-dependency-from-its-lock). Its
# configuration, caches and state are a scratch folder's,
# never the host's or the home's. The test also runs the activation's
# cases, nix/tests/activate.sh, and those of the scripts beside
# `libraries`, nix/tests/libraries.sh, by sh in scratch folders. Each failure is
# one line, nix: <case>: <what>. boomdrivedev/sluice's nix/check.sh at
# 7ce112b4, for timber's inputs, nix and store; the tree names no version
# of timber's, which timber's publish names
# (no-file-of-a-tree-carries-a-version), so it sets none.
set -eu

case ${1:-} in
typecheck | test) check=$1 ;;
*)
  echo "usage: sh nix/check.sh typecheck|test" >&2
  exit 2
  ;;
esac

if [ -z "${TIMBER_FLAKE_NIX:-}" ]; then
  echo "nix: $check: TIMBER_FLAKE_NIX is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${TIMBER_FLAKE_INPUTS:-}" ]; then
  echo "nix: $check: TIMBER_FLAKE_INPUTS is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${TIMBER_GIT_TREES:-}" ]; then
  echo "nix: $check: TIMBER_GIT_TREES is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

# Two copies of what the package is evaluated from, for
# nix/tests/libraries.nix: `code` differs from this tree in one line of a
# crate, and `lock` in one of Cargo.lock.
if [ "$check" = test ]; then
  for tree in code lock; do
    mkdir "$scratch/$tree"
    cp -R flake.nix nix .prototools Cargo.toml Cargo.lock "$scratch/$tree"
    for crate in crates/*; do
      mkdir -p "$scratch/$tree/$crate"
      cp -R "$crate/Cargo.toml" "$crate/src" "$scratch/$tree/$crate"
      if [ -f "$crate/build.rs" ]; then
        cp "$crate/build.rs" "$scratch/$tree/$crate"
      fi
    done
  done
  echo '// One line more.' >>"$scratch/code/crates/timber-command/src/lib.rs"
  echo '# One line more.' >>"$scratch/lock/Cargo.lock"
  TIMBER_TREES=$(printf '{"code": "%s", "lock": "%s"}' "$scratch/code" "$scratch/lock")
  export TIMBER_TREES
fi

failures=$("$TIMBER_FLAKE_NIX" eval --raw --offline --read-only --impure \
  --store 'dummy://?store=/timber-check/store' \
  --extra-experimental-features nix-command \
  --file nix/tests "$check")
if [ "$check" = test ]; then
  activation=$(sh nix/tests/activate.sh)
  libraries=$(sh nix/tests/libraries.sh)
  failures=$(printf '%s\n%s\n%s\n' "$failures" "$activation" "$libraries" | sed '/^$/d')
fi

if [ -n "$failures" ]; then
  printf '%s\n' "$failures"
  exit 1
fi
echo "nix: $check: every case holds"
