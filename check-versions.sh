#!/bin/sh
# check-versions.sh [<root>]: no file of the tree at <root>, the
# repository by default, carries timber's version, and nothing of it makes
# a version, a tag or a release (no-file-of-a-tree-carries-a-version,
# a-versions-tag-names-the-commit-that-main-landed,
# a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs).
# timber's publish names and tags each version, and the binary names its
# revision and its build, never a version
# (timbers-binary-names-its-revision-and-its-build). It fails with one
# line for each finding, naming the file:
#
# - a `version` in Cargo.toml's [workspace.package] or a crate's [package];
# - a `version` in the Claude Code plugin's manifest or an entry of the
#   marketplace;
# - a herdr manifest whose `version`, which herdr requires, is not
#   `unversioned`;
# - a [bump] table in cliff.toml, or an `output` in its [changelog];
# - a workflow line, but a comment, that runs `git tag` but to list tags,
#   pushes a `refs/tags/` ref or a tag, runs `gh release` or names
#   `set-version`;
# - a task nix:build, in nix/moon.yml, that runs no `nix build .#default`,
#   matches no `timber --version` to
#   `timber revision $(git rev-parse HEAD), built by `, or runs a
#   `nix eval` of the package's version, and a build job of ci.yml that
#   runs no `moon run nix:build`;
# - a task root:commits, in moon.yml, whose range starts at no
#   `git tag --list 'v*' --sort=-v:refname`, or that runs `git describe`.
#
# Cargo.lock's 0.0.0 for each crate is cargo's record of a crate of no
# version, which names no release, and is not read.
# boomdrivedev/flume's check-versions.sh at af6fa276, for timber's files,
# with the checks of nix:build and root:commits.
# shellcheck disable=SC2016 # the tasks' lines, read as written.
set -u
root=${1:-$(cd "$(dirname "$0")" && pwd)}
cd "$root" || exit 2

found=0
# The findings $1, a line each, said; the check fails where there is one.
report() {
  [ -n "$1" ] || return 0
  printf '%s\n' "$1" | sed 's/^/versions: /' >&2
  found=1
}

# A `version` key in the [workspace.package] or [package] table of the
# manifest $1.
package_versions() {
  awk -v file="$1" '
    /^[ \t]*\[/ { table = $0; gsub(/[ \t]/, "", table) }
    (table == "[workspace.package]" || table == "[package]") && /^[ \t]*version[ \t.=]/ {
      line = $0
      sub(/^[ \t]+/, "", line)
      print file ":" NR ": " table " gives " line ": timber'"'"'s version is no file'"'"'s"
    }
  ' "$1"
}

for manifest in Cargo.toml crates/*/Cargo.toml; do
  [ -f "$manifest" ] && report "$(package_versions "$manifest")"
done

plugin=plugins/claude-code/.claude-plugin/plugin.json
if [ -f "$plugin" ]; then
  report "$(jq -r --arg file "$plugin" '
    select(has("version"))
    | "\($file): gives \"version\": \(.version | tojson): timber'"'"'s version is no file'"'"'s"
  ' "$plugin" 2>&1)"
fi

marketplace=.claude-plugin/marketplace.json
if [ -f "$marketplace" ]; then
  report "$(jq -r --arg file "$marketplace" '
    .plugins[]
    | select(has("version"))
    | "\($file): the entry \(.name) gives \"version\": \(.version | tojson): timber'"'"'s version is no file'"'"'s"
  ' "$marketplace" 2>&1)"
fi

herdr=plugins/herdr/herdr-plugin.toml
if [ -f "$herdr" ]; then
  given=$(awk '
    /^[ \t]*\[/ { exit }
    /^version[ \t]*=/ { line = $0; sub(/^version[ \t]*=[ \t]*/, "", line); print line; exit }
  ' "$herdr")
  [ "$given" = '"unversioned"' ] ||
    report "$herdr: gives version = ${given:-nothing}, not \"unversioned\": timber's version is no file's"
fi

if [ -f cliff.toml ]; then
  report "$(awk '
    /^[ \t]*\[/ { table = $0; gsub(/[ \t]/, "", table) }
    table == "[bump]" && /^[ \t]*\[/ {
      print "cliff.toml:" NR ": " $0 ": git-cliff bumps no version of timber, which timber'"'"'s version rule gives"
    }
    table == "[changelog]" && /^[ \t]*output[ \t]*=/ {
      print "cliff.toml:" NR ": " $0 ": git-cliff writes no output, so timber takes no release commit"
    }
  ' cliff.toml)"
fi

# Each workflow line of $1, but a comment, that makes a version, a tag or
# a release.
releases() {
  awk -v file="$1" '
    /^[ \t]*#/ { next }
    {
      line = $0
      sub(/^[ \t]+/, "", line)
      git = "git[ \t]([^|;&]*[ \t])?"
      what = ""
      if (line ~ (git "tag([ \t]|$)") && line !~ (git "tag[ \t]+(--list|-l)([ \t]|$)"))
        what = "it runs git tag"
      else if (line ~ (git "push([ \t]|$)") && line ~ /refs\/tags\/|--tags|--follow-tags/)
        what = "it pushes a tag"
      else if (line ~ /gh[ \t]+release([ \t]|$)/)
        what = "it runs gh release"
      else if (line ~ /set-version/)
        what = "it names set-version"
      if (what != "")
        print file ":" NR ": " line ": " what ", and timber'"'"'s publish alone names and tags a version"
    }
  ' "$1"
}

for workflow in .github/workflows/*; do
  [ -f "$workflow" ] && report "$(releases "$workflow")"
done

# nix:build holds the flake's binary to the commit it built, and
# root:commits checks the commits since the newest tag by version. Each
# task is read as its lines from `  <task>:` to the next task's, in the
# moon.yml of its project, its comments left out.
# The lines of the task $2 of the moon file $1.
task() {
  awk -v task="  $2:" '
    $0 == task { inside = 1; next }
    inside && /^  [A-Za-z0-9_-]+:$/ { exit }
    inside && /^[^ ]/ { exit }
    inside && !/^ *#/ { print }
  ' "$1"
}
# The task $2 of the moon file $1 has a line that holds the text $3; else
# the finding $4.
names() {
  task "$1" "$2" | grep -Fq -- "$3" || report "$1: the $2 task $4: no line holds $3"
}
# Each line of the task $2 of the moon file $1 that matches the awk
# pattern $3, said as the finding $4.
holds() {
  report "$(task "$1" "$2" | awk -v file="$1" -v task="$2" -v what="$4" "$3"' {
      line = $0
      sub(/^[ \t]+/, "", line)
      print file ": the " task " task " what ": " line
    }')"
}

ci=.github/workflows/ci.yml
if [ -f "$ci" ]; then
  awk '
    $0 == "  build:" { inside = 1; next }
    inside && /^  [A-Za-z0-9_-]+:$/ { exit }
    inside && !/^ *#/ { print }
  ' "$ci" | grep -Fq -- 'moon run nix:build' ||
    report "$ci: the build job holds the binary to no commit: no line runs moon run nix:build"
fi

if [ -f nix/moon.yml ]; then
  names nix/moon.yml build 'nix build .#default' "builds no package of the flake's"
  names nix/moon.yml build '"timber revision $(git rev-parse HEAD), built by "*)' \
    "holds timber --version to no revision at the commit built"
  holds nix/moon.yml build '/nix[ \t]+eval/ && /\.version/' "reads the package's version, which names none"
else
  report "nix/moon.yml: there is none, so no task builds the flake's package"
fi

if [ -f moon.yml ]; then
  names moon.yml commits "git tag --list 'v*' --sort=-v:refname" \
    "starts its range at no newest v* tag by version"
  holds moon.yml commits '/git[ \t]+describe/' "runs git describe, where its range starts at the newest v* tag by version"
else
  report "moon.yml: there is none, so no task checks the commits"
fi

[ "$found" -eq 0 ] || exit 1
echo "versions: no file of the tree carries timber's version, and nothing of it makes a version, a tag or a release"
