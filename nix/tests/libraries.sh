#!/bin/sh
# The cases of the two scripts that keep `libraries` right, which
# nix/check.sh test runs after the evaluated ones: nix/check-build-log.sh,
# which reads the log of the program's build, and
# nix/packages/drop-own-crates.sh, which takes timber's own crates out of
# the libraries' target folder. Each case is a scratch folder's. It prints
# each failure as one line, nix: libraries: <case>: <what>, and nothing
# where every case holds.
set -eu

cd "$(dirname "$0")/../.."
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

# Runs `$@`: its status, and both its outputs on one line, `said`.
run() {
  status=0
  "$@" >"$scratch/said" 2>&1 || status=$?
  said=$(paste -s -d ';' - <"$scratch/said")
}
# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "nix: libraries: $named: $what"
  fi
}
names() {
  case $said in *"$1"*) ;; *) return 1 ;; esac
}

log=$scratch/log
own='   Compiling timber-seams v0.0.0 (/build/source/crates/timber-seams)
   Compiling timber v0.0.0 (/build/source/crates/timber)'

printf '%s\n' "$own" '    Finished release profile' >"$log"
run sh nix/check-build-log.sh "$log"
expect "A log of timber's crates alone" "it is refused: $said" test "$status" = 0

printf '%s\n' '   Compiling serde v1.0.229' "$own" >"$log"
run sh nix/check-build-log.sh "$log"
expect "A log that compiles a library" "it passes" test "$status" = 1
expect "A log that compiles a library" "the failure names no serde: $said" names serde

# As cargo writes its lines in a Nix build.
printf '\033[1m\033[92m   Compiling\033[0m %s\n' 'serde v1.0.229' \
  'timber v0.0.0 (/build/source/crates/timber)' >"$log"
run sh nix/check-build-log.sh "$log"
expect "A log in color that compiles a library" "it passes" test "$status" = 1
expect "A log in color that compiles a library" "the failure names no serde: $said" names serde

# A name that only starts as timber's is a library's.
printf '%s\n' "$own" '   Compiling timber-seams-extra v1.0.0' >"$log"
run sh nix/check-build-log.sh "$log"
expect "A library named like a crate of timber's" "it passes" test "$status" = 1

echo 'Finished' >"$log"
run sh nix/check-build-log.sh "$log"
expect "A log that compiles nothing" "it passes" test "$status" = 1

target=$scratch/target
mkdir -p "$target/release/.fingerprint/timber-core-0a" "$target/release/build/timber-0a" \
  "$target/release/deps" "$target/release/timber.dSYM"
touch "$target/release/deps/libtimber_core-0a.rlib" "$target/release/deps/timber-0a" \
  "$target/release/deps/timber_core-0a.d" "$target/release/deps/timber_audit_data.o" "$target/release/libtimber.rlib" \
  "$target/release/timber" "$target/release/timber.d" \
  "$target/release/build/timber-0a/output" "$target/release/deps/libserde-0a.rlib" \
  "$target/release/docker-credential-timber" "$target/release/deps/docker_credential_timber-0a.d"
run sh nix/packages/drop-own-crates.sh "$target" timber docker-credential-timber timber-core
left=$(cd "$target" && find . -type f | paste -s -d ' ' -)
expect "timber's own crates in the target folder" "it fails: $said" test "$status" = 0
expect "timber's own crates in the target folder" "it leaves $left" \
  test "$left" = ./release/deps/libserde-0a.rlib

touch "$target/release/deps/extra_timber_core"
run sh nix/packages/drop-own-crates.sh "$target" timber timber-core
expect "A file of timber's under another name" "it passes" test "$status" = 1
expect "A file of timber's under another name" "the failure names no file: $said" names extra_timber_core
