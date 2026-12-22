#!/bin/sh
# shellcheck disable=SC2016 # jq's and the workflows' own $ names, read as text.
# How a landing of main becomes a release of timber, held to the
# requirements of the `releases` spec: boomdrivedev/sluice's
# check-release.sh at 1c30b4b7f, for timber's files. It reads
# .config/timber.toml, .config/sluice.toml and .github/workflows/ in the
# tree at <root>, the repository by default, and the projects' tasks as
# `moon query tasks` gives them in this repository, and fails one line
# `release: <what>` per finding:
#
# - .github/workflows/ holds sluice.yml, sluice-pr.yml and timber.yml, the
#   pool's workflows and timber's one, and no other file
#   (`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
#   `every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`);
# - the components `timber`, prefix `v`, and `site`, prefix `site-v`:
#   each archive an output packed as `file`, made by its task, and each
#   input of that task among its component's paths; and [version] keeps
#   the major version, `breaking_always_bump_major = false`;
# - main's gate and each bolt's run #check-static on macos-arm64, trust
#   forge, and require each output's task on its own system, the two
#   Linux ones, the pool's Mac, pool-macos-arm64, for the macOS archive
#   and linux-x64 for the site's, which only the pool has a runner for and
#   deneb's signer does not claim, so a bolt's merge builds the same files
#   as a merge into main
#   (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`,
#   `each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for@635eacb32908`);
#   and main requires nix:build on macos-arm64, which the pool has no
#   runner for, so deneb builds the flake;
# - the pool's run job pushes each build's cache entry as the
#   repository's own step, by `boomdrivedev/timber-action/push` at any
#   ref, whose input `checkout` is the output `checkout` of the job's step
#   of `boomdrivedev/sluice-action`, so it runs `timber push --left` in
#   the checkout the checks ran in
#   (`timbers-action-pushes-a-checks-jobs-cache-entries@d03bba119e99`); a
#   step that runs timber by hand is no such push
#   (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`),
#   and which timber the push runs is the action's, which the check reads
#   nothing of;
# - timber's acceptance requires the verdict of each archive's task by
#   `forge`, the workflow identity sluice's [signers.forge] names, and
#   main's provenance of every artifact, which tells each archive's
#   output, so each is asked its own task's verdict alone
#   (`the-policy-names-the-artifacts-each-claim-is-asked-of`), and `main`
#   is timber.yml's on main, claiming provenance and promotion alone;
# - timber.yml runs on a push of main, and its one job, `timber`, runs one
#   at a time with none cancelled, builds and tests nothing, and is
#   granted the workflow's identity. Its one step is
#   `boomdrivedev/timber-action` with the inputs `registry` and `drive`,
#   which publishes and then follows a push and applies a dispatch, at a
#   released tag or at a commit by its full hash, the form a stuck
#   release's fix build takes
#   (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
#   The job sets the store of the dispatch's installation, the token that
#   opens it and TIMBER_RELEASES as the job's own token, and gives the
#   step no credential
#   (`timber-gets-each-credential-through-secretspec`). No step runs curl, sha256sum or tar, or installs Nix
#   (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`),
#   and each other step is refused by its name; which timber the action
#   runs, and how, the check reads nothing of;
# - the installation `github` of timber is applied by GitHub Actions, to
#   a GitHub release with the credential `TIMBER_RELEASES` whose assets
#   are the archives, and follows beta, the channel the releases spec
#   names (openspec/changes/timbers-github-release-follows-beta,
#   design.md, decision 1, which departs from
#   `timbers-own-github-release-follows-its-stable@839a27c286cc`), and
#   `live` of site deploys with the credential `CLOUDFLARE_SITES`.
#
# The TOML files are read by the nix devenv.nix pins, TIMBER_FLAKE_NIX,
# offline and read-only against a dummy store, as nix/check.sh reads the
# flake; the workflows by their text, job by job; actionlint,
# root:lint-actionlint, reads their keys and shell. jq is devenv's.
#
# Usage: check-release.sh [<root>]
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=${1:-$here}
status=0

fail() {
  echo "release: $*" >&2
  status=1
}

if [ -z "${TIMBER_FLAKE_NIX:-}" ]; then
  echo "release: TIMBER_FLAKE_NIX is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

# The TOML file $1 of the tree as JSON.
toml() {
  "$TIMBER_FLAKE_NIX" eval --raw --offline --read-only --impure \
    --store 'dummy://?store=/timber-check/store' \
    --extra-experimental-features nix-command \
    --expr "builtins.toJSON (builtins.fromTOML (builtins.readFile \"$root/$1\"))"
}

timber=$(toml .config/timber.toml) || {
  fail ".config/timber.toml could not be read"
  exit 1
}
sluice=$(toml .config/sluice.toml) || {
  fail ".config/sluice.toml could not be read"
  exit 1
}
tasks=$(cd "$here" && moon query tasks) || {
  fail "moon query tasks failed"
  exit 1
}
workflows=$root/.github/workflows
pool=$workflows/sluice.yml
workflow=$workflows/timber.yml

# jq's answer of the JSON $1 to the filter $2, with `$v` the text $3.
of() {
  printf '%s' "$1" | jq -r --arg v "${3:-}" "$2"
}

# Each finding a loop wrote to the file $1, said, failing the check.
said() {
  if [ -s "$1" ]; then
    cat "$1" >&2
    status=1
  fi
}

# The workflows: the pool's two and timber's one, and no other file.
kept='sluice.yml sluice-pr.yml timber.yml'
for name in $kept; do
  [ -f "$workflows/$name" ] ||
    fail ".github/workflows/$name: is missing, and the repository keeps sluice.yml, sluice-pr.yml and timber.yml"
done
if [ -d "$workflows" ]; then
  for file in "$workflows"/* "$workflows"/.[!.]*; do
    [ -e "$file" ] || continue
    name=${file##*/}
    case " $kept " in
    *" $name "*) ;;
    *) fail ".github/workflows/$name: is no workflow of the pool's or timber's, and the repository keeps sluice.yml, sluice-pr.yml and timber.yml alone" ;;
    esac
  done
fi

# The outputs: each `<component> <output> <task> <system>`.
outputs='timber timber-x86_64-linux.tar.gz cli:dist-x86_64-linux linux-x64
timber timber-aarch64-linux.tar.gz cli:dist-aarch64-linux linux-arm64
timber timber-aarch64-darwin.tar.gz cli:dist-aarch64-darwin pool-macos-arm64
site timber-site.tar.gz site:release linux-x64'

# The components: timber, prefix v, and its site, prefix site-v
# (a-site-is-a-component-that-timber-publishes-and-applies).
declared=$(of "$timber" '[.component[]?.name] | sort | join(" ")')
[ "$declared" = "site timber" ] ||
  fail "component: .config/timber.toml declares ${declared:-no component}, where it declares timber and site"
for pair in timber:v site:site-v; do
  name=${pair%%:*}
  want=${pair#*:}
  prefix=$(of "$timber" '[.component[]? | select(.name == $v)][0].prefix // ""' "$name")
  [ -z "$(of "$timber" '[.component[]? | select(.name == $v)][0].name // ""' "$name")" ] ||
    [ "$prefix" = "$want" ] ||
    fail "component $name: its prefix is ${prefix:-none}, where it is $want"
done
# The family's bump, which each component's policy names: a breaking
# change never makes timber 1.0.0 of itself
# (`a-breaking-change-bumps-the-minor-version-while-the-major-is-0`).
bump=$(of "$timber" 'if .version.breaking_always_bump_major == null then "unnamed" else (.version.breaking_always_bump_major | tostring) end')
[ "$bump" = false ] ||
  fail "[version]: breaking_always_bump_major is $bump, where it is false"
printf '%s\n' "$outputs" | while read -r component output task system; do
  paths=$(of "$timber" '[.component[]? | select(.name == $v)][0].paths[]?' "$component")
  [ "$(of "$timber" "[.component[]? | select(.name == \"$component\")][0].outputs // [] | index(\$v) != null" "$output")" = true ] ||
    echo "release: component $component: names no output $output"
  [ "$(of "$timber" "[.component[]? | select(.name == \"$component\")][0].projections[\$v] // \"\"" "$output")" = file ] ||
    echo "release: component $component: packs $output as no file"
  named=$(of "$timber" '.build.outputs[$v].task // ""' "$output")
  [ "$named" = "$task" ] ||
    echo "release: [build.outputs.\"$output\"] names ${named:-no task}, where $task makes it"
  project=${named%%:*}
  id=${named#*:}
  if [ "$id" = "$named" ] || [ "$(of "$tasks" '.tasks[$v] != null' "$project")" != true ] ||
    [ "$(of "$tasks" ".tasks[\"$project\"][\$v] != null" "$id")" != true ]; then
    echo "release: [build.outputs.\"$output\"] names ${named:-no task}, which is no task of ${task%%:*}"
    continue
  fi
  # Each input the task reads, as a component's path: moon's own
  # configuration and what the task leaves out aside.
  of "$tasks" ".tasks[\"$project\"][\$v].inputs[] | (.file // .glob)" "$id" | while read -r input; do
    case $input in
    '!'* | /.moon/*) continue ;;
    esac
    path=${input#/}
    path=${path%/\*}
    printf '%s\n' "$paths" | grep -Fqx -- "$path" ||
      echo "release: $named reads $path, which is not among the component's paths"
  done
done >"$scratch/component"
said "$scratch/component"

# The gates and the pool: main's and each bolt's, which build the same
# files.
for branch in main 'bolt/*'; do
  [ "$(of "$sluice" '.branches[$v].required // [] | index("#check-static") != null' "$branch")" = true ] ||
    fail "$branch: requires no #check-static"
  [ "$(of "$sluice" '.branches[$v].systems // [] | join(" ")' "$branch")" = macos-arm64 ] ||
    fail "$branch: runs #check-static on $(of "$sluice" '.branches[$v].systems // [] | join(", ")' "$branch"), where it runs on macos-arm64"
  [ "$(of "$sluice" '.branches[$v].trust // [] | index("forge") != null' "$branch")" = true ] ||
    fail "$branch: trusts no forge, whose verdicts of the archives it requires"
done
# The flake: deneb builds it in main's gate, on macos-arm64, which the
# pool has no runner for.
[ "$(of "$sluice" '.branches.main.required // [] | index("nix:build") != null')" = true ] ||
  fail "main: requires no nix:build, which builds the flake on deneb"
flake=$(of "$sluice" '.branches.main.systems_for["nix:build"] // [] | join(" ")')
[ -z "$flake" ] || [ "$flake" = macos-arm64 ] ||
  fail "main: runs nix:build on $flake, where it runs on macos-arm64, on deneb"
[ -z "$(of "$sluice" '.pools.forge.runners["macos-arm64"] // ""')" ] ||
  fail "pools.forge: has a runner for macos-arm64, so the pool could take nix:build, which deneb builds"
sessions=$(of "$sluice" 'if .signers.sessions.systems == null then "every" else (.signers.sessions.systems | join(" ")) end')
printf '%s\n' "$outputs" | while read -r component output task system; do
  for branch in main 'bolt/*'; do
    [ "$(of "$sluice" ".branches[\"$branch\"].required // [] | index(\$v) != null" "$task")" = true ] ||
      echo "release: $branch: requires no $task, so a merge into it builds no $output"
    on=$(of "$sluice" ".branches[\"$branch\"].systems_for[\$v] // [] | join(\" \")" "$task")
    [ "$on" = "$system" ] ||
      echo "release: $branch: runs $task on ${on:-no system of its own}, where it runs on $system"
  done
  [ -n "$(of "$sluice" '.pools.forge.runners[$v] // ""' "$system")" ] ||
    echo "release: pools.forge: has no runner for $system, which $task runs on"
  case " $sessions " in
  *" every "* | *" $system "*)
    echo "release: sessions claims $system, so deneb could build $task: its signer claims macos-arm64 alone"
    ;;
  esac
done >"$scratch/gates"
said "$scratch/gates"

# The signers and the acceptance.
forge_workflow=$(of "$sluice" '.signers.forge.github.workflow // ""')
forge_ref=$(of "$sluice" '.signers.forge.github.ref // ""')
identity="$forge_workflow@$forge_ref"
[ "$identity" = .github/workflows/sluice.yml@refs/heads/main ] ||
  fail "signers.forge: .config/sluice.toml names $identity, where the pool signs as .github/workflows/sluice.yml@refs/heads/main"
verdicts=$(of "$timber" '.signers.forge.workflow // ""')
case $verdicts in
https://github.com/*/*/"$identity") ;;
*) fail "forge: timber's verdicts' signer is ${verdicts:-no workflow}, and timber's pool signs as $identity" ;;
esac
[ "$(of "$timber" '.signers.forge.kinds // [] | join(" ")')" = verdict ] ||
  fail "forge: claims $(of "$timber" '.signers.forge.kinds // [] | join(", ")'), where it claims verdicts alone"
main=$(of "$timber" '.signers.main.workflow // ""')
case $main in
https://github.com/*/*/.github/workflows/timber.yml@refs/heads/main) ;;
*) fail "main: timber's signer main is ${main:-no workflow}, where it is .github/workflows/timber.yml@refs/heads/main" ;;
esac
[ "$(of "$timber" '.signers.main.kinds // [] | sort | join(" ")')" = "promotion provenance" ] ||
  fail "main: claims $(of "$timber" '.signers.main.kinds // [] | join(", ")'), where it claims provenance and promotion alone"
[ "$(of "$timber" '[.acceptance.require[]? | select(.kind == "provenance" and .signers == ["main"])] | length')" = 1 ] ||
  fail "acceptance: requires no provenance by main, which tells each archive's output"
printf '%s\n' "$outputs" | while read -r component output task system; do
  [ "$(of "$timber" '.signers.forge.checks // [] | index($v) != null' "$task")" = true ] ||
    echo "release: forge: claims no verdict of $task"
  [ "$(of "$timber" '[.acceptance.require[]? | select(.kind == "verdict" and .check == $v and .signers == ["forge"])] | length' "$task")" = 1 ] ||
    echo "release: acceptance: requires no verdict of $task by forge"
done >"$scratch/signers"
said "$scratch/signers"

# The installation.
github='.installations.timber.github'
[ "$(of "$timber" "$github.channel // \"\"")" = beta ] ||
  fail "installations.timber.github: follows $(of "$timber" "$github.channel // \"no channel\""), where it follows beta"
[ "$(of "$timber" "$github.runs.ci // \"\"")" = github-actions ] ||
  fail "installations.timber.github: is applied by $(of "$timber" "$github.runs.ci // \"nothing\""), where GitHub Actions applies it"
[ "$(of "$timber" "$github.target.github_release.credential // \"\"")" = TIMBER_RELEASES ] ||
  fail "installations.timber.github: its GitHub release names no credential TIMBER_RELEASES"
printf '%s\n' "$outputs" | while read -r component output task system; do
  [ "$component" = timber ] || continue
  [ "$(of "$timber" "$github.target.github_release.assets // [] | index(\$v) != null" "$output")" = true ] ||
    echo "release: installations.timber.github: its GitHub release holds no $output"
done >"$scratch/installation"
said "$scratch/installation"
[ "$(of "$timber" '.installations.site.live.target.cloudflare_workers.credentials.CLOUDFLARE_API_TOKEN // ""')" = CLOUDFLARE_SITES ] ||
  fail "installations.site.live: its deploy names no credential CLOUDFLARE_SITES"

# The lines of the job $2 of the workflow $1, from `  <job>:` to the next
# job.
job() {
  awk -v job="  $2:" '
    $0 == job { on = 1; next }
    on && /^  [a-z][a-z0-9_-]*:$/ { exit }
    on { print }
  ' "$1"
}
# The jobs of the workflow $1.
jobs() {
  awk '
    /^jobs:$/ { on = 1; next }
    on && /^  [a-z][a-z0-9_-]*:$/ { sub(/^  /, ""); sub(/:$/, ""); print }
  ' "$1"
}
# The steps of the job lines $1, one line each, tab-separated: 1 where
# the step is among the repository's own steps, between sluice's
# `# sluice:` lines, else 0; then its uses, its id, its inputs checkout,
# registry and drive, its name, and the first line of its run, each
# empty where the step names none. Comments and quotes aside.
steps() {
  printf '%s\n' "$1" | awk '
    function value(line) {
      sub(/^ *[a-z_-]+: */, "", line)
      sub(/ +#.*$/, "", line)
      gsub(/^["'\'']|["'\'']$/, "", line)
      return line
    }
    function out() {
      if (open) printf "%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n", mine, uses, id, checkout, registry, drive, name, run
    }
    /# sluice: your own steps/ { own = 1 }
    /# sluice: end of your own steps/ { own = 0 }
    /^ *#/ { next }
    /^      - / {
      out()
      open = 1; mine = own; uses = ""; id = ""; checkout = ""; registry = ""
      drive = ""; name = ""; run = ""; with = 0; script = 0
      sub(/^      - /, "        ")
    }
    !open { next }
    script && /^          / && run == "" { run = $0; sub(/^ +/, "", run) }
    /^        [a-z_-]+:/ { with = ($0 ~ /^        with:/); script = 0 }
    /^        uses:/ { uses = value($0) }
    /^        id:/ { id = value($0) }
    /^        name:/ { name = value($0) }
    /^        run:/ {
      run = value($0)
      if (run ~ /^[|>][+-]?$/) { run = ""; script = 1 }
    }
    with && /^          checkout:/ { checkout = value($0) }
    with && /^          registry:/ { registry = value($0) }
    with && /^          drive:/ { drive = value($0) }
    END { out() }
  '
}

# The pool's run job: after sluice's action, the repository's own step
# pushes each build's cache entry by timber's action, from the checkout
# sluice's action names, the one the checks ran in.
run=$(steps "$(job "$pool" run)")
sluice_step=$(printf '%s\n' "$run" | awk -F '\t' '$2 ~ /^boomdrivedev\/sluice-action@./ { print; exit }')
sluice_id=$(printf '%s\n' "$sluice_step" | awk -F '\t' '{ print $3 }')
push=$(printf '%s\n' "$run" | awk -F '\t' '$1 == 1 && $2 ~ /^boomdrivedev\/timber-action\/push@./ { print; exit }')
checkout=$(printf '%s\n' "$push" | awk -F '\t' '{ print $4 }')
if [ -z "$sluice_step" ]; then
  fail "sluice.yml: the run job has no step of boomdrivedev/sluice-action, whose checkout the push takes"
elif [ -z "$sluice_id" ]; then
  fail "sluice.yml: the run job's step of boomdrivedev/sluice-action has no id, so no step takes its checkout"
fi
want="\${{ steps.${sluice_id:-<the sluice step>}.outputs.checkout }}"
if [ -z "$push" ]; then
  fail "sluice.yml: the run job's own steps run no boomdrivedev/timber-action/push"
elif [ -z "$checkout" ]; then
  fail "sluice.yml: the run job's push names no checkout, where it takes the sluice step's $want"
elif [ -n "$sluice_id" ] &&
  [ "$(printf '%s' "$checkout" | tr -d ' ')" != "$(printf '%s' "$want" | tr -d ' ')" ]; then
  fail "sluice.yml: the run job's push takes the checkout $checkout, where it takes the sluice step's $want"
fi

# timber.yml: its one job, timber, on a push of main and the cloud's
# dispatch.
if [ -f "$workflow" ]; then
  grep -Eq "^    branches: \[main(,|\])" "$workflow" ||
    fail "timber.yml: runs on no push of main, whose landings it publishes"
  for name in $(jobs "$workflow"); do
    [ "$name" = timber ] && continue
    fail "timber.yml: holds the job $name beside timber, where timber is its one job"
  done
  job=$(job "$workflow" timber)
  if [ -z "$job" ]; then
    fail "timber.yml: has no job timber"
  else
    # Its one step: timber's action, at a released tag or a full commit
    # hash, given the registry and the drive. Each other step is named
    # by its uses, else its name, else its run's first line.
    listed=$(steps "$job")
    action=$(printf '%s\n' "$listed" | awk -F '\t' '$2 ~ /^boomdrivedev\/timber-action@/ { print; exit }')
    printf '%s\n' "$listed" | awk -F '\t' '
      $0 == "" { next }
      $2 ~ /^boomdrivedev\/timber-action@/ && !action { action = 1; next }
      {
        if ($2 != "") step = "uses: " $2
        else if ($7 != "") step = "\"" $7 "\""
        else step = "run: " $8
        print "release: timber.yml: runs the step " step ", where timber'\''s action is its one step"
      }
    ' >"$scratch/steps"
    said "$scratch/steps"
    if [ -z "$action" ]; then
      fail "timber.yml: runs no step of boomdrivedev/timber-action, which publishes the landing and follows each version"
    else
      ref=$(printf '%s\n' "$action" | awk -F '\t' '{ sub(/^[^@]*@/, "", $2); print $2 }')
      printf '%s\n' "$ref" | grep -Eqx 'v[0-9]+(\.[0-9]+\.[0-9]+)?|[0-9a-f]{40}' ||
        fail "timber.yml: names boomdrivedev/timber-action at $ref, which is neither a released tag nor a full commit hash"
      [ -n "$(printf '%s\n' "$action" | awk -F '\t' '{ print $5 }')" ] ||
        fail "timber.yml: gives boomdrivedev/timber-action no registry"
      [ -n "$(printf '%s\n' "$action" | awk -F '\t' '{ print $6 }')" ] ||
        fail "timber.yml: gives boomdrivedev/timber-action no drive"
    fi
    # The job's variables: the store of the dispatch's installation, the
    # token that opens it and the GitHub release's credential, the job's
    # own token; and no input of the step's holds a credential.
    for line in \
      'SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}' \
      'OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}' \
      'TIMBER_RELEASES: ${{ github.token }}'; do
      printf '%s\n' "$job" | sed -n '/^    env:$/,/^    [a-z]/p' | grep -Fqx "      $line" ||
        fail "timber.yml: sets no $line in its job, by which an apply reads its credentials"
    done
    if printf '%s\n' "$job" | grep -q '^          credentials:'; then
      fail "timber.yml: gives boomdrivedev/timber-action credentials, where an apply reads each from its installation's store"
    fi
    # No line, comments aside, installs by hand: timber's action installs
    # timber and checks its digest, and the job installs no Nix.
    bare=$(printf '%s\n' "$job" | sed -e '/^ *#/d' -e 's/ #.*$//')
    for tool in curl sha256sum tar; do
      if printf '%s\n' "$bare" | grep -Eq "(^|[^A-Za-z0-9_.-])$tool([^A-Za-z0-9_.-]|\$)"; then
        fail "timber.yml: runs $tool, where timber's action installs timber and checks its digest"
      fi
    done
    printf '%s\n' "$bare" |
      grep -Eo 'install-nix-action|nix-installer|nix-quick-install|nixos\.org/nix/install|install\.determinate\.systems' |
      sort -u | while read -r nix; do
      echo "release: timber.yml: installs Nix by $nix, where the job installs no Nix"
    done >"$scratch/nix"
    said "$scratch/nix"
    printf '%s\n' "$job" | grep -q '^      id-token: write$' ||
      fail "timber.yml: is granted no id-token: write, the workflow identity it signs with"
    printf '%s\n' "$job" | grep -q '^      group: ' ||
      fail "timber.yml: runs in no concurrency group"
    printf '%s\n' "$job" | grep -q '^      cancel-in-progress: false$' ||
      fail "timber.yml: cancels a run in progress"
    if printf '%s\n' "$bare" | grep -Eq 'moon run|cargo |nix build|devenv shell'; then
      fail "timber.yml: runs a step of the build or of its tests"
    fi
  fi
fi

[ "$status" -ne 0 ] || echo "release: the workflows, timber and its site, their archives, the gates, the signers, timber.yml and the GitHub release are wired as the releases spec has them"
exit $status
