#!/bin/sh
# The cases of check-compile-server.sh, which root:compile-server-cases
# runs. Each case runs sh check-compile-server.sh in a scratch host of its
# own and reads its exit and its words. The scratch host has a home, sluice
# settings that declare the queue's server, and an etc folder whose login
# lines declare the places' server as the Boomdrive set writes them
# (the-set-keeps-the-hosts-check-caches). Each case gives the check only the
# environment that the case names, so the host's own servers never reach
# it. A failure prints as one line, check-compile-server-cases: <case>:
# <what>. The script exits non-zero where a case fails, and otherwise says
# that every case holds.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
# A socket's path holds at most 103 bytes on macOS, so the names are short.
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/ccs.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
cases=0
failed=0

# A Unix socket at `$1`, which stays after the process that bound it ends.
socket() {
  node -e 'require("net").createServer().listen(process.argv[1], () => process.exit(0))' "$1"
}

# A scratch host: `$dir/h` the set's user's home, its sluice settings with
# the queue's server, the wrappers in `$dir/b`, and the two sockets where
# `$1` names them (`queue`, `places`). Where `$2` is `nixos`, the login
# lines are etc/set-environment, their values quoted as lib.escapeShellArg
# quotes them; else nix-darwin's etc/zshenv sources them from `$dir/s`.
host() {
  cases=$((cases + 1))
  dir=$scratch/$cases
  mkdir -p "$dir/h/.config/sluice" "$dir/b" "$dir/c" "$dir/e" "$dir/s"
  printf '#!/bin/sh\nexit 0\n' >"$dir/b/sccache"
  printf '#!/bin/sh\nexit 0\n' >"$dir/b/places"
  chmod +x "$dir/b/sccache" "$dir/b/places"
  cat >"$dir/h/.config/sluice/config.toml" <<EOF
[[caches]]
dir = "$dir/c"
socket = "$dir/q"

[caches.env]
RUSTC_WRAPPER = "$dir/b/sccache"
SCCACHE_DIR = "$dir/c"
SCCACHE_SERVER_UDS = "$dir/q"
SCCACHE_LOCAL_RW_MODE = "READ_WRITE"
EOF
  case ${2:-} in
  nixos)
    lines=$dir/e/set-environment
    quote="'"
    ;;
  *)
    lines=$dir/s/set-environment
    # shellcheck disable=SC2016 # zshenv reads the variable, as nix-darwin's does.
    printf 'if [ -z "${__NIX_DARWIN_SET_ENVIRONMENT_DONE-}" ]; then\n  . %s\nfi\n' "$lines" >"$dir/e/zshenv"
    quote=""
    ;;
  esac
  cat >"$lines" <<EOF
boomdrive_caches_home=$quote$dir/h$quote
boomdrive_caches_wrapper=$quote$dir/b/places$quote
boomdrive_caches_dir=$quote$dir/c$quote
boomdrive_caches_socket=$quote$dir/p$quote
if [ "\${HOME-}" = "\$boomdrive_caches_home" ]; then
  if [ -S "\$boomdrive_caches_socket" ]; then
    RUSTC_WRAPPER=\$boomdrive_caches_wrapper
    SCCACHE_DIR=\$boomdrive_caches_dir
    SCCACHE_SERVER_UDS=\$boomdrive_caches_socket
    SCCACHE_LOCAL_RW_MODE=READ_ONLY
    export RUSTC_WRAPPER SCCACHE_DIR SCCACHE_SERVER_UDS SCCACHE_LOCAL_RW_MODE
  fi
fi
unset boomdrive_caches_home boomdrive_caches_wrapper boomdrive_caches_dir boomdrive_caches_socket
EOF
  for name in ${1:-}; do
    case $name in
    queue) socket "$dir/q" ;;
    places) socket "$dir/p" ;;
    esac
  done
}

# The places' server's variables, as the login lines set them.
places() {
  echo "RUSTC_WRAPPER=$dir/b/places SCCACHE_DIR=$dir/c SCCACHE_SERVER_UDS=$dir/p SCCACHE_LOCAL_RW_MODE=READ_ONLY"
}

# The queue's server's variables, as sluice gives them to a run.
queue() {
  echo "RUSTC_WRAPPER=$dir/b/sccache SCCACHE_DIR=$dir/c SCCACHE_SERVER_UDS=$dir/q SCCACHE_LOCAL_RW_MODE=READ_WRITE"
}

# check-compile-server.sh's exit and its words in the scratch host, in a
# shell whose environment is PATH, the host's home and settings, and the
# variables `$@`.
try() {
  status=0
  # shellcheck disable=SC2068 # each word of the case's variables is one.
  out=$(cd "$dir" && env -i PATH="$PATH" HOME="$dir/h" XDG_CONFIG_HOME="$dir/h/.config" $@ sh "$here/check-compile-server.sh" "$dir/e" 2>&1 </dev/null) || status=$?
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "check-compile-server-cases: $named: $what"
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

named="A session's shell with the places' server's variables reaches the places' server"
host "queue places"
try "$(places)"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it names no places' server: $out" says "$out" "rustc reaches the host's places' server, which only reads the compiler cache, in a session's shell"

named="NixOS's set-environment holds the login lines, their values quoted"
host "queue places" nixos
try "$(places)"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it names no places' server: $out" says "$out" "rustc reaches the host's places' server"

named="A session's shell with the places' server and no socket fails"
host "queue"
try "$(places)"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 1 ]
expect "$named" "it names no missing socket: $out" says "$out" "the host's places' server has no socket at $dir/p"

named="A session's shell that writes through the places' server fails"
host "queue places"
try "$(places | sed 's/READ_ONLY/READ_WRITE/')"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 1 ]
expect "$named" "it names no mode: $out" says "$out" "a session's shell sets SCCACHE_LOCAL_RW_MODE to READ_WRITE, and the host's places' server declares READ_ONLY"

named="A session's shell that wraps rustc in a wrapper the host does not declare fails"
host "queue places"
try "RUSTC_WRAPPER=$dir/b/other SCCACHE_DIR=$dir/c SCCACHE_SERVER_UDS=$dir/p SCCACHE_LOCAL_RW_MODE=READ_ONLY"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 1 ]
expect "$named" "it names neither server: $out" says "$out" "a session's shell wraps rustc in $dir/b/other, which the host declares neither for its runs, $dir/b/sccache, nor for its sessions, $dir/b/places"

named="A shell of another home is not given the places' server"
host "queue places"
try "$(places)" HOME="$dir"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 1 ]
expect "$named" "it names no queue's server: $out" says "$out" "a session's shell sets RUSTC_WRAPPER to $dir/b/places, and the host's compile server declares $dir/b/sccache"

named="A session's shell with the queue's server's variables reaches the queue's server"
host "queue places"
try "$(queue)"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it names no queue's server: $out" says "$out" "rustc reaches the host's compile server in a session's shell"

named="A run with the queue's server's variables reaches the queue's server"
host "queue places"
try "$(queue)" SLUICE_CHECKOUT="$dir"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it names no queue's server: $out" says "$out" "rustc reaches the host's compile server in a run sluice started"

named="A run with the places' server's variables fails"
host "queue places"
try "$(places)" SLUICE_CHECKOUT="$dir"
expect "$named" "check-compile-server.sh exits $status: $out" [ "$status" -eq 1 ]
expect "$named" "it names no queue's server: $out" says "$out" "a run sluice started sets RUSTC_WRAPPER to $dir/b/places, and the host's compile server declares $dir/b/sccache"

[ "$failed" -eq 0 ] || exit 1
echo "check-compile-server-cases: all $cases cases hold"
