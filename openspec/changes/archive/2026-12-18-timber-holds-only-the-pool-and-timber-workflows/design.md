## Context

timber's `.github/workflows/` holds five workflows. Each job, and where
it goes:

| workflow | job | goes to |
|---|---|---|
| `ci.yml` | `landing`, `publish` | `timber.yml`'s one job, whose step reads the push |
| `ci.yml` | `build` | `nix:build` in main's gate, on deneb |
| `keyless.yml` | `keyless` | none: `cli:keyless` runs by hand in a job of its runner's own |
| `pages.yml` | `build`, `deploy` | the component `site`: `site:release` in main's gate, the installation `live` applied in `timber.yml` |
| `sluice.yml`, `sluice-pr.yml` | every job | stays as it is |

The person's choices behind it: one workflow of timber's for every merge
and each deploy (2026-12-16), a site as a component that timber's
publish and apply take (2026-12-16), each of Boomdrive's sites on a
Worker of its own (2026-12-16), and the pool's run handing its result to
the sign job as a GitHub artifact, as sluice builds it today. Design's
rulings of 2026-12-18 settle the rest, as the proposal says.

## Goals / Non-Goals

**Goals:** `.github/workflows/` holds exactly `sluice.yml`,
`sluice-pr.yml` and `timber.yml`; `root:release` fails on any other
file there; each job of the deleted workflows runs where its owner runs
it.

**Non-Goals:** a change to `sluice.yml` or `sluice-pr.yml`; the channel
of the installation `github`; the site's preview; a read of what a
Worker runs; `[place]`; a Linux build of the flake; component setups in
timber's publish.

## Decisions

### 1. Three workflows, and the release check refuses a fourth

`root:release` lists `.github/workflows/` and fails, one line each,
naming every file that is not `sluice.yml`, `sluice-pr.yml` or
`timber.yml`, and each of the three that is missing. Its line for a
fourth file reads `release: .github/workflows/<file>: is no workflow of
the pool's or timber's, and the repository keeps sluice.yml,
sluice-pr.yml and timber.yml alone`.

### 2. `timber.yml` is `timber init actions`'s, at the fix build's commit, with `registry`

`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`,
point 5: the policy names the action's commit for each workflow that a
stuck release stops, and the tool's setup command writes it by its full
hash. timber's policy names it in a table of its own:

```toml
[workflow]
action = "ac1f56638787cfcb935fb41984584ae95ca201f5"
```

`[workflow] action` is the commit of `boomdrivedev/timber-action` that
`.github/workflows/timber.yml` names in place of `v1`, by its full
40-hex hash. The policy seam answers it at a landed revision, none where
the file names no `[workflow]`; a value of another form, or another key
of `[workflow]`, is unreadable naming it. `timber init actions` writes
`uses: boomdrivedev/timber-action@<action>` where the policy names one,
and `@v1` where it names none, and the header says which. The same
policy still writes the same bytes. A timber before this change passes
over the table: the policy file names no table it refuses at its top.

The step at `ac1f566` installs the fix build `timber-2cbefac`, checked by
digest, and requires the input `registry`. `timber init actions` writes
none (`timber-binds-the-registry-of-the-checkouts-drive`), and no timber
learns its registry from the cloud yet. Design's ruling adds the one line
`registry: ${{ vars.TIMBER_REGISTRY }}` to the file by hand, as
timber-action's and sluice-action's own `timber.yml` hold it; it goes
when the registry at sign-in lands. `timber init actions` without
`--force` names that line as the one that differs.

The file is written from this change's policy as the landed head will
hold it: `timber init actions --branch main` in a scratch clone whose
host binds `[landing] branch = {}`.

### 3. `timber.yml`'s job publishes; the signer `main` is its identity

The job's step reads the event: a push of `main` publishes the merged
commit and follows each version the publish names; the cloud's dispatch
applies an installation or follows an `after` channel. `ci.yml`'s
`landing` job, which read the `Sluice-Tested` trailer, has no place: the
action publishes a push that a landing made and refuses another. The
signer `main` becomes
`https://github.com/boomdrivedev/timber/.github/workflows/timber.yml@refs/heads/main`,
as timber-action's and sluice-action's policies name theirs.

`root:release` reads `timber.yml`'s job `timber` as it read `ci.yml`'s
`publish`: one step, timber's action at a released tag or a full commit
hash, with `drive` and `registry`; `id-token: write`;
`cancel-in-progress: false`; a push of `main` among its triggers; no
`curl`, `sha256sum`, `tar` or Nix; no step of a build or a test.

### 4. `nix:build` joins main's gate on deneb

`ci.yml`'s `build` built `.#default` on Linux and macOS. Design ruled
that the gate builds it on the hosts. `[branches.main] required` names
`nix:build`; main's systems are `macos-arm64`, which deneb's signer claims
and the pool has no runner for, so deneb builds the flake. `[place]`
would say `"nix:build" = ["hosts"]`, and deneb's host runs sluice 0.133.0,
whose policy reader refuses a table it does not know, `[place]` among
them; the check's system holds it on the hosts until deneb's sluice
reads `[place]`. The Linux build returns with timber's `nix_cache`
installation of its own flake. `root:release` fails where main requires
no `nix:build`, or names it a system that the pool has a runner for.
`root:versions` no longer reads a CI job.

### 5. `keyless.yml` goes, and no workflow runs `cli:keyless`

`cli:keyless` needs a job's identity token, which the pool's checks job
does not hold. A workflow of its own breaks the three-workflow rule, and
it runs no family tool by its action. So it runs by hand in a GitHub
Actions job that holds `id-token: write`, of the runner's own, and no
workflow of timber's runs it. No gate ran it before, and none runs it
now.

### 6. The site is the component `site`, built in main's gate

```toml
[[component]]
name = "site"
outputs = ["site.tar.gz"]
paths = ["site/**", ".moon/**", ".prototools"]
prefix = "site-v"
projections = { "site.tar.gz" = "file" }

[build.outputs."site.tar.gz"]
task = "site:release"
```

`site:release` depends on `site:build` and packs `dist/` into
`site.tar.gz`, the files at the archive's root. timber's policy reads no
component's `setup` yet, so the publish cannot build the archive in the
timber job. Main's gate requires `site:release` on `linux-x64`, which
only the pool has a runner for; the pool's run job pushes its cache
entry, and the publish takes it and builds nothing
(`a-publish-with-verdicts-asks-the-build-seam-for-nothing`,
`a-publish-runs-no-build-tool`). `[acceptance]` asks a verdict of
`site:release` by `forge`, and `forge` claims it.

The pool is set up by proto, so `.prototools` pins bun, `1.4.4`, the
release devenv.nix carries; `site:toolchain` holds the shell's bun to
that pin, where it read `pages.yml`'s. `site:build` runs `bun --bun run
build`, so Astro runs under the pinned bun on the pool as on a host,
where the runner's Node.js would otherwise take it.

### 7. The installation `live`, through `cloudflare_workers`

```toml
[installations.site.live]
channel = "beta"
runs = { ci = "github-actions" }
setup = "proto"

[installations.site.live.target.cloudflare_workers]
folder = "site"
credentials = { CLOUDFLARE_API_TOKEN = "cloudflare-sites" }
```

`site/wrangler.jsonc` names the Worker `timber-site`, its compatibility
date, its custom domain `timber.dev` and the 404 page. The credential
`cloudflare-sites` is a token that deploys Workers in production's
Cloudflare account alone; wrangler takes the account from it.

### 8. `cloudflare_workers` deploys the archive and reads nothing

timber ships `cloudflare_workers`, a definition with no code:

- `at_revision = true`, `folder = "{{folder}}"`, credentials by value.
- Its apply runs `bun install --frozen-lockfile`, so wrangler is the
  site's lockfile's; `mkdir {{scratch}}/site`; `tar -xzf
  {{files}}/{{archive}} -C {{scratch}}/site`; and `bun x --bun wrangler
  deploy --assets {{scratch}}/site --tag {{version}} --message
  {{index}}`.
- Settings: `folder`, default `.`; `archive`, default
  `{{component}}.tar.gz`.
- It drops the host's `CLOUDFLARE_*`, `CF_*` and `WRANGLER_*`, and sets
  `XDG_CONFIG_HOME` to `{{scratch}}/config` and `WRANGLER_SEND_METRICS`
  to `false`.

It names no `read`. wrangler keeps the index as the deployed version's
message, which `wrangler deployments status` does not show: its answer
names the version by its id, and a read's runs cannot hand one run's
answer to the next. So current and report answer that the adapter reads
nothing of what runs, as `nix_cache` does, and each dispatch applies.
A read, the `preview` setting and the removal of a closed channel's
Worker come in a later change.

### 9. The words

`CLAUDE.md`'s layers and site section, `README.md`, `site/README.md`,
`site/moon.yml`, `site/astro.config.mjs` and `devenv.nix` name
`timber.yml`, the gate and the Worker where they named `ci.yml` or
`pages.yml`.

## Risks / Trade-offs

- [The site's first apply] `cloudflare_workers` ships in this landing's
  version; the action's fix build `timber-2cbefac` lacks it, so the site
  deploys once timber-action installs a timber of this version or later.
  Until then GitHub Pages serves the last site it deployed.
- [The person's acts] The token `cloudflare-sites` and the site's DNS
  are the person's: the apex's GitHub Pages records leave the zone so the
  Worker can take `timber.dev`.
- [A gate that reads main's policy] Where main's gate for this landing
  reads the policy main holds before it, it runs no `site:release`, and
  the publish refuses the site's first version alone; the next landing
  that touches the site publishes it.
- [Versions under `ci.yml`] The versions that `ci.yml`'s job published
  carry its provenance; the signer `main` is now `timber.yml`'s identity.
