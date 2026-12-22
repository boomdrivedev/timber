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
  for file in .config/timber.toml .config/sluice.toml; do
    cp "$here/$file" "$tree/$file"
  done
  cp "$here"/.github/workflows/* "$tree/.github/workflows/"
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

named="A fourth workflow"
fresh
printf 'name: ci\non: push\njobs: {}\n' >"$tree/.github/workflows/ci.yml"
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not ci.yml: $out" \
  says "$out" "release: .github/workflows/ci.yml: is no workflow of the pool's or timber's, and the repository keeps sluice.yml, sluice-pr.yml and timber.yml alone"

named="A missing workflow"
fresh
rm "$tree/.github/workflows/timber.yml"
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not timber.yml: $out" \
  says "$out" "release: .github/workflows/timber.yml: is missing"

named="No build of the flake"
fresh
edit .config/sluice.toml '$0 != "  \"nix:build\"," { print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not main and nix:build: $out" \
  says "$out" "release: main: requires no nix:build, which builds the flake on deneb"

named="main as the deleted workflow's identity"
fresh
edit .config/timber.toml '{ sub(/workflows\/timber\.yml@refs\/heads\/main/, "workflows/ci.yml@refs/heads/main"); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not main and timber.yml: $out" \
  says "$out" "where it is .github/workflows/timber.yml@refs/heads/main"

named="A task moon lacks"
fresh
edit .config/timber.toml '{ sub(/task = "cli:dist-x86_64-linux"/, "task = \"cli:dist-x86-linux\""); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the output and the task: $out" \
  says "$out" 'release: [build.outputs."timber-x86_64-linux.tar.gz"] names cli:dist-x86-linux, which is no task of cli'

named="A site output another task makes"
fresh
edit .config/timber.toml '{ sub(/task = "site:release"/, "task = \"site:build\""); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the output and both tasks: $out" \
  says "$out" 'release: [build.outputs."timber-site.tar.gz"] names site:build, where site:release makes it'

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
  says "$out" "release: [version]: breaking_always_bump_major is unnamed, where it is false"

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

named="The macOS archive on deneb's system"
fresh
edit .config/sluice.toml '{ sub(/^"cli:dist-aarch64-darwin" = \["pool-macos-arm64"\]$/, "\"cli:dist-aarch64-darwin\" = [\"macos-arm64\"]"); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not cli:dist-aarch64-darwin and pool-macos-arm64: $out" \
  says "$out" "release: main: runs cli:dist-aarch64-darwin on macos-arm64, where it runs on pool-macos-arm64"

named="A bolt's gate that builds no macOS archive"
fresh
edit .config/sluice.toml '
  /^\[/ { table = $0 }
  !(table == "[branches.\"bolt/*\"]" && $0 == "  \"cli:dist-aarch64-darwin\",") { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not bolt/* and cli:dist-aarch64-darwin: $out" \
  says "$out" "release: bolt/*: requires no cli:dist-aarch64-darwin, so a merge into it builds no timber-aarch64-darwin.tar.gz"

named="A bolt's archive on another system than main's"
fresh
edit .config/sluice.toml '
  /^\[/ { table = $0 }
  table == "[branches.\"bolt/*\".systems_for]" && $0 == "\"cli:dist-x86_64-linux\" = [\"linux-x64\"]" {
    $0 = "\"cli:dist-x86_64-linux\" = [\"macos-arm64\"]"
  }
  { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not bolt/*, cli:dist-x86_64-linux and linux-x64: $out" \
  says "$out" "release: bolt/*: runs cli:dist-x86_64-linux on macos-arm64, where it runs on linux-x64"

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
edit .config/timber.toml '{ sub(/workflows\/sluice\.yml@refs\/heads\/main/, "workflows/timber.yml@refs/heads/main"); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not forge and both workflows: $out" \
  says "$out" "release: forge: timber's verdicts' signer is https://github.com/boomdrivedev/timber/.github/workflows/timber.yml@refs/heads/main, and timber's pool signs as .github/workflows/sluice.yml@refs/heads/main"

named="An acceptance that asks no provenance"
fresh
edit .config/timber.toml '{ sub(/kind = "provenance"/, "kind = \"review\""); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not main's provenance: $out" \
  says "$out" "release: acceptance: requires no provenance by main, which tells each archive's output"

named="A test job given the identity"
fresh
cat >>"$tree/.github/workflows/timber.yml" <<'EOF2'
  build:
    runs-on: ubuntu-latest
    permissions:
      id-token: write
    steps:
      - run: cargo test
EOF2
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not build: $out" \
  says "$out" "release: timber.yml: holds the job build beside timber, where timber is its one job"

# The job's step of timber's action, from its uses line to the job's
# end, as the tree's timber.yml writes it.
publish_step='/^      - uses: boomdrivedev\/timber-action@/'

named="A publish by a fix build's commit"
fresh
edit .github/workflows/timber.yml '{ sub(/^      - uses: boomdrivedev\/timber-action@[^ ]+$/, "      - uses: boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5"); print }'
check
expect "$named" "the case planted no timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5" \
  grep -q '^      - uses: boomdrivedev/timber-action@ac1f56638787cfcb935fb41984584ae95ca201f5$' "$tree/.github/workflows/timber.yml"
expect "$named" "check-release.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it says not that the release is wired: $out" \
  says "$out" "are wired as the releases spec has them"

# The job's steps before timber's action ran it: a checkout, an install
# by hand, and a step that publishes and follows.
cat >"$scratch/by-hand.yml" <<'EOF2'
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
          fetch-tags: true
      - name: Install timber
        run: |
          archive="$RUNNER_TEMP/timber-x86_64-linux.tar.gz"
          curl -fsSL -o "$archive" "https://github.com/boomdrivedev/timber/releases/download/timber-2cbefac/timber-x86_64-linux.tar.gz"
          printf '%s  %s\n' "$DIGEST" "$archive" | sha256sum --check --status
          mkdir -p "$RUNNER_TEMP/bin"
          tar -xzf "$archive" -C "$RUNNER_TEMP/bin"
          echo "$RUNNER_TEMP/bin" >> "$GITHUB_PATH"
        env:
          DIGEST: 7f40f7b2c9f7cb97198dd68a43246668a541abd394639888716ef2bf152213ef
      - name: Publish the landing, and follow the version it names
        run: |
          timber publish "$GITHUB_SHA" --json > "$RUNNER_TEMP/published.json"
          version=$(jq -r '.. | objects | select(.published? == "version") | .version' "$RUNNER_TEMP/published.json")
          timber follow "$version"
EOF2

named="A hand-written install"
fresh
edit .github/workflows/timber.yml "
  $publish_step {
    while ((getline line < \"$scratch/by-hand.yml\") > 0) print line
    skip = 1; next
  }
  skip && /^      - |^  [a-z]/ { skip = 0 }
  !skip { print }
"
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
for tool in curl sha256sum tar; do
  expect "$named" "it names not $tool: $out" \
    says "$out" "release: timber.yml: runs $tool, where timber's action installs timber and checks its digest"
done
expect "$named" "it names not the step Install timber: $out" \
  says "$out" "release: timber.yml: runs the step \"Install timber\", where timber's action is its one step"
expect "$named" "it names not timber's action: $out" \
  says "$out" "release: timber.yml: runs no step of boomdrivedev/timber-action, which publishes the landing and follows each version"

named="A short hash"
fresh
edit .github/workflows/timber.yml '{ sub(/^      - uses: boomdrivedev\/timber-action@[^ ]+$/, "      - uses: boomdrivedev/timber-action@ac1f566"); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the short hash: $out" \
  says "$out" "release: timber.yml: names boomdrivedev/timber-action at ac1f566, which is neither a released tag nor a full commit hash"

named="No drive"
fresh
edit .github/workflows/timber.yml '$0 !~ /^          drive: / { print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the drive: $out" \
  says "$out" "release: timber.yml: gives boomdrivedev/timber-action no drive"

named="A job that names no store"
fresh
edit .github/workflows/timber.yml '$0 !~ /^      SECRETSPEC_PROVIDER: / { print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not SECRETSPEC_PROVIDER: $out" \
  says "$out" 'release: timber.yml: sets no SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }} in its job, by which an apply reads its credentials'

named="A credential given to the step"
fresh
edit .github/workflows/timber.yml '{ print } /^          drive: / { print "          credentials: ${{ secrets.CLOUDFLARE_SITES }}" }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the input credentials: $out" \
  says "$out" "release: timber.yml: gives boomdrivedev/timber-action credentials, where an apply reads each from its installation's store"

named="Another credential's name"
fresh
edit .config/timber.toml '{ sub(/"TIMBER_RELEASES"/, "\"RELEASES\""); sub(/"CLOUDFLARE_SITES"/, "\"SITES\""); print }'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not TIMBER_RELEASES: $out" \
  says "$out" "release: installations.timber.github: its GitHub release names no credential TIMBER_RELEASES"
expect "$named" "it names not CLOUDFLARE_SITES: $out" \
  says "$out" "release: installations.site.live: its deploy names no credential CLOUDFLARE_SITES"

named="A publish that installs Nix"
fresh
edit .github/workflows/timber.yml "
  $publish_step { print \"      - uses: cachix/install-nix-action@v31\" }
  { print }
"
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not the install of Nix: $out" \
  says "$out" "release: timber.yml: installs Nix by install-nix-action, where the job installs no Nix"
expect "$named" "it names not the step beside timber's action: $out" \
  says "$out" "release: timber.yml: runs the step uses: cachix/install-nix-action@v31, where timber's action is its one step"

named="A release that follows stable"
fresh
edit .config/timber.toml '
  /^\[/ { table = $0 }
  table == "[installations.timber.github]" && $0 == "channel = \"beta\"" { $0 = "channel = \"stable\"" }
  { print }
'
check
expect "$named" "check-release.sh exits $status" [ "$status" -ne 0 ]
expect "$named" "it names not github, stable and beta: $out" \
  says "$out" "release: installations.timber.github: follows stable, where it follows beta"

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
