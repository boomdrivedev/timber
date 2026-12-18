## Why

A repository of the family runs three workflows: sluice's pool,
`sluice.yml` and `sluice-pr.yml`, and timber's one workflow, `timber.yml`
(`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`,
`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`).
timber's `.github/workflows/` holds five: `ci.yml` publishes each landing
and builds the flake, `keyless.yml` runs a check by hand, and `pages.yml`
builds and deploys the site by steps of its own. Each job goes to its
owner here, and the release check refuses any fourth file, so no later
change can put one back.

Design's rulings, 2026-12-18: `nix:build` joins the gate on the hosts;
`sluice.yml` and `sluice-pr.yml` stay exactly as they are, until sluice's
own chore lets deneb's host record a pool's run; `timber.yml` takes the
one line `registry`, which timber-action's current major requires, by
hand, and the policy names the fix build's commit, which `timber init
actions` writes by its full hash.

## What Changes

- **`timber.yml` publishes, follows and applies.** `timber init actions`
  writes it from the policy, and the policy's new `[workflow] action`
  names timber-action's commit `ac1f566`, the fix build `timber-2cbefac`,
  while timber's release is stuck
  (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).
  The step takes `registry: ${{ vars.TIMBER_REGISTRY }}` by hand. The
  signer `main` is `timber.yml`'s identity on `main`.
- **`ci.yml` is deleted.** Its `publish` is `timber.yml`'s. Its `build`
  is `nix:build`, which main's gate requires on `macos-arm64`, so deneb
  builds the flake.
- **`keyless.yml` is deleted.** `cli:keyless` runs by hand in a job that
  holds an identity token. No workflow of timber's runs it.
- **The site is a component.** `site` declares `site.tar.gz`, made by
  `site:release`, which main's gate requires on the pool's `linux-x64`.
  Its installation `live` follows `beta` and is applied in `timber.yml`
  through timber's new `cloudflare_workers` definition, to the Worker
  `timber-site` with the custom domain `timber.dev`
  (`a-site-is-a-component-that-timber-publishes-and-applies@745e48ce99fd`,
  `boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`,
  `timber-ships-an-adapter-for-each-place-a-site-is-served@a68585b3d739`).
  `pages.yml` is deleted in the same commit. `.prototools` pins bun.
- **`root:release` refuses a fourth workflow.** It fails naming each file
  in `.github/workflows/` but `sluice.yml`, `sluice-pr.yml` and
  `timber.yml`, and each of the three that is missing. It reads
  `timber.yml`'s job as it read `ci.yml`'s `publish`.

## Capabilities

### New Capabilities

- `cloudflare-workers-adapter`: timber's own `cloudflare_workers`
  definition, which deploys a site's archive to a Worker with static
  files.

### Modified Capabilities

- `releases`: the three workflows; `timber.yml`'s job; the site's
  component, its gate and its acceptance; `nix:build` in main's gate.
- `actions-workflow`: the step names the commit the policy names.
- `policy-file`: `[workflow] action`.
- `seam-contracts`, `seam-fakes`: the policy answers the commit of
  timber's action it names.
- `host-bindings`: timber's own `cloudflare_workers` is bound beside the
  other shipped definitions.
- `site`: deployed by timber's apply to its Worker, not by GitHub Pages.
- `scaffold`: no CI workflow; the gate builds the flake.
- `versioning`: no `ci.yml`.
- `tools-layer`: no workflow runs the keyless check.

## Out of scope

- `sluice.yml` and `sluice-pr.yml`, which stay as they are. sluice's own
  chore writes them again, and the App key and the `sluice` sets of
  secrets go then.
- The channel that the installation `github` follows: the chore
  `timbers-github-release-follows-beta` moves it.
- The site's preview installation, which needs staging's preview key and
  an `alpha/*` pattern, and a read of what a Worker runs.
- A Linux build of the flake, which comes back with timber's `nix_cache`
  installation.
- `[place]`, which deneb's sluice 0.133.0 refuses.

## Impact

- `.github/workflows/`: `timber.yml` added; `ci.yml`, `keyless.yml` and
  `pages.yml` deleted.
- `.config/timber.toml`, `.config/sluice.toml`, `.prototools`.
- `crates/timber-seams`, `crates/timber-fakes`, `crates/timber-core`
  (`actions.rs`), `crates/timber` (the policy file profile, the shipped
  definitions).
- `site/`: `wrangler.jsonc`, `package.json`, `bun.lock`, `moon.yml`,
  `check-toolchain.sh`.
- `check-release.sh`, `check-release-cases.sh`, `check-versions.sh`,
  `check-versions-cases.sh`, `CLAUDE.md`, `README.md`, `site/README.md`.
