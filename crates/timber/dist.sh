#!/bin/sh
# The archive of timber for <system>, the binary tier that main's gate runs
# for each landing on timber's pool
# (`each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for`),
# copied from boomdrivedev/sluice's crates/sluice/dist.sh at 024439c75, for
# timber's one binary and its three systems: `timber`, built by
# `cargo zigbuild` for the system's target, --release --locked, in the
# target folder the task names, and packed alone into
# crates/timber/dist/timber-<system>.tar.gz, the task's one output, which
# timber's publish takes from the cache entry the pool pushed. zig
# compiles the C code of timber's crates and links the binary: the zig
# and cargo-zigbuild that .prototools pins, on a host and on a pool set up
# by proto alike
# (`the-linux-archives-build-with-zig-from-the-trees-pins`), for the musl
# targets rust-toolchain.toml lists and for aarch64-apple-darwin, the
# target of the Mac that builds it. A Linux binary is static, so it runs
# on a GitHub-hosted runner with no Nix
# (`a-timber-release-runs-on-a-runner-with-no-nix`). A macOS binary
# cannot be static: it links only the system's own libraries, under
# /usr/lib and /System, so it runs on any Mac of its processor, with no
# Nix and no library of a package manager. It refuses a host of another
# system, naming both, and packs nothing; fails unless the zig and
# cargo-zigbuild it runs are the pinned releases
# (`tools-at-their-pinned-versions`); and fails unless the binary it built
# names its tree and, on Linux, asks for no program interpreter, or,
# on macOS, links no library outside /usr/lib and /System.
#
# Usage: sh crates/timber/dist.sh x86_64-linux|aarch64-linux|aarch64-darwin
set -eu

fail() {
  echo "dist: $*" >&2
  exit 1
}

system=${1:-}
case $system in
x86_64-linux) target=x86_64-unknown-linux-musl ;;
aarch64-linux) target=aarch64-unknown-linux-musl ;;
aarch64-darwin) target=aarch64-apple-darwin ;;
*)
  echo "usage: sh crates/timber/dist.sh x86_64-linux|aarch64-linux|aarch64-darwin" >&2
  exit 2
  ;;
esac

# The host's system, as the archives name systems.
case "$(uname -s) $(uname -m)" in
"Darwin arm64") host=aarch64-darwin ;;
"Darwin x86_64") host=x86_64-darwin ;;
"Linux x86_64") host=x86_64-linux ;;
"Linux aarch64" | "Linux arm64") host=aarch64-linux ;;
*) host="$(uname -s) $(uname -m)" ;;
esac
[ "$host" = "$system" ] ||
  fail "the archive for $system is built on $system alone, and this host is $host; it packed nothing"

: "${CARGO_TARGET_DIR:?the task names its target folder}"

# The zig and cargo-zigbuild that .prototools pins. The cargo-zigbuild
# asked is the one `cargo zigbuild` runs: cargo finds a subcommand in its
# home's bin before PATH, where a host's own may stand in for the pin.
pinned() {
  sed -n "s/^$1 *= *\"\(.*\)\"\$/\1/p" .prototools
}
zig_pin=$(pinned zig)
zigbuild_pin=$(pinned '"cargo:cargo-zigbuild"')
[ -n "$zig_pin" ] || fail ".prototools pins no zig"
[ -n "$zigbuild_pin" ] || fail ".prototools pins no cargo-zigbuild"

# cargo-zigbuild runs zig by its own path. Where proto's shim stands for
# zig on PATH, as on a pool, the cc crate runs the compiler from a folder
# outside the tree, where the shim finds no .prototools to read the
# version from: `zig env`, run here, names the pinned zig's own file. And
# cargo-zigbuild would take a Python ziglang package before it, so it is
# given no Python.
said=$(zig env 2>&1) || fail "zig did not answer zig env: $said"
zig=$(printf '%s\n' "$said" | sed -n 's/^ *\.zig_exe = "\(.*\)",$/\1/p')
[ -x "$zig" ] || fail "zig env names no zig_exe: $said"
said=$("$zig" version 2>&1) || fail "$zig did not answer zig version: $said"
[ "$said" = "$zig_pin" ] || fail "zig is $said, where .prototools pins $zig_pin"
CARGO_ZIGBUILD_ZIG_PATH=$zig
CARGO_ZIGBUILD_PYTHON_PATH=/dev/null/no-python
export CARGO_ZIGBUILD_ZIG_PATH CARGO_ZIGBUILD_PYTHON_PATH

zigbuild=${CARGO_HOME:-$HOME/.cargo}/bin/cargo-zigbuild
[ -e "$zigbuild" ] || zigbuild=cargo-zigbuild
said=$("$zigbuild" --version 2>&1) || fail "$zigbuild did not answer --version: $said"
[ "$said" = "cargo-zigbuild $zigbuild_pin" ] ||
  fail "$zigbuild is $said, where .prototools pins $zigbuild_pin"

cargo zigbuild --release --locked -p timber --target "$target"
built=$CARGO_TARGET_DIR/$target/release

line=$("$built/timber" --version)
printf '%s\n' "$line" | grep -Eq '^timber tree [0-9a-f]{40}, built by ' ||
  fail "the timber it built says $line, where it names its tree; it packed nothing"
case $system in
*-linux)
  if readelf -l "$built/timber" | grep -q 'INTERP'; then
    fail "timber for $system asks for a program interpreter, where a Linux archive's binary is static"
  fi
  ;;
*-darwin)
  # Each library the binary loads, as otool names it on the lines after
  # the binary's own, each outside /usr/lib and /System refused.
  said=$(otool -L "$built/timber") || fail "otool could not read timber for $system: $said"
  outside=$(printf '%s\n' "$said" | sed -n '2,$s/^[[:space:]]*\([^[:space:]]*\) (.*$/\1/p' |
    grep -v -e '^/usr/lib/' -e '^/System/') || true
  [ -z "$outside" ] ||
    fail "timber for $system links $(printf '%s' "$outside" | tr '\n' ' ')where a macOS archive's binary links only the system's libraries, under /usr/lib and /System"
  ;;
esac

mkdir -p crates/timber/dist
tar -czf "crates/timber/dist/timber-$system.tar.gz" -C "$built" timber
echo "dist: crates/timber/dist/timber-$system.tar.gz holds timber: $line"
