#!/bin/sh
# shellcheck disable=SC2016 # The files' own $ names, planted as text.
# The cases of check-release.sh, which root:release-cases runs, one for
# each break of the scenarios of the `releases` spec: each runs sh
# check-release.sh over a scratch copy of the files it reads, with one
# break planted, and reads its exit and its words; cli's tasks are this
# repository's. The tree's own files pass. It prints each failure as one
# line, release-cases: <case>: <what>, exits non-zero where any case
# fails, and says every case holds otherwise. boomdrivedev/sluice's
# check-release-cases.sh at a6a4f1d77, for timber's files and the cases
# of timber's spec. It starts no git, and its scratch folder is under
# ${SLUICE_TMP:-${TMPDIR:-/tmp}}.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/release-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
cases=0
failed=0

# A case's tree: a copy of each file check-release.sh reads.
fresh() {
  cases=$((cases + 1))
  tree=$scratch/$cases
  mkdir -p "$tree/.config" "$tree/.github/workflows"
  for file in .config/timber.toml .config/sluice.toml .github/workflows/ci.yml .github/workflows/sluice.yml; do
    cp "$here/$file" "$tree/$file"
  done
}

# check-release.sh run over the case's tree: its exit and its words.
check() {
  status=0
  sh "$here/check-release.sh" "$tree" >"$tree.out" 2>&1 </dev/null || status=$?
  out=$(cat "$tree.out")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "release-cases: $named: $what"
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

# The file `$1` of the case's tree as the awk program `$2` writes it.
edit() {
  awk "$2" "$tree/$1" >"$tree/$1.planted"
  mv "$tree/$1.planted" "$tree/$1"
}

named="The tree as it lands"
fresh
check
expect "$named" "check-release.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it says not that the release is wired: $out" \
  says "$out" "are wired as the releases spec has them"

named="A task moon lacks"
fresh
edit .config/timber.toml '{ sub(/task = "cli:dist-x86_64-linux"/, "task = \"cli:dist-x86-linux\""); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the output and the task: $out" \
  says "$out" 'release: [build.outputs."timber-x86_64-linux.tar.gz"] names cli:dist-x86-linux, which is no task of cli'

named="An input outside the component"
fresh
edit .config/timber.toml '$0 != "  \"schema/**\"," { print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the task and schema/**: $out" \
  says "$out" "release: cli:dist-x86_64-linux reads schema/**, which is not among the component's paths"

named="The given bump of the major version"
fresh
edit .config/timber.toml '$0 != "breaking_always_bump_major = false" { print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not [version] and breaking_always_bump_major: $out" \
  says "$out" "release: [version]: breaking_always_bump_major is unnamed, true as given, where it is false"

named="A dist task deneb could take"
fresh
edit .config/sluice.toml '
  /^\[/ { table = $0 }
  !(table == "[signers.sessions]" && $0 == "systems = [\"macos-arm64\"]") { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not sessions and linux-x64: $out" \
  says "$out" "release: sessions claims linux-x64, so deneb could build cli:dist-x86_64-linux"

named="A bolt's gate that builds the archives"
fresh
edit .config/sluice.toml '
  /^\[/ { table = $0 }
  table == "[branches.\"bolt/*\"]" && $0 == "required = [\"#check-static\", \"#check-fast\"]" {
    $0 = "required = [\"#check-static\", \"#check-fast\", \"cli:dist-x86_64-linux\"]"
  }
  { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not bolt/* and cli:dist-x86_64-linux: $out" \
  says "$out" "release: bolt/*: requires cli:dist-x86_64-linux, which only main's gate runs"

# The run job's push step, from its uses line to the line after its
# checkout, as the tree's sluice.yml writes it.
push_step='/^      - uses: boomdrivedev\/timber-action\/push@/'

named="A push through timber's action at another ref"
fresh
edit .github/workflows/sluice.yml '{ sub(/timber-action\/push@v1$/, "timber-action/push@df8c1a0fa2e01a708757adfd89c756ad00ee8292"); print }'
check
expect "$named" "check-release.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it says not that the release is wired: $out" \
  says "$out" "are wired as the releases spec has them"

named="A push with no checkout"
fresh
edit .github/workflows/sluice.yml '$0 !~ /^          checkout: \$\{\{ steps\.sluice\.outputs\.checkout \}\}$/ { print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the push and checkout: $out" \
  says "$out" 'release: sluice.yml: the run job'"'"'s push names no checkout, where it takes the sluice step'"'"'s ${{ steps.sluice.outputs.checkout }}'

named="A checkout that is not the sluice step's"
fresh
edit .github/workflows/sluice.yml '{ sub(/^          checkout: \$\{\{ steps\.sluice\.outputs\.checkout \}\}$/, "          checkout: ${{ github.workspace }}"); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not both checkouts: $out" \
  says "$out" 'release: sluice.yml: the run job'"'"'s push takes the checkout ${{ github.workspace }}, where it takes the sluice step'"'"'s ${{ steps.sluice.outputs.checkout }}'

named="No push"
fresh
edit .github/workflows/sluice.yml "
  $push_step { skip = 1; next }
  skip && /^      - |^  [a-z]/ { skip = 0 }
  !skip { print }
"
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the push: $out" \
  says "$out" "release: sluice.yml: the run job's own steps run no boomdrivedev/timber-action/push"

named="A push that runs timber by hand"
fresh
edit .github/workflows/sluice.yml "
  $push_step {
    print \"      - name: Push each build's cache entry to timber's store\"
    print \"        working-directory: \${{ steps.sluice.outputs.checkout }}\"
    print \"        run: nix run \\\"\$TIMBER\\\" -- push --left --json\"
    print \"        env:\"
    print \"          TIMBER: github:boomdrivedev/timber/v0.16.1\"
    skip = 1; next
  }
  skip && /^      - |^  [a-z]/ { skip = 0 }
  !skip { print }
"
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the push: $out" \
  says "$out" "release: sluice.yml: the run job's own steps run no boomdrivedev/timber-action/push"

named="Another workflow as the verdicts' signer"
fresh
edit .config/timber.toml '{ sub(/workflows\/sluice\.yml@refs\/heads\/main/, "workflows/ci.yml@refs/heads/main"); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not forge and both workflows: $out" \
  says "$out" "release: forge: timber's verdicts' signer is https://github.com/boomdrivedev/timber/.github/workflows/ci.yml@refs/heads/main, and timber's pool signs as .github/workflows/sluice.yml@refs/heads/main"

named="An acceptance that asks no provenance"
fresh
edit .config/timber.toml '{ sub(/kind = "provenance"/, "kind = \"review\""); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not main's provenance: $out" \
  says "$out" "release: acceptance: requires no provenance by main, which tells each archive's output"

named="A test job given the identity"
fresh
edit .github/workflows/ci.yml '
  { print }
  $0 == "  build:" { print "    permissions:"; print "      id-token: write" }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not build: $out" \
  says "$out" "release: build: is granted id-token: write, which only publish is"

named="A release that follows beta"
fresh
edit .config/timber.toml '
  /^\[/ { table = $0 }
  table == "[installations.timber.github]" && $0 == "channel = \"stable\"" { $0 = "channel = \"beta\"" }
  { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not github and stable: $out" \
  says "$out" "release: installations.timber.github: follows beta, where it follows stable"

named="An archive left off the release"
fresh
edit .config/timber.toml '
  /^\[/ { table = $0 }
  !(table == "[installations.timber.github]" && $0 == "  \"timber-aarch64-linux.tar.gz\",") { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not timber-aarch64-linux.tar.gz: $out" \
  says "$out" "release: installations.timber.github: its GitHub release holds no timber-aarch64-linux.tar.gz"

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "release-cases: every case holds"
