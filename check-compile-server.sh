#!/bin/sh
# rustc compiles through a compile server that the host declares, and
# through nothing of timber's (timber-carries-no-compilation-cache-between-hosts;
# devenv.nix). The host declares two servers:
#
#   the queue's server, the `[[caches]]` entry of the host's sluice
#       settings whose variables set RUSTC_WRAPPER. sluice gives these
#       variables to each run that it starts (sluice 0.43.0), and the run
#       writes the compiler cache through that server. A host without the
#       Boomdrive set can export the same variables into every shell, so a
#       session's shell can have them too.
#   the places' server, which only reads the compiler cache. On a host that
#       the Boomdrive set configures, the set's login lines give it to each
#       login shell of the set's user (the-set-keeps-the-hosts-check-caches;
#       a-places-checks-share-the-hosts-caches-with-the-merge-queue). The
#       check reads the variables of those lines from the file that the
#       host's shells source in the folder `$1`, /etc by default: NixOS
#       links that file at set-environment, and nix-darwin's zshenv, bashrc
#       and profile source it from the store.
#
# It checks the shell it runs in: the gate's runs check a run's shell, and
# a session's `moon run` checks a session's shell.
#
#   a run that sluice started
#       rustc reaches the queue's server: each variable that the server
#       declares has its declared value, the wrapper is found, and the
#       socket is there where the server has one. sluice gives a run that
#       holds a check the policy marks cold (`[tests] cold`) none of these
#       variables, and rustc runs unwrapped.
#   a session's shell
#       rustc reaches the queue's server as in a run, or the places' server:
#       RUSTC_WRAPPER, SCCACHE_DIR and SCCACHE_SERVER_UDS are the login
#       lines' wrapper, compiler cache and socket, SCCACHE_LOCAL_RW_MODE is
#       READ_ONLY, the wrapper is found and the socket is there.
#   the host declares no compile server
#       rustc runs unwrapped.
set -eu

fail() {
  echo "check-compile-server: $*" >&2
  exit 1
}

if [ -n "${SLUICE_CHECKOUT:-}" ]; then
  shell="a run sluice started"
else
  shell="a session's shell"
fi

# Where sluice reads the host's settings.
settings="${XDG_CONFIG_HOME:-$HOME/.config}/sluice/config.toml"
server=null
if [ -e "$settings" ]; then
  host=$(taplo get -f "$settings" -o json) ||
    fail "the host's sluice settings, $settings, do not read as TOML"
  server=$(printf '%s\n' "$host" |
    jq -c '[.caches // [] | .[] | select(.env.RUSTC_WRAPPER != null)] | first')
fi

# The files that a login of the host sources its environment from.
etc=${1:-/etc}
sourced() {
  echo "$etc/set-environment"
  for login in zshenv bashrc profile; do
    [ ! -f "$etc/$login" ] ||
      sed -n 's|^[[:space:]]*\.[[:space:]]\{1,\}\(/[^[:space:]]*\)[[:space:]]*$|\1|p' "$etc/$login"
  done
}
lines=$(sourced | while IFS= read -r file; do
  if [ -f "$file" ] && grep -q '^boomdrive_caches_wrapper=' "$file"; then
    echo "$file"
    break
  fi
done)

# The places' server, which the login lines give only to a shell whose home
# is the set's user's. A run that sluice started never takes it.
places=""
if [ -n "$lines" ] && [ -z "${SLUICE_CHECKOUT:-}" ]; then
  # The four assignments of the login lines, read as each login reads them.
  # shellcheck disable=SC2154 # the eval sets each boomdrive_caches_ variable.
  eval "$(grep -E '^boomdrive_caches_(home|wrapper|dir|socket)=' "$lines")"
  if [ "${HOME-}" = "${boomdrive_caches_home-}" ]; then
    places=${boomdrive_caches_wrapper-}
    places_dir=${boomdrive_caches_dir-}
    places_socket=${boomdrive_caches_socket-}
  fi
fi

if [ -n "$places" ] && [ "${RUSTC_WRAPPER:-}" = "$places" ]; then
  for pair in "SCCACHE_DIR=$places_dir" "SCCACHE_SERVER_UDS=$places_socket" "SCCACHE_LOCAL_RW_MODE=READ_ONLY"; do
    name=${pair%%=*}
    want=${pair#*=}
    have=$(printenv "$name") ||
      fail "$shell wraps rustc in the host's places' server, $places, and lacks $name, which the server declares as $want"
    [ "$have" = "$want" ] ||
      fail "$shell sets $name to $have, and the host's places' server declares $want"
  done
  command -v "$places" >/dev/null ||
    fail "$shell wraps rustc in $places, which is not found"
  [ -S "$places_socket" ] ||
    fail "the host's places' server has no socket at $places_socket"
  echo "check-compile-server: rustc reaches the host's places' server, which only reads the compiler cache, in $shell"
  exit 0
fi

if [ "$server" = null ]; then
  if [ -n "${RUSTC_WRAPPER:-}" ] && [ -n "$places" ]; then
    fail "$shell wraps rustc in $RUSTC_WRAPPER, and the host declares no compile server for its runs and $places for its sessions"
  fi
  [ -z "${RUSTC_WRAPPER:-}" ] ||
    fail "$shell wraps rustc in $RUSTC_WRAPPER, and the host declares no compile server"
  echo "check-compile-server: rustc runs unwrapped in $shell, the host declaring no compile server"
  exit 0
fi

given="" missing=""
for name in $(printf '%s\n' "$server" | jq -r '.env | keys[]'); do
  want=$(printf '%s\n' "$server" | jq -r --arg n "$name" '.env[$n]')
  if have=$(printenv "$name"); then
    if [ "$name" = RUSTC_WRAPPER ] && [ "$have" != "$want" ] && [ -n "$places" ]; then
      fail "$shell wraps rustc in $have, which the host declares neither for its runs, $want, nor for its sessions, $places"
    fi
    [ "$have" = "$want" ] ||
      fail "$shell sets $name to $have, and the host's compile server declares $want"
    given="$given $name"
  else
    missing="$missing $name"
  fi
done

# A run holding a cold check is given none of the host's caches; sluice
# says nothing of which check made it cold, so it is the policy's naming one.
if [ -z "$given" ] && [ -n "${SLUICE_CHECKOUT:-}" ]; then
  cold=$(taplo get -f .config/sluice.toml -o json | jq '.tests.cold // [] | length')
  [ "$cold" -gt 0 ] ||
    fail "$shell is given none of the host's compile server (${missing# }), and the policy marks no check cold"
  echo "check-compile-server: rustc runs unwrapped in a run holding a check the policy marks cold"
  exit 0
fi
[ -z "$missing" ] ||
  fail "$shell lacks$missing, which the host's compile server declares"

command -v "$RUSTC_WRAPPER" >/dev/null ||
  fail "$shell wraps rustc in $RUSTC_WRAPPER, which is not found"
# sluice expands `~/` in a socket, as in a directory.
socket=$(printf '%s\n' "$server" | jq -r '.socket // empty')
case $socket in
\~/*) socket="$HOME/${socket#\~/}" ;;
esac
[ -z "$socket" ] || [ -S "$socket" ] ||
  fail "the host's compile server has no socket at $socket"
echo "check-compile-server: rustc reaches the host's compile server in $shell"
