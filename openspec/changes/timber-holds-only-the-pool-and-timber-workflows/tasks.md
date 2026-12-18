# Tasks

One agent works these in order, after reading this change's proposal,
design and specs. Every cargo and moon command runs from the place's
root inside `devenv shell`.

## 1. The policy names the action's commit

- [ ] 1.1 Add `Policy::workflow_action` to `timber-seams`, the commit of
  timber's action a landed revision's policy names, and `ActionCommit`,
  40 lowercase hex digits. The fake answers what it is given, none by
  default (design decision 2).
- [ ] 1.2 The policy file profile reads `[workflow] action`, unreadable
  naming `[workflow]` where the table, a key or the hash breaks its form.
  Cases in `tests.rs` and `wrong/`. Check: `moon run cli:test`.
- [ ] 1.3 `timber_core::actions` writes `boomdrivedev/timber-action@<action>`
  where the policy names one, with a header line that says so, and `@v1`
  otherwise. Cases in `tests/core/actions.rs`. Check:
  `moon run core:test cli:test`.

## 2. timber ships cloudflare_workers

- [ ] 2.1 `crates/timber/src/profiles/target/adapter/cloudflare_workers.toml`
  and `.rs`, bound in `shipped()` (design decision 8), with the tests of
  the `cloudflare-workers-adapter` spec over stand-ins of `bun` and
  `tar`. Check: `moon run cli:test`.

## 3. The site is a component

- [ ] 3.1 `.prototools` pins bun 1.4.4; `site:toolchain` reads that pin;
  `site:build` runs `bun --bun run build`; `site:release` packs `dist/`
  into `site.tar.gz`. Check: `moon run site:toolchain site:release`.
- [ ] 3.2 `site/wrangler.jsonc`, and wrangler in `site/package.json` and
  `bun.lock`.
- [ ] 3.3 `.config/timber.toml`: the component `site`, its output's
  task, `forge`'s check and the acceptance's verdict of `site:release`,
  the installation `live`, and `[workflow] action`. `.config/sluice.toml`:
  main requires `site:release` on `linux-x64`. Delete `pages.yml` in the
  same commit. `root:release` and its cases read both components.
  Check: `moon run root:release root:release-cases cli:test`.

## 4. The workflows

- [ ] 4.1 Write `timber.yml` with `timber init actions --branch main` in a
  scratch clone whose host binds `[landing] branch = {}`, and add
  `registry: ${{ vars.TIMBER_REGISTRY }}` to its step (design decision 2).
- [ ] 4.2 Delete `ci.yml` and `keyless.yml`. The signer `main` is
  `timber.yml`'s identity. Main's gate requires `nix:build`.
- [ ] 4.3 `root:release` refuses a fourth workflow and reads `timber.yml`'s
  job; `root:versions` reads no CI job; their cases follow. Check:
  `moon run root:release root:release-cases root:versions root:versions-cases root:lint-actionlint`.

## 5. The words

- [ ] 5.1 `CLAUDE.md`, `README.md`, `site/README.md`, `site/moon.yml`,
  `site/astro.config.mjs`, `devenv.nix` and the keyless tests' comments
  name the three workflows, the gate's flake build and the Worker.

## 6. The gate

- [ ] 6.1 `openspec validate timber-holds-only-the-pool-and-timber-workflows --strict`.
- [ ] 6.2 `moon run ':#check-static'` and the touched projects' fast
  tasks: `seams:test`, `fakes:test`, `core:test`, `cli:test`,
  `site:test`, `site:toolchain`, `root:release`, `root:release-cases`,
  `root:versions`, `root:versions-cases`, `root:specs`, `root:changes`.
