# Verify: timber-dev-serves-timbers-site-from-its-repository

Verified on `change/timber-dev-serves-timbers-site-from-its-repository`
at `40e5ce4a`, cut from `bolt/timber-dev-shows-timbers-site`.

**Verdict: the whole checks pass and the work holds, so the change is
archived.** Every task is done, the change validates strictly, the Pages
site holds `timber.dev` with its certificate approved and HTTPS
enforced, and `site:live` passes each scenario of the served site.

## The whole checks

Each layer ran once, as the repository's CLAUDE.md names them, each
through `devenv shell -- moon run ':#<layer>'`, on the branch as it
stood with a clean tree.

| layer | exit | outcome |
|---|---|---|
| `check-static` | 0 | passes: 17 tasks, the format, lints and typechecks of every project |
| `check-fast` | 0 | passes: 46 tasks. `root:targets` says "check-targets: 16 tasks build a binary, each in a target folder of its own". `root:specs` 55 passed. `site:build` and `site:toolchain` passed. Tests, none failed: `site:test` 20 across 1 file, `seams:test` 122, `fakes:test` 8, `core:test` 24 and 605, `conformance:test` 37 and 38, `cli:test` 958 and 54 |
| `check-tools` | 0 | passes: `cli:tools`, 185 passed, none failed |

## OpenSpec

- `openspec instructions apply --change timber-dev-serves-timbers-site-from-its-repository --json`
  answers `state: all_done`, with all 6 tasks ticked (1.1 to 1.3, 2.1,
  2.2 and 3.1).
- `openspec validate timber-dev-serves-timbers-site-from-its-repository --strict`
  answers "Change 'timber-dev-serves-timbers-site-from-its-repository'
  is valid" and exits 0.
- Task 3.1's claim is proposed in Boom (`boom show`):
  `timbers-site-has-a-live-check-run-by-hand` 2c98b8f67b5c, a decision
  that binds timber, with
  `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@c0b331e5e599`
  and
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`
  as its sources and this change's design as its origin. No version is
  accepted. Accepting it is the person's act.

## GitHub and the network

- `gh api repos/boomdrivedev/timber/pages --jq '[.cname, .https_certificate.state, .https_enforced, .build_type, .html_url] | @tsv'`
  prints `timber.dev`, `approved`, `true`, `workflow` and
  `https://timber.dev/`.
- `devenv shell -- moon run site:live` exits 0: 3 pass, 0 fail, across
  `live/site.test.mjs`.
- `devenv shell -- moon task site:live` shows the command
  `bun test live/`, the tag `check-site-live` alone, `Depends on: —`,
  `Runs in CI: No`, and the inputs `site/live/**/*`,
  `site/scripts/pages.mjs` and `site/src/app.ts`. `site/moon.yml` gives
  the task `options: {cache: false, runInCI: false}`.

## The specs against the work

| requirement | scenario | where the work holds it |
|---|---|---|
| The custom domain is a setting of the Pages site | No CNAME | `site/scripts/pages.test.mjs`, "holds a start page and no CNAME", finds no file named `CNAME` in what the build wrote. `site:test` passed in `check-fast` |
| | The Pages site's settings | The Pages API, asked with the person's `gh` login, gives `cname` `timber.dev`, `https_certificate.state` `approved` and `https_enforced` `true`. No file of the repository sets them: `.github/workflows/pages.yml`'s comment says they are set by calls of GitHub's Pages API and kept by GitHub, and the build writes no `CNAME` |
| timber.dev serves the site | The apex serves the start page | `site:live`'s "timber.dev serves the start page" fetches `https://timber.dev/`, which fails where no certificate is valid for the name, expects `200`, no fault from `faults("index.html", html)` of `site/scripts/pages.mjs` (the kinds `address`, `header`, `hero` and `price`), a stylesheet at least, and `200` from each `link[rel="stylesheet"]` resolved against the apex. It passed |
| | Every other address leads to the apex | "every other address leads to timber.dev" fetches `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/` with `redirect: "manual"` and expects `301` to `https://timber.dev/` from each. It passed |
| The served site leads to the cloud's pricing and sign-up | Pricing and Sign up answer | "Pricing and Sign up reach the cloud" fetches `pricing` and `signUp` of `site/src/app.ts`, `https://app.timber.dev/pricing` and `https://app.timber.dev/auth/sign-in`, with `redirect: "manual"`, and expects `200` from the first and a status below `400` from the second. The first test's `header` fault holds the served header to exactly these two addresses. It passed |
| The site's live check is a task of its own | The task and its tag | `moon task site:live`: the tag `check-site-live` and no other, no dependency, cache off in `site/moon.yml`, not run in CI. `.config/sluice.toml` requires `#check-static` alone on every branch, and `.github/workflows/ci.yml` runs `:#check-fast`, so no gate requires `check-site-live` |
| | The check of the built pages runs no live test | `site:test` runs `bun test scripts/`, which in `check-fast` ran 20 tests across 1 file, `scripts/pages.test.mjs`. `site/live/` is outside `scripts/` |

The words: `.moon/workspace.yml`'s comment names `check-site-live`
among the live runs' tags, `site/README.md` gives
`devenv shell -- moon run site:live`, and `pages.yml`'s comment says the
Pages API sets the domain and `moon run site:live` reads what a reader
gets. `root:lint-actionlint` and `root:lint-biome` passed in
`check-fast`.

The design departs from `openspec/config.yaml`'s rule that a scenario is
checkable by the conformance suite or a crate's tests, and says why: no
crate reads the site or the network, so `site:live` and a read of the
Pages API check these scenarios.

## What waits

- The person accepts `timbers-site-has-a-live-check-run-by-hand`
  2c98b8f67b5c in Boom.
- The family bar and footer of every page still link timber's old
  addresses: a change of `@agentplot/site-theme`'s family list that
  names `https://timber.dev/`, then a change of this site's pin.
- The domain's verification for the organization, a TXT record in
  `timber.dev`, is boomdrive-cloud's (design, Risks).
