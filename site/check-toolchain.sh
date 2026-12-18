#!/bin/sh
# The bun the site's tasks run is the release .prototools pins, which the
# pool and timber's apply install with proto, on every host
# (tools-at-their-pinned-versions): devenv.nix carries bun's release
# build for the shell and .prototools restates its version, so a bun
# found outside the shell's, or a pin moved in one file and not the
# other, fails here rather than building the site under another bun.
set -eu

fail() {
  echo "check-toolchain: $*" >&2
  exit 1
}

pin=$(sed -n 's/^bun *= *"\(.*\)"$/\1/p' ../.prototools)
[ -n "$pin" ] || fail ".prototools pins no bun"
bun=$(bun --version)
[ "$bun" = "$pin" ] || fail "bun is $bun, .prototools pins $pin"
echo "bun is $pin"
