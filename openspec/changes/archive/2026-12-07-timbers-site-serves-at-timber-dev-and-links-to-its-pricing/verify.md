# Verify: timbers-site-serves-at-timber-dev-and-links-to-its-pricing

Verified on 2026-12-07 against
`change/timbers-site-serves-at-timber-dev-and-links-to-its-pricing` at
`4fc8f8d4`. That commit merges the bolt's head, `916bfd80`
(`bolt/timbers-site-serves-at-timber-dev`, which landed main's `#4` and so
holds main's fix `af67d17e` of the compile-server check). The branch already
had `af67d17e` and `4674af74` from task 4.3, at `37f20f47`, so the merge
changes no file: the tree of `4fc8f8d4` is the tree of `6177a9d0`.

The whole checks pass. Every task is done, the change is valid under
`--strict`, and the work meets each requirement and scenario of its spec.
The change is archived.

## The whole checks

Each layer ran once on `4fc8f8d4`, as CLAUDE.md names it, inside
`devenv shell`. A run on `6177a9d0`, started before the merge, stopped
after its `check-static` passed, when the planner asked for the bolt's head
first.

| layer | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run ':#check-static'` | passes, exit 0: 16 tasks |
| `check-fast` | `devenv shell -- moon run ':#check-fast'` | passes, exit 0: 45 tasks |
| `check-tools` | `devenv shell -- moon run ':#check-tools'` | passes, exit 0: `cli:tools`, 202 passed, 0 failed |

In `check-fast`, `root:compile-server` and `root:compile-server-cases`
pass, as do the crates' tests (`cli:test` 853 passed in its unit binary,
`conformance:test` all passed), `root:lint-actionlint`,
`root:marketplace`, `root:changes` and `root:specs`. `site:build` ends with
"All internal links are valid", and `site:test` runs `bun test scripts/`:
20 pass, 0 fail.

## OpenSpec

- `openspec instructions apply --change timbers-site-serves-at-timber-dev-and-links-to-its-pricing --json`:
  `state: all_done`, 13 of 13 tasks done.
- `openspec validate timbers-site-serves-at-timber-dev-and-links-to-its-pricing --strict`:
  "Change 'timbers-site-serves-at-timber-dev-and-links-to-its-pricing' is
  valid", exit 0.
- `openspec/specs/` holds no capability `site`. The delta adds it.

## The work against the spec

### The site is served at the root of timber.dev

- *Every page at the root*: met. `site/astro.config.mjs` sets
  `site: "https://timber.dev"` and no `base`. `the built site › is at the
  root of timber.dev` passes on every page of `dist/`: it reads each
  canonical link, each `href` and `src` under `/timber/`, and the old
  address. Every `/timber/` left under `site/src` is a path or an outside
  address, not a link of the site's own.
- *Every internal link names a page*: met. `site:build` ends with no error,
  and `starlight-links-validator` finds every internal link valid.

### The custom domain is a setting of the Pages site

- *No CNAME*: met. `the built site › holds a start page and no CNAME`
  passes, and no file sets the domain. `pages.yml`'s comment says that the
  person sets the custom domain and HTTPS, that GitHub keeps them, and that
  the workflow publishes to whichever domain the settings hold.

### Every page links to the cloud's pricing and sign-up

- *Every page's header*: met. `site/src/components/SocialIcons.astro` draws
  `Pricing`, then `Sign up`, then Starlight's own `SocialIcons`, and
  `astro.config.mjs` names it under `components`. `the built site › links
  Pricing and Sign up in every header` passes.
- *The start page's hero*: met. `Hero.astro` draws both links after the
  page's own actions, each of variant `minimal` with the external icon.
  `the built site › links Pricing and Sign up in the start page's hero`
  passes.
- One place of the source names each address: `git grep app.timber.dev`
  under `site/src` finds only `site/src/app.ts`. The tests write the
  addresses out, so a wrong address in `app.ts` fails them.

### The site holds no price, plan or limit

- *The built pages hold no amount of money*: met. `the built site › holds
  no amount of money` passes. The check leaves out `code` and `pre`, and
  also `script` and `style`, whose text is no page's words.
- *A page that holds a price*: met. `faults › an amount of money in a page's
  words is a price` gives `pricing/index.html: an amount of money, $9`.
- *An amount in a page's code*: met. `faults › an amount only inside code is
  no price` passes for `$9` in `code` and `pre`.

### The site's check is a task of its own

- *The task and its layer*: met. `moon task site:test --json` gives
  `bun test scripts/`, deps `site:build`, tags `check-fast` alone, and
  inputs `@group(build)` (`site:build`'s inputs), `scripts/pages.mjs` and
  `scripts/pages.test.mjs`.

### The tasks' own checks

- 2.3: `root:lint-actionlint` passes in `check-fast`.
- 2.4: `git grep -n -E 'boomdrivedev\.github\.io/timber|localhost:4321/timber' -- ':!openspec'`
  prints nothing, and `root:marketplace` passes in `check-fast`.
- 3.3: `grep -c -E 'src/app\.ts|SocialIcons\.astro' site/README.md`
  prints 2.
- 4.1: `boom show nothing-commercial` gives `067e2af79d02`, accepted in
  entry 3517, which amends `80a056165cac`. Its list of what does not break
  the rule holds a product's site whose links lead to its pricing and
  sign-up on the app's address, the site holding no price, plan or limit.
- 4.2: `openspec instructions proposal … --json | jq -r .context` names the
  site's links on `app.timber.dev`.
- 4.3: `root:compile-server` and `root:compile-server-cases` pass in
  `check-fast`.

### Claims

Each claim the spec cites is accepted:
`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@c0b331e5e599`,
`boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@a34b01477c8e`,
`no-public-repository-holds-a-price@9e9675e9b973`,
`one-task-per-check@1c550fb50c1d` and
`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`.
The design and the proposal cite
`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@fc61c748acd8`.
`c0b331e5e599` amends it and changes what the cloud's pricing page shows
and offers, not what the site must do: hold no price and link to its
pricing on its app's address. The work meets it.

## Outcome

The whole checks pass and the work meets its spec. The change is archived
with `openspec archive timbers-site-serves-at-timber-dev-and-links-to-its-pricing --yes`,
which adds the capability `site` to `openspec/specs/`.
