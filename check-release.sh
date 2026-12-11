#!/bin/sh
# shellcheck disable=SC2016 # the workflow's lines, read as written.
# A release's tag names the release commit release-commit.sh makes, and a
# build of it takes timber's version from its tree alone
# (timbers-own-github-release-tags-a-release-commit). release-commit.sh,
# run in scratch repositories, makes one commit wherever it runs: two
# clones of one commit, one of them under a host's settings that would
# sign, hook and name another author, make one id, the bot's, dated at its
# parent's commit time, changing exactly the files set-version.sh lists.
# It refuses a tree that differs from its commit and a version that is not
# major.minor.patch, moving nothing. The flake versions its package by
# Cargo.toml's [workspace.package] alone. And CI's workflow releases from
# the release commit: its runs of pushes go one at a time in one group,
# queued and never cancelled for a later push's, and no job names a group
# of its own, which would wait on its own run; the version job reckons
# with next-version.sh, which root:next-version tests, makes the commit,
# holds the flake's package to the release's version on it and hands on
# its id; the binaries job, as sluice's binaries job, installs no Nix,
# makes the commit again, holds it to that id and builds it with cargo,
# given nothing, for x86_64 and arm64 Linux, static against musl, and
# arm64 macOS, and on Linux fails where the binary asks for a program
# interpreter, so each Linux binary runs on a runner with no Nix
# (a-timber-release-runs-on-a-runner-with-no-nix); the release job makes
# the commit again too, tags it, pushes the tag alone and publishes each
# binary's timber-<system>.tar.gz on it once every binary is built; the
# build job holds main's package to 0.0.0 and its binary to the commit
# built; neither job's binary names a version
# (timbers-binary-names-its-revision-and-its-build); and the conventional
# job starts at the newest tag by version. It needs git and jq, the
# shell's, and no credential (tools-at-their-pinned-versions,
# no-gate-check-needs-a-persons-sign-in).
set -u
root=$(cd "$(dirname "$0")" && pwd)
cd "$root" || exit 1

status=0
fail() {
  echo "release: $*" >&2
  status=1
}

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/timber-release.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

# git as a scratch repository's, under no host's settings but the ones a
# case gives.
GIT_CONFIG_GLOBAL=$scratch/empty.gitconfig
GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM
: >"$GIT_CONFIG_GLOBAL"

files=$(sh set-version.sh --files) || {
  echo "release: set-version.sh --files failed" >&2
  exit 1
}

# The scratch commit: the writer, the release's script and the files that
# carry timber's version, committed with a fixed identity and date.
origin=$scratch/origin
git init -q -b main "$origin"
for file in set-version.sh release-commit.sh $files; do
  mkdir -p "$origin/$(dirname "$file")"
  cp "$file" "$origin/$file"
done
git -C "$origin" add -A
GIT_AUTHOR_NAME=scratch GIT_AUTHOR_EMAIL=scratch@example.invalid \
  GIT_AUTHOR_DATE='@1700000000 +0000' \
  GIT_COMMITTER_NAME=scratch GIT_COMMITTER_EMAIL=scratch@example.invalid \
  GIT_COMMITTER_DATE='@1712345678 +0000' \
  git -C "$origin" commit -q -m 'chore: the scratch commit'
base=$(git -C "$origin" rev-parse HEAD)
when=$(git -C "$origin" log -1 --format=%ct HEAD)

clone() {
  git clone -q "$origin" "$scratch/$1"
}

# A host's settings that would sign the commit, run its hooks and name
# another author; release-commit.sh takes none of them.
mkdir -p "$scratch/hooks"
for hook in pre-commit prepare-commit-msg commit-msg; do
  cat >"$scratch/hooks/$hook" <<'EOF'
#!/bin/sh
[ -z "${1:-}" ] || echo "a hook wrote this" >>"$1"
EOF
  chmod +x "$scratch/hooks/$hook"
done
cat >"$scratch/host.gitconfig" <<EOF
[user]
  name = a host
  email = host@example.invalid
[commit]
  gpgsign = true
[gpg]
  program = false
[core]
  hooksPath = $scratch/hooks
EOF

bot='github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>'
release=98.76.54
clone a
clone b
if ! sh "$scratch/a/release-commit.sh" "$release" >/dev/null 2>"$scratch/said"; then
  fail "release-commit.sh $release failed in a clone:"
  cat "$scratch/said" >&2
fi
if ! GIT_CONFIG_GLOBAL=$scratch/host.gitconfig \
  sh "$scratch/b/release-commit.sh" "$release" >/dev/null 2>"$scratch/said"; then
  fail "release-commit.sh $release failed in a clone under a host's settings:"
  cat "$scratch/said" >&2
fi
a=$(git -C "$scratch/a" rev-parse HEAD)
b=$(git -C "$scratch/b" rev-parse HEAD)
[ "$a" = "$b" ] || fail "release-commit.sh $release made $a in one clone and $b in another"
[ "$a" != "$base" ] || fail "release-commit.sh $release made no commit"

# The commit: its subject, its one parent, the bot and its parent's time.
subject=$(git -C "$scratch/a" log -1 --format=%B HEAD)
[ "$subject" = "chore(release): v$release" ] ||
  fail "the release commit says '$subject', not 'chore(release): v$release'"
parents=$(git -C "$scratch/a" log -1 --format=%P HEAD)
[ "$parents" = "$base" ] ||
  fail "the release commit's parents are '$parents', not the scratch commit $base"
for who in a c; do
  name=$(git -C "$scratch/a" log -1 --format="%${who}n <%${who}e>" HEAD)
  [ "$name" = "$bot" ] || fail "the release commit's %${who}n is $name, not $bot"
  at=$(git -C "$scratch/a" log -1 --format="%${who}t" HEAD)
  [ "$at" = "$when" ] || fail "the release commit's %${who}t is $at, not its parent's commit time $when"
done
signed=$(git -C "$scratch/b" cat-file commit HEAD | grep -c '^gpgsig') || :
[ "$signed" = 0 ] || fail "the release commit under a host's settings is signed"

# It changes exactly the files set-version.sh lists, each to the version.
changed=$(git -C "$scratch/a" diff --name-only HEAD^ HEAD | sort)
[ "$changed" = "$(printf '%s\n' "$files" | sort)" ] || {
  fail "the release commit changes"
  printf '%s\n' "$changed" | sed 's/^/  /' >&2
  echo "and set-version.sh lists" >&2
  printf '%s\n' "$files" | sed 's/^/  /' >&2
}
git -C "$scratch/a" show HEAD:Cargo.toml | grep -qx "version = \"$release\"" ||
  fail "the release commit's Cargo.toml gives no version $release"

# A tree that differs from its commit is refused, and HEAD stays.
clone c
echo '# changed' >>"$scratch/c/Cargo.toml"
if sh "$scratch/c/release-commit.sh" "$release" >/dev/null 2>"$scratch/said"; then
  fail "release-commit.sh $release did not refuse a tree that differs from its commit"
elif ! grep -Fq "release-commit: the tree differs from its commit $(git -C "$scratch/c" rev-parse --short HEAD)" "$scratch/said"; then
  fail "release-commit.sh $release refused a changed tree without saying it differs from its commit:"
  cat "$scratch/said" >&2
fi
[ "$(git -C "$scratch/c" rev-parse HEAD)" = "$base" ] ||
  fail "release-commit.sh $release moved HEAD in a tree that differs from its commit"

# A version that is not major.minor.patch is refused, and nothing moves.
clone d
if sh "$scratch/d/release-commit.sh" 0.56 >/dev/null 2>"$scratch/said"; then
  fail "release-commit.sh 0.56 did not refuse the version"
fi
[ "$(git -C "$scratch/d" rev-parse HEAD)" = "$base" ] ||
  fail "release-commit.sh 0.56 moved HEAD"
[ -z "$(git -C "$scratch/d" status --porcelain)" ] ||
  fail "release-commit.sh 0.56 left the tree changed: $(git -C "$scratch/d" status --porcelain)"

# The flake versions its package by Cargo.toml's [workspace.package] alone:
# no variable, no impure read.
if grep -n 'TIMBER_VERSION\|getEnv' flake.nix >"$scratch/said"; then
  fail "flake.nix reads a version from outside the tree:"
  cat "$scratch/said" >&2
fi
grep -q 'workspace = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package;' flake.nix ||
  fail "flake.nix reads no workspace from Cargo.toml's [workspace.package]"
grep -q '^ *inherit (workspace) version;$' flake.nix ||
  fail "flake.nix versions its package by something other than the workspace's version"

# CI releases from the release commit. Each job of the workflow is read as
# its lines from `  <job>:` to the next job's, its comments left out.
ci=.github/workflows/ci.yml
job() {
  awk -v job="  $1:" '
    $0 == job { inside = 1; next }
    inside && /^  [A-Za-z0-9_-]+:$/ { exit }
    inside && !/^ *#/ { print }
  ' "$ci"
}
# Whether the job $1 has a line holding the text $2; fails saying $3.
names() {
  job "$1" | grep -Fq -- "$2" || fail "$ci's $1 job $3: no line holds $2"
}
# Whether the job $1 has no line holding the text $2; fails saying $3.
lacks() {
  if job "$1" | grep -Fn -- "$2" >"$scratch/said"; then
    fail "$ci's $1 job $3:"
    cat "$scratch/said" >&2
  fi
}
for each in build conventional version binaries release; do
  [ -n "$(job "$each")" ] || fail "$ci has no $each job"
done

# Nothing hands a build a version.
if grep -n 'TIMBER_VERSION' "$ci" >"$scratch/said"; then
  fail "$ci names TIMBER_VERSION:"
  cat "$scratch/said" >&2
fi
if grep -n 'nix build' "$ci" | grep -F -- '--impure' >"$scratch/said"; then
  fail "$ci builds with --impure:"
  cat "$scratch/said" >&2
fi

# build: main's package says 0.0.0, and the binary its commit and no
# version.
names build 'version="$(nix eval --raw .#default.version)"' "reads no package version"
names build '[ "$version" = 0.0.0 ]' "holds the package to no 0.0.0"
names build 'nix build .#default' "builds no package"
names build '"timber revision $(git rev-parse HEAD), built by "*)' \
  "matches timber --version to no revision at the commit built"
lacks build 'timber 0.0.0, revision' "matches timber --version to a version"

# conventional: from the newest tag by version.
names conventional "git tag --list 'v*' --sort=-v:refname" "starts at no newest tag by version"
lacks conventional 'git describe' "starts at git describe's tag, on main's history"

# version: reckons with next-version.sh, makes the release commit and
# hands on its id.
names version 'sh next-version.sh' "reckons the version otherwise than by next-version.sh"
names version 'sh release-commit.sh "${tag#v}"' "makes no release commit"
names version 'tag: ${{ steps.next.outputs.tag }}' "hands on no tag"
names version 'commit: ${{ steps.next.outputs.commit }}' "hands on no commit"
names version 'echo "commit=$(git rev-parse HEAD)" >> "$GITHUB_OUTPUT"' "hands on no release commit's id"
# The flake's package names the release's version on the release commit:
# the version job has Nix, and the binaries job none.
names version 'version="$(nix eval --raw .#default.version)"' "reads no package version on the release commit"
names version '[ "$version" = "${tag#v}" ]' "holds the package to no release's version"

# binaries and release: the release commit made again, held to the
# version job's.
for each in binaries release; do
  names "$each" 'COMMIT: ${{ needs.version.outputs.commit }}' "is given no version job's commit"
  names "$each" 'sh release-commit.sh "${TAG#v}"' "makes no release commit"
  names "$each" 'made="$(git rev-parse HEAD)"' "reads no commit it made"
  names "$each" '[ "$made" = "$COMMIT" ]' "holds its commit to no version job's"
done

# binaries: sluice's binaries job. cargo builds the release commit with
# nothing given, by rust-toolchain.toml's Rust, for each target: Linux's
# static against musl, macOS's with the system's libraries. The job
# installs no Nix, so its run of each binary is where no Nix is; a Linux
# binary that asks for a program interpreter fails it; and the binary
# names the commit and no version. Each is packed as
# timber-<system>.tar.gz, holding timber.
for line in 'target: x86_64-unknown-linux-musl' 'target: aarch64-unknown-linux-musl' \
  'target: aarch64-apple-darwin' 'os: ubuntu-24.04-arm' \
  'system: x86_64-linux' 'system: aarch64-linux' 'system: aarch64-darwin'; do
  names binaries "$line" "builds no target of sluice's binaries job's"
done
names binaries 'musl-tools' "installs no musl-tools for Linux's static binary"
names binaries 'rustup toolchain install' "installs no rust-toolchain.toml's Rust"
names binaries 'rustup target add "$TARGET"' "adds no target"
# The package is $package: check-targets.sh reads a line of a script a
# task runs that holds cargo's build of timber as that build, and this
# one runs no cargo (a-timber-release-runs-on-a-runner-with-no-nix).
package=timber
names binaries "cargo build --release --locked -p $package"' --target "$TARGET"' "builds no binary with cargo"
names binaries 'readelf -lW' "reads no Linux binary's program headers"
names binaries 'program interpreter' "fails on no Linux binary that asks for a program interpreter"
names binaries '"timber revision $COMMIT, built by "*)' \
  "matches timber --version to no revision at the release commit"
names binaries '-C "target/$TARGET/release" timber' "packs no binary cargo built"
names binaries 'timber-${{ matrix.system }}.tar.gz' "packs no timber-<system>.tar.gz"
lacks binaries 'timber ${TAG#v}, revision' "matches timber --version to a version"
for line in install-nix-action 'nix build' 'nix eval' 'nix shell' result/bin; do
  lacks binaries "$line" "needs Nix, so runs no binary where no Nix is"
done
lacks binaries TIMBER_REVISION "gives the build a revision"

# release: it waits on every binary and publishes each one's asset.
names release 'needs: [version, binaries]' "waits on no binaries job"
names release 'timber-*.tar.gz' "publishes no binary's timber-<system>.tar.gz"

# release: the notes, from main's range, then the commit, the tag, the tag
# pushed alone and the release on it.
names release 'git-cliff --unreleased' "writes no notes from the newest tag"
notes=$(job release | grep -nF 'git-cliff --unreleased' | head -n 1 | cut -d : -f 1)
made=$(job release | grep -nF 'sh release-commit.sh' | head -n 1 | cut -d : -f 1)
[ -z "$notes" ] || [ -z "$made" ] || [ "$notes" -lt "$made" ] ||
  fail "$ci's release job writes its notes after the release commit, whose range is not main's"
names release 'git tag "$TAG"' "tags nothing"
pushes=$(job release | grep -F 'git push' | sed 's/^ *//')
[ "$pushes" = 'git push origin "refs/tags/$TAG"' ] || {
  fail "$ci's release job pushes otherwise than the tag alone, once, with no + and no --force:"
  printf '%s\n' "$pushes" >&2
}
lacks release '--force' "forces a push"
names release 'gh release create "$TAG" --verify-tag' "publishes on no tag it verifies"
lacks release '--target' "publishes at a target, not the tag"

# The whole workflow: a push's run waits for the one before it, in one
# group, so its version job reckons from the tags the release before it
# pushed; a pull request's run waits for none. A job's group of its own
# would wait on its own run.
group="group: \${{ github.event_name == 'push' && 'release' || format('pull-request-{0}', github.run_id) }}"
concurrency=$(awk '/^concurrency:$/ { on = 1; next } on && /^[^ ]/ { exit } on { sub(/^ +/, ""); print }' "$ci")
printf '%s\n' "$concurrency" | grep -qxF -- "$group" ||
  fail "$ci puts the runs of pushes in no one group: no concurrency's $group"
printf '%s\n' "$concurrency" | grep -qxF -- 'cancel-in-progress: false' ||
  fail "$ci cancels a push's run for a later push's: no concurrency's cancel-in-progress: false"
if grep -nE '^    concurrency:' "$ci" >"$scratch/said"; then
  fail "$ci has a job that names a group of its own, which waits on its own run:"
  cat "$scratch/said" >&2
fi

[ "$status" -ne 0 ] || echo "release: release-commit.sh makes one release commit wherever it runs, a build takes timber's version from its tree alone, and CI releases from the release commit, one push at a time, with Linux binaries cargo built static and with no Nix"
exit $status
