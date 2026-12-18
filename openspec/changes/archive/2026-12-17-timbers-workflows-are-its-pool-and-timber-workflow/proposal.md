## Why

The family's workflows come down to two tools' own: `timber.yml`, whose
one job runs timber's action at every merge and each deploy, and
sluice's `sluice.yml` and `sluice-pr.yml`
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`sluice-runs-in-a-workflow-by-its-own-action`). No job installs a family
tool or Nix of its own, and no job runs a check by steps of its own
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`,
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`,
`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).
Each job of timber's other workflows goes to its owner, and a job whose
owner cannot take it yet stays.

The planner, with design's rulings, 2026-12-17: the publish stays in
`ci.yml`; "Delete the fast job"; "Keep the build job: Nix is allowed
because it builds the flake. Name its actions by full hash, and move the
version check into a moon task"; `pages.yml` stays; "conventional
becomes a check-static task"; "keyless.yml keeps its job, with proto in
place of Nix".

## What Changes

- **The commit check is a task.** `root:commits`, tagged
  `check-static`, runs the commit hook's convco with `.versionrc` over
  each commit since the newest `v*` tag. `ci.yml`'s `conventional` job
  is deleted.
- **The fast job is deleted.** Agents and people run `#check-fast` by
  hand, under the person's ruling of 2026-12-03.
- **The flake's build runs a task.** `nix:build`, tagged `check-flake`,
  builds the flake's `default` package and holds `timber --version` to
  the commit. `ci.yml`'s `build` job runs it in the devenv shell, with
  each action named by a full commit hash.
- **`keyless.yml` installs no Nix.** rustup installs
  `rust-toolchain.toml`'s Rust, and proto installs `.prototools`' moon
  and Rust; then the job runs `cli:keyless`.
- **`root:release` reads the publish job as it runs.** It finds
  `timber publish` and `timber follow`, which the fix build's step runs,
  and its case of a job given the identity names `build`.
- `root:versions` reads `root:commits` and `nix:build`, and CI's build
  job's `moon run nix:build`. `CLAUDE.md`'s layers name the commit
  check and `check-flake`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `scaffold`: CI builds the flake by `nix:build` and runs no layer of
  checks.
- `versioning`: `nix:build` holds the binary to the commit it built;
  `root:commits` checks the commits since the newest tag.
- `releases`: the case of a job given the identity names `build`.
- `tools-layer`: the keyless job installs no Nix.

## Out of scope, and what each waits on

- **`timber.yml`, and `ci.yml`'s `landing` and `publish`.** timber-action's
  v1 installs timber 0.18.0, a stuck release. The publish moves once a
  commit of timber-action names the fix build, and timber's policy names
  that commit while the release is stuck, so that `timber init actions`
  writes it
  (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`,
  points 5 and 7).
- **`ci.yml`'s `build`.** Its owner is timber's `nix_cache` installation
  of its own flake, once the `nix_cache` target is an adapter definition
  and timber's policy names that installation.
- **`pages.yml`.** Its owner is a site component deployed through
  `cloudflare_workers`
  (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`).
  timber ships no `cloudflare_workers` definition.
- **`sluice.yml` and `sluice-pr.yml`.** They stay until sluice's next
  release writes them again.
- **`keyless.yml`.** It needs GitHub's identity token, which the pool's
  checks job does not hold.

## Impact

- `.github/workflows/ci.yml`, `.github/workflows/keyless.yml`.
- `moon.yml` (`root:commits`, and the file group `tree` that it and
  `root:format` read), `nix/moon.yml` (`nix:build`).
- `check-release.sh`, `check-release-cases.sh`, `check-versions.sh`,
  `check-versions-cases.sh`.
- `CLAUDE.md`.
