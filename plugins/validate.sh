#!/usr/bin/env bash
# validate.sh <folder>: the pinned Claude Code's strict validation of a
# plugin, or of a marketplace with each plugin folder it lists, over a copy
# whose manifests and entries that name no version name 0.1.0, as a
# package writes the version a release's tag names. No file of the tree
# carries timber's version (no-file-of-a-tree-carries-a-version), and
# `claude plugin validate --strict` fails a manifest or an entry that names
# none, a warning it counts an error. The copy is a scratch folder's, which
# goes as the script ends. boomdrivedev/flume's plugins/validate.sh at
# 450ee442, for timber's plugins.

set -u

if [ $# -ne 1 ] || [ ! -d "$1" ]; then
  echo "usage: plugins/validate.sh <folder>" >&2
  exit 2
fi
here=$(cd "$(dirname "$0")" && pwd)
folder=$(cd "$1" && pwd)

# Under sluice's sandbox only SLUICE_TMP is writable beside the checkout.
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/timber-validate.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

# The JSON file $1 with "version": "0.1.0" where $2, a jq path, names none.
versioned() {
  jq --indent 2 "$2 |= (if has(\"version\") then . else . + {version: \"0.1.0\"} end)" "$1" >"$1.versioned" &&
    mv "$1.versioned" "$1"
}

# The plugin folder $1 copied to $2, its manifest naming a version.
plugin() {
  mkdir -p "$2" && cp -R "$1/." "$2/" || return 1
  if [ -f "$2/.claude-plugin/plugin.json" ]; then
    versioned "$2/.claude-plugin/plugin.json" '.'
  fi
}

copy=$scratch/copy
if [ -f "$folder/.claude-plugin/marketplace.json" ]; then
  mkdir -p "$copy/.claude-plugin" &&
    cp "$folder/.claude-plugin/marketplace.json" "$copy/.claude-plugin/" &&
    versioned "$copy/.claude-plugin/marketplace.json" '.plugins[]' || exit 1
  while IFS= read -r source; do
    case $source in
    ./*) plugin "$folder/$source" "$copy/$source" || exit 1 ;;
    esac
  done < <(jq -r '.plugins[].source | strings' "$folder/.claude-plugin/marketplace.json")
elif [ -f "$folder/.claude-plugin/plugin.json" ]; then
  plugin "$folder" "$copy" || exit 1
else
  echo "validate: $folder holds no .claude-plugin/plugin.json or marketplace.json" >&2
  exit 2
fi

"$here/claude.sh" plugin validate --strict "$copy"
