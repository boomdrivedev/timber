#!/bin/sh
# The archive of timber for <system>, the binary tier that main's gate runs
# for each landing on timber's pool
# (`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`),
# copied from boomdrivedev/sluice's crates/sluice/dist.sh at 024439c75, for
# timber's one binary and the two Linux systems: `timber`, built by cargo
# for the system's musl target, --release --locked, in the target folder
# the task names, and packed alone into
# crates/timber/dist/timber-<system>.tar.gz, the task's one output, which
# timber's publish takes from the cache entry the pool pushed. The binary
# is static, so it runs on a GitHub-hosted runner with no Nix
# (`a-timber-release-runs-on-a-runner-with-no-nix`): rust-toolchain.toml
# lists the targets, and devenv.nix gives their C compiler on Linux. It
# refuses a host of another system, naming both, and packs nothing; and
# fails unless the binary it built names its revision and asks for no
# program interpreter.
#
# Usage: sh crates/timber/dist.sh x86_64-linux|aarch64-linux
set -eu

fail() {
  echo "dist: $*" >&2
  exit 1
}

system=${1:-}
case $system in
x86_64-linux) target=x86_64-unknown-linux-musl ;;
aarch64-linux) target=aarch64-unknown-linux-musl ;;
*)
  echo "usage: sh crates/timber/dist.sh x86_64-linux|aarch64-linux" >&2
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
cargo build --release --locked -p timber --target "$target"
built=$CARGO_TARGET_DIR/$target/release

line=$("$built/timber" --version)
case $line in
"timber revision "*) ;;
*) fail "the timber it built says $line, where it names its revision" ;;
esac
if readelf -l "$built/timber" | grep -q 'INTERP'; then
  fail "timber for $system asks for a program interpreter, where a Linux archive's binary is static"
fi

mkdir -p crates/timber/dist
tar -czf "crates/timber/dist/timber-$system.tar.gz" -C "$built" timber
echo "dist: crates/timber/dist/timber-$system.tar.gz holds timber: $line"
