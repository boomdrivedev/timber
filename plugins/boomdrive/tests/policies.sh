#!/bin/sh
# The plugin's policy, whole: format 2, the plugin `timber`, and nine
# gates, submit, bolt and main of each tier, that each require
# `#check-timber` alone, and nothing else. It fails with one line for each
# gate that is missing or differs, and for whatever else the file holds,
# naming the file (a-plugin-gives-policies-that-require-its-own-checks).
#
#   sh tests/policies.sh [<policy>]
#
# With no policy named it reads the plugin's own, and then holds that a
# copy with no [tier.low.bolt] is refused, naming the copy and the gate.
set -eu

here=$(cd "$(dirname "$0")" && pwd -P)
policy=${1:-$here/../boom/policies/timber.toml}

fail() {
  echo "policies: $*" >&2
  exit 1
}

read_policy() {
  RUST_LOG=error taplo --colors never get -f "$1" -o json
}

# What the policy `$1` lacks of the nine gates or holds beside them, a
# line for each, and nothing for a policy that is whole.
wrong_in() {
  read_policy "$1" | jq -r '
    ["low", "standard", "critical"] as $tiers
    | ["submit", "bolt", "main"] as $gates
    | {require: ["#check-timber"]} as $wants
    | [$tiers[] as $t | $gates[] as $g | [$t, $g]] as $nine
    | . as $policy
    | ($nine[]
        | . as $at
        | ($policy | try getpath(["tier"] + $at) catch null) as $has
        | "tier.\(join("."))" as $name
        | if $has == null then "names no \($name), which requires \($wants | tojson)"
          elif $has != $wants then "\($name) is \($has | tojson), and it is \($wants | tojson)"
          else empty end),
      (reduce $nine[] as $at ({}; setpath($at; $wants)) as $tier
        | {format: 2, plugin: "timber", tier: $tier} as $whole
        | (($policy | keys) + ($whole | keys) | unique[])
        | select(. != "tier" and $policy[.] != $whole[.])
        | "\(.) is \($policy[.] | tojson), and it is \($whole[.] | tojson)"),
      (($policy.tier // {} | to_entries[]) as $t
        | ($t.value | keys[]) as $g
        | select($nine | index([[$t.key, $g]]) == null)
        | "names tier.\($t.key).\($g), a gate it does not require its check at")
  '
}

judge() {
  wrong=$(wrong_in "$1") || fail "$1: cannot be read"
  [ -z "$wrong" ] || {
    printf '%s\n' "$wrong" | while IFS= read -r line; do
      echo "policies: $1: $line" >&2
    done
    return 1
  }
}

judge "$policy" || exit 1
[ $# -eq 0 ] || exit 0

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
copy=$scratch/timber.toml
awk '/^\[/ { left = ($0 == "[tier.low.bolt]") } !left' "$policy" >"$copy"
if said=$(judge "$copy" 2>&1); then
  fail "a copy with no [tier.low.bolt] passed"
fi
[ "$said" = "policies: $copy: names no tier.low.bolt, which requires {\"require\":[\"#check-timber\"]}" ] ||
  fail "a copy with no [tier.low.bolt] was refused in other words: $said"
echo "policies: nine gates each require #check-timber alone"
