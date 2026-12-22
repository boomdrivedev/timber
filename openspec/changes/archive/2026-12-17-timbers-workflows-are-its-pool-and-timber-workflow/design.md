## Context

timber's `.github/workflows/` holds five workflows. Each job, what it
does, and its owner:

| workflow | job | what it does | owner, and where it goes |
|---|---|---|---|
| `ci.yml` | `landing` | reads the landing's `Sluice-Tested` trailer for `publish` | `timber.yml`: stays until it can publish |
| `ci.yml` | `build` | builds `.#default` with Nix on Linux and macOS, and holds `--version` to the commit | timber's `nix_cache` installation of its flake: stays, and runs `nix:build` |
| `ci.yml` | `fast` | runs `#check-fast` in devenv under Nix | by hand: deleted |
| `ci.yml` | `conventional` | runs convco since the newest `v*` tag under Nix | the gate: `root:commits` |
| `ci.yml` | `publish` | installs the fix build `timber-8425f0c` by curl, publishes and follows | `timber.yml`: stays until it can publish |
| `keyless.yml` | `keyless` | runs `cli:keyless` with the job's ID token, by hand | none yet: stays, with proto in place of Nix |
| `pages.yml` | `build`, `deploy` | builds `site/` with bun, deploys it to GitHub Pages | a site component through `cloudflare_workers`: stays |
| `sluice.yml` | `run`, `sign`, `sign-head` | sluice's pool and its signatures | sluice: stays until sluice's next release |
| `sluice-pr.yml` | `checks` | a pull request's head on each system | sluice: stays |

The planner's answer, with design's rulings, 2026-12-17, decides each
row. Its words for the fast job: "The gate is #check-static on every
branch, and check-fast, check-tools and check-e2e are run by hand by
agents and people, under the person's 2026-12-03 ruling. A post-merge
run that nobody acts on has no place in the three workflows."

## Goals / Non-Goals

**Goals:** each job whose owner can take it moves; each check that a
kept job runs is a moon task; no job installs Nix but the one that
builds the flake.

**Non-Goals:** `timber.yml`; a timber release that is not stuck; the
policy key for a fix build's action commit; timber's `nix_cache`
installation; the site's component and `cloudflare_workers`; sluice's
next release; a change to the layers a gate requires.

## Decisions

### 1. `root:commits` runs the hook's convco in the gate

`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`
gives the commit check to a task tagged `check-static` that runs the
commit hook's checker with the hook's version, configuration and flags.
The hook runs devenv's convco 0.6.3 as
`convco check --from-stdin --config .versionrc` on one message. The
task runs the same convco from the shell's path as
`convco check --config .versionrc` over the range from the newest `v*`
tag by version, or the whole history where there is none: the whole
history passes today, 2300 commits. Its inputs are the tree's files,
the file group `tree` that `root:format` reads too, so every candidate
runs it. Its cache is off, since what it reads is the history.

### 2. `nix:build` holds the binary, and the build job runs it

The version check moves out of the job into `nix:build`, under the tag
`check-flake`, which no gate requires. The build job keeps Nix, since it
builds the flake's packages, and runs the task in the devenv shell for
the pinned moon, as the fast job entered it. Each action is named by the
full hash of a commit, its version in a comment: `actions/checkout`
v5.0.0, `cachix/install-nix-action` v31 and `cachix/cachix-action` v16.
`publish`'s checkout takes the same hash.

Not taken: `nix:build` in main's gate on deneb. The planner kept the
job until its owner takes it.

### 3. `keyless.yml` takes proto's tools

`rustup toolchain install` installs `rust-toolchain.toml`'s Rust with
its profile, components and targets, so cargo is there before proto
runs. `moonrepo/setup-toolchain` v0.6.5, by its full hash, with
`auto-install: true`, installs proto and `.prototools`' tools, moon
2.6.1 among them, as a pool set up by proto takes them. The runner's
image gives git, a C compiler, CMake and libclang for the crates' C
code, as it gives the pool's archive builds. The job names no tool's
version of its own. It departs from
`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`,
which refuses a job that runs a check by steps of its own: the check
needs GitHub's identity token, which the pool's checks job does not
hold, so no family tool's action runs it.

### 4. `root:release` reads the publish job as the fix build runs it

`root:release` looked for `-- publish "$GITHUB_SHA"` and
`-- follow "$version"`, the words of the step that ran timber by
`nix run`. The fix build's step runs `timber publish` and
`timber follow`, so the check failed on main's head. It now takes
either form. Its case of a job given the identity gives it to `build`,
since `fast` is gone.

## Risks / Trade-offs

- [Tests run nowhere on their own] → `#check-fast` runs only when an
  agent or a person runs it, as the person ruled.
- [`keyless.yml` is unproved until a person dispatches it] → Its tools
  are the pool's, which build timber on the same runners.
