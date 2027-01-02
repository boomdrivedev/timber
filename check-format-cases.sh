#!/bin/sh
# The cases of root:format, which root:format-cases runs. Each runs the task's
# own script, as moon reads it from moon.yml, in a scratch repository, and reads
# its exit, its words and the files that it leaves. A failure prints as one
# line, format-cases: <case>: <what>. The script exits non-zero where a case
# fails.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/format-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
cases=0
failed=0

# The host's git settings can color the diff or hand it to another program.
GIT_CONFIG_GLOBAL=/dev/null
GIT_CONFIG_SYSTEM=/dev/null
export GIT_CONFIG_GLOBAL GIT_CONFIG_SYSTEM

(cd "$here" && moon query tasks --project root --id format) >"$scratch/tasks.json"
jq -er '.tasks.root.format.script' "$scratch/tasks.json" >"$scratch/format.bash"

# A case's repository: devenv.nix, by which treefmt finds the tree's root, and
# two scripts that are laid out well, each tracked.
fresh() {
  cases=$((cases + 1))
  tree=$scratch/$cases
  git init -q "$tree"
  printf '{ }\n' >"$tree/devenv.nix"
  printf 'if true; then\n  echo one\nfi\n' >"$tree/one.sh"
  printf 'if true; then\n  echo two\nfi\n' >"$tree/two.sh"
  git -C "$tree" add devenv.nix one.sh two.sh
}

# The task's script run over the case's repository: its exit and its words, with
# a copy of the files from before it in $tree.before.
check() {
  mkdir "$tree.before"
  cp "$tree/devenv.nix" "$tree/one.sh" "$tree/two.sh" "$tree.before/"
  status=0
  (cd "$tree" && bash "$scratch/format.bash") >"$tree.out" 2>&1 </dev/null || status=$?
  out=$(cat "$tree.out")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "format-cases: $named: $what"
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

# `$1` holds no `$2`.
omits() {
  ! says "$1" "$2"
}

# Each file of the case's repository is as it was before the check.
unchanged() {
  diff -r -x .git "$tree.before" "$tree" >/dev/null
}

named="Files that are laid out well"
fresh
check
expect "$named" "it exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it changed a file of the checkout" unchanged

named="A file that is laid out wrongly"
fresh
printf 'if true; then\necho one\nfi\n' >"$tree/one.sh"
git -C "$tree" add one.sh
check
expect "$named" "it exits $status: $out" [ "$status" -ne 0 ]
expect "$named" "it names not one.sh: $out" says "$out" "+++ b/one.sh"
expect "$named" "it prints not the line that it would take out: $out" says "$out" "
-echo one"
expect "$named" "it prints not the line that it wants: $out" says "$out" "
+  echo one"
expect "$named" "it names two.sh, which is laid out well: $out" omits "$out" "two.sh"
expect "$named" "it changed a file of the checkout" unchanged

named="A wrong file beside a change that is not staged"
fresh
printf 'if true; then\necho one\nfi\n' >"$tree/one.sh"
printf 'if true; then\n  echo three\nfi\n' >"$tree/two.sh"
check
expect "$named" "it exits $status: $out" [ "$status" -ne 0 ]
expect "$named" "it reads not one.sh as it is on the disk: $out" says "$out" "
+  echo one"
expect "$named" "it prints the change to two.sh, which is laid out well: $out" omits "$out" "echo three"
expect "$named" "it changed a file of the checkout" unchanged

[ "$failed" -eq 0 ] || exit 1
echo "format-cases: all $cases cases hold"
