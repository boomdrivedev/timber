# Verify

The verify stage's report on `change/timbers-github-release-follows-its-stable`
at `20a02bc3`, cut from `bolt/timber-is-released-by-its-own-publish`. The
work holds: the checks pass, every task is done, the change is valid
under `--strict`, and each requirement and scenario of its three specs
is met by the tree or by the check that the scenario names.

## The checks

`sluice exec bolt/timber-is-released-by-its-own-publish`, run once on the
branch as it stands, ran the checks that the worktree's changes affect
since `859ba1d` and exited 0: `passed: 20 tasks`, recorded under their
keys for `20a02bc`. The 20 are the tree's `check-static` tasks:
`root:format`, `root:lint-shellcheck`, `root:lint-actionlint`,
`root:lint-biome`, `root:lint-cargo-deny`, `nix:lint`, `nix:typecheck`,
`typecheck` and `lint` of `seams`, `core`, `verify`, `fakes`,
`conformance` and `cli`, and `cli:schema-generated`.

The checks that the specs' scenarios name, each run once by
`devenv shell -- moon run`, passed:

| check | its words |
|---|---|
| `root:release` | release: timber, its archives, the gates, the signers, the publish and the GitHub release are wired as the releases spec has them |
| `root:release-cases` | release-cases: every case holds |
| `root:versions` | versions: no file of the tree carries timber's version, and nothing of it makes a version, a tag or a release |
| `root:versions-cases` | versions-cases: each of 15 cases holds |
| `root:targets` | check-targets: 18 tasks build a binary, each in a target folder of its own |
| `root:targets-cases` | check-targets-cases: 12 cases hold |
| `root:toolchain` | rust 1.99.1 has the targets wasm32-unknown-unknown, x86_64-unknown-linux-musl and aarch64-unknown-linux-musl |
| `cli:test-files -- --lib timbers_own_policy_reads` | 1 passed, 0 failed |

`devenv shell -- sh crates/timber/dist.sh x86_64-linux` on deneb exited
1 with "the archive for x86_64-linux is built on x86_64-linux alone, and
this host is aarch64-darwin; it packed nothing", and made no
`crates/timber/dist/`.

## OpenSpec

- `openspec instructions apply --change timbers-github-release-follows-its-stable --json`:
  `state: all_done`, each of the 12 tasks done.
- `openspec validate timbers-github-release-follows-its-stable --strict`:
  "Change 'timbers-github-release-follows-its-stable' is valid".

## The specs against the work

### releases

| requirement | scenario | met by |
|---|---|---|
| timber is one component of timber's policy | The tree as it lands | `root:release` passes over `.config/timber.toml` and `cli`'s tasks |
| | timber reads its own policy | `timbers_own_policy_reads` passes |
| | A task that moon lacks | `root:release-cases`, its case "a task moon lacks" |
| | An input outside the component | `root:release-cases` |
| | The given bump of the major version | `root:release-cases` |
| Each Linux archive is built on its own system | Another system | `dist.sh x86_64-linux` on deneb, above |
| | A Linux archive | `dist.sh` builds `--release --locked` for the musl target, checks `timber revision ` and that `readelf -l` finds no `INTERP`, and packs `timber` alone; it runs to its end only on the pool's Linux runners, whose live trial is design.md's Migration Plan |
| Main's gate requires the archives, built on the pool | The policy | `root:release` passes over `.config/sluice.toml` |
| | A dist task deneb could take | `root:release-cases` |
| | A bolt's gate that builds the archives | `root:release-cases` |
| The pool's run job pushes each archive's cache entry | The run job's own steps | `root:release` passes; `sluice.yml`'s run job runs `push --left --json` in `$SLUICE_CHECKOUT` between its two `# sluice:` lines, at `v0.16.1` |
| | Two timbers | `root:release-cases` |
| A version is accepted on the pool's verdicts of the archives | The acceptance | `root:release` passes |
| | Another workflow as the verdicts' signer | `root:release-cases` |
| Main's publish job publishes and follows each landing | The workflow | `root:release` passes; `publish` needs `landing`, is the one job with `id-token: write`, in the group `timber-publish` with `cancel-in-progress: false` |
| | A test job given the identity | `root:release-cases` |
| timber's GitHub release follows stable | The installation | `root:release` passes; `timbers_own_policy_reads` holds the installation |
| | A release that follows beta | `root:release-cases` |
| | An archive left off the release | `root:release-cases` |

### the-gate

| requirement | scenario | met by |
|---|---|---|
| Each task that builds a binary builds it in its own folder | The tree as it is | `root:targets` passes; `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` build in `target/dist-x86_64-linux` and `target/dist-aarch64-linux` |
| | Two tasks build the timber binary in one folder; A script that a task runs builds the binary in a subshell | `root:targets-cases`: 12 cases hold |
| A bolt's gate requires check-static alone, and main's adds the archives | timber's policy | `bolt/*` requires `#check-static` alone; `main` requires `#check-static`, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` alone |
| | The static checks | the 20 tasks that `sluice exec` ran are the scenario's list; the dist tasks are tagged `check-binary` alone |
| | The flake's evaluation builds nothing | `nix:typecheck` unchanged, and passed under `sluice exec` |

### versioning

| requirement | scenario | met by |
|---|---|---|
| timber makes no version, tag or release of its own | The workflows and git-cliff's file as they land | `root:versions` passes |
| | A workflow that tags, and a changelog for git-cliff to write | `root:versions-cases`, 15 cases hold |
| | The publish job tags through timber alone | `root:versions` passes over `ci.yml` with its `publish` job |

## The claim and the commits

`boom show timbers-main-gate-builds-its-linux-archives-and-ci-publishes-each-landing`
gives a newest version, `525bcbd9e246`, proposed and amending
`7a33fb6df390`, that names what groups 1 to 5 built and the one departure
from design.md: the policy file among `cli:typecheck`'s and `cli:lint`'s
inputs, since `include_str!` compiles it in. It waits on the person's
acceptance in Boom.

Each of the branch's 13 commits carries a `Signed-off-by:` line.

## What waits outside the repository

Before the bolt lands on `main`, ops registers `boomdrivedev/timber` with
its drive, sets the repository's variables `TIMBER_DRIVE` and
`TIMBER_REGISTRY`, sets the GitHub App's settings that `sluice init
actions` names, and runs sluice's pool live (design.md, Migration Plan).
The archives are first built to their end on that pool.
