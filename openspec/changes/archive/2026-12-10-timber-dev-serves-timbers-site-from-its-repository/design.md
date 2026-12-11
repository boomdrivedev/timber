# Design

## Context

See proposal.md for why. The site is built for the root of `https://timber.dev` and checked by `site:test`, whose `faults(path, html)` in `site/scripts/pages.mjs` finds a page's faults of the kinds `address`, `header`, `hero` and `price`, and which runs `bun test scripts/`, every `*.test.mjs` under `site/scripts/`. `site/src/app.ts` names the cloud's two addresses. `.github/workflows/pages.yml` deploys `site/dist` by `actions/deploy-pages` on each push to main that touches the site.

What GitHub and the network hold today:

- `gh api repos/boomdrivedev/timber/pages` gives `"cname": null`, `"build_type": "workflow"`, and `"html_url": "https://boomdrivedev.github.io/timber/"`. The person's `gh` login holds the repository's admin. GitHub's Pages API answers no request that carries no credential.
- `timber.dev` holds GitHub's four A and four AAAA records, and `www.timber.dev` is a CNAME to `boomdrivedev.github.io`, from the cloud's program, DNS only. `https://timber.dev/` fails with no certificate for its name.
- `https://boomdrivedev.github.io/timber/` serves the start page, whose canonical link is `https://timber.dev/` and whose stylesheets, under `/_astro/`, answer `404` there.
- `https://app.timber.dev/pricing` answers `200`. `https://app.timber.dev/auth/sign-in` answers `302` to WorkOS's sign-in.
- `boomdrivedev/boomdrive`'s Pages site holds `boomdrive.dev`, its certificate approved and HTTPS enforced. `http://boomdrive.dev/`, `https://www.boomdrive.dev/` and `https://boomdrivedev.github.io/boomdrive/` each answer `301` to `https://boomdrive.dev/`.

The claims this design rests on:

- `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@c0b331e5e599`: timber.dev serves timber's site at its apex from `site/` of `boomdrivedev/timber` on GitHub Pages, holding no price; the cloud declares timber.dev's records, the site's among them, and the Pages site keeps its custom domain as a setting.
- `boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@20997f63dfc1`, the shape this copies: the custom domain and its HTTPS are settings of the repository's Pages site, which GitHub keeps once set and no program declares; a repository keeps no program of its own for its address.
- `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601` and `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`: a test that reaches a real service is of the live tier, no gate runs it, and a person or an agent runs it by hand.
- `no-gate-check-needs-a-persons-sign-in@cc29446f3bf2`: the live check asks public addresses alone, so it needs no credential and no setting.
- `each-part-is-a-moon-project@561ca40fb85c` and `one-task-per-check@1c550fb50c1d`: the live check is a task of the site's project. `each-tracked-file-has-a-formatter@7bd720a7a6c1` and `every-language-with-a-linter-is-linted@fa518abcee17`: Biome's `files.includes` already takes every `.mjs` under `site/`.

It departs from one: `openspec/config.yaml`'s rule that a scenario is checkable by the conformance suite or a crate's tests. No crate reads the site or the network: the scenarios of the served site are checked by `site:live`, and the scenario of the Pages site's settings by a read of GitHub's Pages API with the repository's admin.

## Goals / Non-Goals

**Goals:**

- A reader who types `timber.dev`, `www.timber.dev` or the old `github.io` address reaches the site at `https://timber.dev/`, styled, over HTTPS.
- One command that says whether that holds, run by hand, never by a gate.

**Non-Goals:**

- A check of the Pages site's settings in the live task. It would need the repository's admin, a person's sign-in, for what the redirects already show: the `github.io` address leads to `timber.dev` only while the domain is set, and `http://` leads to `https://` only while HTTPS is enforced.
- A redeploy. Setting the domain serves the deployment that stands, which was built for the root.
- The domain's verification for the organization, a TXT record of the cloud's program (Risks).

## Decisions

### 1. The apply stage sets the domain by GitHub's Pages API

The apply stage's agent sets the domain with the person's `gh` login, which holds the repository's admin:

1. `gh api -X PUT repos/boomdrivedev/timber/pages -f cname=timber.dev`.
2. It reads `gh api repos/boomdrivedev/timber/pages --jq '.https_certificate.state'` every 30 seconds, for up to one hour, until it gives `approved`, the bound of boomdrive's own wait for its certificate.
3. `gh api -X PUT repos/boomdrivedev/timber/pages -F https_enforced=true`.

Past the hour, the domain stands with HTTPS not yet enforced, and the agent stops short, naming the certificate's state. A later run of steps 2 and 3 enforces it. GitHub keeps both settings, and nothing of the repository sets them again.

Alternatives: the person sets both on the repository's Settings → Pages. The outcome is the same settings, and the site stays broken until a person comes to it. The claim gives the settings to GitHub to keep, and names no hand that sets them. A program of the repository's own over GitHub's Pages API, as boomdrive's `site-address` was. `boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@20997f63dfc1` rejects a program of a repository's own for its address. A step of `pages.yml` that sets the domain. It needs a token with the repository's admin in a workflow that only builds and deploys, for settings GitHub keeps once set.

### 2. The live check asks the public addresses and reuses the page check

`site/live/site.test.mjs` is `bun test`'s, with three tests, each with a timeout of 30 seconds, since `bun test`'s default of 5 seconds is too short for a request over the network:

- `timber.dev serves the start page`: `fetch("https://timber.dev/")`, which fails where no certificate is valid for the name. The answer is `200`, `faults("index.html", html)` of `site/scripts/pages.mjs` gives none, and each `link[rel="stylesheet"]`'s `href`, read by Bun's `HTMLRewriter` and resolved against `https://timber.dev/`, answers `200`.
- `every other address leads to timber.dev`: for `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/`, `fetch(address, { redirect: "manual" })` answers `301` with the location `https://timber.dev/`.
- `Pricing and Sign up reach the cloud`: `pricing` and `signUp` of `site/src/app.ts`, asked with `redirect: "manual"`. `pricing` answers `200`, and `signUp` a status below `400`. The first test shows that the served header links exactly these two addresses.

Each failure names the address and what it answered.

It lives in `site/live/`, not `site/scripts/`, because `site:test` runs `bun test scripts/`, which would run it too.

Alternatives: a file under `site/scripts/` whose name `bun test` does not find, run by `bun run`. It loses `bun test`'s report and `-t`. `site:test` narrowed to `scripts/pages.test.mjs`. It changes a task this change has no cause to touch. `curl` in a shell script. It cannot reuse `faults`, and HTML is no line format.

### 3. `site:live` is a task of its own, never cached and never in CI

`site/moon.yml` gains `live`: `bun test live/`, tagged `check-site-live` alone, with `options: {cache: false, runInCI: false}`, as `test-files` of `.moon/tasks/rust.yml` is. It depends on no task: it reads no build, and imports nothing but `bun:test`, `site/scripts/pages.mjs` and `site/src/app.ts`, none of which needs a package. Its inputs name those three and `live/**/*`, so moon's `--affected` sees a change of what it runs. `.moon/workspace.yml`'s comment, which says each live run has a tag of its own, names `check-site-live`.

Alternatives: tagged `check-fast`. `check-fast` runs in a place's loop and on the host's caches, and a vendor's outage would fail it. A tag named for one address, as `check-ecr` is. The check reads the site at three addresses and the cloud at two, and `check-site-live` names what it reads.

### 4. The repository's words name the check and the settings' source

`.github/workflows/pages.yml`'s comment says the custom domain and its HTTPS are settings of the repository's Pages site, set once by calls of GitHub's Pages API and kept by GitHub, which no file of the repository sets, and that `moon run site:live` reads what a reader gets. `site/README.md`'s commands add `devenv shell -- moon run site:live`, which needs the network.

## Risks / Trade-offs

- [The certificate is not approved within the hour] → The domain stands, served over HTTP or with GitHub's own certificate warning, and the apply stage stops short naming the state. A later read and `https_enforced` finish it. Records that go through Cloudflare's proxy would block it; the cloud declares them DNS only.
- [A domain set on a Pages site and not verified for the organization can be taken by another account's Pages site, should this repository clear it] → GitHub's verification is a TXT record in `timber.dev`, which the cloud's program declares, not this repository. boomdrive.dev is unverified too. Named to the orchestrator as boomdrive-cloud's.
- [The live check fails on GitHub's or the cloud's outage] → No gate requires `check-site-live`, so no landing waits on it.
- [No program sets the domain again where someone clears it on GitHub] → `site:live` fails at once on the `github.io` redirect, and the steps of decision 1 set it again.
- [The family bar and footer still link the old addresses] → Out of scope, waiting on a change of site-theme's family list and then this site's pin.

## Migration Plan

1. The apply stage writes `site:live`. Run before the domain is set, its tests of the apex and the redirects fail, as the site is.
2. The apply stage sets the domain and enforces HTTPS (decision 1). `site:live` passes.
3. The change lands. Nothing deploys: no file of the site's build changes.

Rollback: `gh api -X PUT repos/boomdrivedev/timber/pages -F cname=null` clears the domain, and GitHub serves the site at `boomdrivedev.github.io/timber/` again, unstyled, as before. Revert the change to drop `site:live`.
