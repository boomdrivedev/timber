#!/usr/bin/env bash
# The plugin's skills, which teach an agent timber's rules and its setup,
# each at its path. The script lists the files of skills/ and reads none
# of them: no task reads the words of a skill (no-task-reads-markdown).
# The pinned Claude Code's strict validation in plugin-claude-code:validate
# reads them. Each case that fails prints
# `plugin-claude-code: skills: <what>`, and every case runs.

set -u
here=$(cd "$(dirname "$0")" && pwd)
plugin=$(cd "$here/.." && pwd)

failed=0
for file in \
  using-timber/SKILL.md \
  setting-up-timber/SKILL.md \
  setting-up-places/SKILL.md; do
  if [ ! -f "$plugin/skills/$file" ]; then
    echo "plugin-claude-code: skills: no skills/$file" >&2
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "plugin-claude-code: skills: each skill is at its path"
