# Verify: timbers-site-serves-at-timber-dev-and-links-to-its-pricing

Verified on 2026-12-07 against
`change/timbers-site-serves-at-timber-dev-and-links-to-its-pricing` at
`c5d3a4cd`. This branch was cut from `bolt/timbers-site-serves-at-timber-dev`
at `af8d57b0` (#3). The whole checks fail: `check-fast` fails on
`root:compile-server`. Every task is done, the change is valid under
`--strict`, and the work meets each scenario of its spec. The change is not
archived. It goes back to its code stage.

## The whole checks

Each layer ran once, as CLAUDE.md names it, inside `devenv shell`.

| layer | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run ':#check-static'` | passes, exit 0: 16 tasks |
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | **fails**, exit 1: `root:compile-server` |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0: `cli:tools`, 202 passed, 0 failed |

`check-fast` failed with these words:

```
root:compile-server | check-compile-server: a session's shell sets RUSTC_WRAPPER to /nix/store/6yl7z7656y4bnpsvpsm3pbsca5dlsbjk-boomdrive-sccache-places, and the host's compile server declares /nix/store/p30yvdhbsc0gcjsanh268r5imgc2y12x-sccache-0.15.0/bin/sccache

  × Task root:compile-server failed to run.
  ╰─▶ Process sh failed: exit code 1
```

moon stopped the layer at that failure. Before the stop, these tasks
finished: `conformance:typecheck`, `core:lint`, `nix:lint`,
`plugin-claude-code:hooks`, `plugin-herdr:manifest`,
`plugin-herdr:test-dash`, `plugin-herdr:test-sh`, `root:changes`,
`root:changes-cases`, `seams:lint`, `site:install` and `site:toolchain`.
The other tasks of the layer did not run, the crates' tests,
`site:build` and `site:test` among them.

This change does not cause the failure. The check reads the shell it runs
in and the host's settings. This branch's `check-compile-server.sh`
accepts only the queue's compile server, which is the `[[caches]]` entry of
the host's sluice settings. A place's shell has the places' server,
`boomdrive-sccache-places`, which the Boomdrive set's login lines give it.
main's fix `af67d17e`, "fix(root): the compile-server check accepts the
places' server in a session", makes the check accept that server. main has
the fix at `4674af74`. The bolt, at `af8d57b0`, does not have it, so this
branch does not have it. The branch makes no change to
`check-compile-server.sh`.

## OpenSpec

- `openspec instructions apply --change timbers-site-serves-at-timber-dev-and-links-to-its-pricing --json`:
  `state: all_done`, 12 of 12 tasks done.
- `openspec validate timbers-site-serves-at-timber-dev-and-links-to-its-pricing --strict`:
  "Change 'timbers-site-serves-at-timber-dev-and-links-to-its-pricing' is
  valid", exit 0.
- `root:changes` passed in `check-fast` before the stop.
- `openspec/specs/` at `c5d3a4cd` is the same as main's at `4674af74`. The
  delta adds the new capability `site`.

## The work against the spec

The whole layer stopped before `site:build` and `site:test`. To check the
spec's scenarios, `devenv shell -- moon run site:test` ran once on its own,
with its dependency `site:build`. It passed with exit 0. The build said
"All internal links are valid", and `bun test scripts/` gave 20 pass and
0 fail.

### The site is served at the root of timber.dev

- *Every page at the root*: met. `site/astro.config.mjs` sets
  `site: "https://timber.dev"` and sets no `base`. `the built site › is at
  the root of timber.dev` passes on every page of `dist/`. That test reads
  each canonical link, each `href` and `src` under `/timber/`, and the old
  address. `git grep` finds no `/timber/` link under `site/src`.
- *Every internal link names a page*: met. `site:build` ends with no
  error, and `starlight-links-validator` finds every internal link valid.

### The custom domain is a setting of the Pages site

- *No CNAME*: met. `the built site › holds a start page and no CNAME`
  passes. No file sets the domain. The comment in `pages.yml` says that the
  person sets the custom domain and HTTPS, that GitHub keeps them, and that
  the workflow publishes to whichever domain the settings hold.

### Every page links to the cloud's pricing and sign-up

- *Every page's header*: met. `site/src/components/SocialIcons.astro`
  draws `Pricing`, then `Sign up`, then Starlight's own `SocialIcons`.
  `astro.config.mjs` names it under `components`. `the built site › links
  Pricing and Sign up in every header` passes.
- *The start page's hero*: met. `Hero.astro` draws both links after the
  page's own actions, each with variant `minimal` and the external icon.
  `the built site › links Pricing and Sign up in the start page's hero`
  passes.
- Only `site/src/app.ts` names the two addresses in the site's source. The
  test file writes the addresses out, so a wrong address in `app.ts` makes
  the tests fail.

### The site holds no price, plan or limit

- *The built pages hold no amount of money*: met. `the built site › holds
  no amount of money` passes.
- *A page that holds a price*: met. `faults › an amount of money in a page's
  words is a price` gives `pricing/index.html: an amount of money, $9`.
- *An amount in a page's code*: met. `faults › an amount only inside code is
  no price` passes for `$9` in `code`, `pre`, `script` and `style`.

### The site's check is a task of its own

- *The task and its layer*: met. `moon task site:test --json` gives
  `bun test scripts/`, deps `site:build`, and tags `check-fast` only. Its
  inputs are `@group(build)` (which is `site:build`'s input),
  `scripts/pages.mjs` and `scripts/pages.test.mjs`.

### The tasks' own checks

- 2.4: `git grep -n -E 'boomdrivedev\.github\.io/timber|localhost:4321/timber' -- ':!openspec'`
  prints nothing.
- 3.3: `grep -c -E 'src/app\.ts|SocialIcons\.astro' site/README.md`
  prints 2.
- 4.1: `boom show nothing-commercial` gives `067e2af79d02`, which amends
  `80a056165cac`. Its list of what does not break the rule includes a
  product's site that links to its pricing and sign-up on the app's
  address. The person has accepted it (entry 3517), so the departure in the
  design is now settled.
- 4.2: the context of `openspec/config.yaml` names the site's links on
  `app.timber.dev`. The output of `openspec instructions apply` shows them.

### Claims

The design and the proposal cite
`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@fc61c748acd8`.
The accepted version is now `c0b331e5e599`, which amends it. That version
changes what the cloud's pricing page shows and offers. It does not change
what the site must do: hold no price and link to pricing and sign-up on its
app's address. The work meets it.

## Outcome

The change is not archived. `check-fast` fails on `root:compile-server`
because this branch does not have main's fix `af67d17e`. The work of the
change meets its spec. When the branch takes main's fix and the whole
checks pass, the change can be archived.
