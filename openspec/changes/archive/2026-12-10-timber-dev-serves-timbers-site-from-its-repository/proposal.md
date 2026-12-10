# timber.dev serves timber's site from its repository

## Why

timber.dev's apex serves timber's product site, built from `site/` of
`boomdrivedev/timber` on GitHub Pages with `timber.dev` as its custom
domain, holding no price, and leading to `app.timber.dev` for pricing and
sign-up
(`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@c0b331e5e599`).
The repository already builds the site for the root of
`https://timber.dev`, links `Pricing` and `Sign up` to `app.timber.dev`,
and checks that its pages hold no price (the spec `site`). The cloud's
records of `timber.dev` stand, and `app.timber.dev/pricing` answers. But
the Pages site of `boomdrivedev/timber` holds no custom domain:
`https://timber.dev/` answers with no certificate for its name, and the
site, built for the root, is served at `boomdrivedev.github.io/timber/`,
where every stylesheet and link of its own reaches nothing. No check
reads what a reader of `timber.dev` gets.

## What Changes

- **The Pages site holds `timber.dev` as its custom domain, with HTTPS
  enforced.** One call of GitHub's Pages API sets the domain, and one more
  enforces HTTPS once GitHub's certificate for `timber.dev` is approved.
  GitHub keeps both. No file or program of the repository sets them, and
  the build still writes no `CNAME`.
- **timber.dev serves the site.** `https://timber.dev/` serves the start
  page the Pages workflow last deployed, its stylesheets load, and the
  page holds no fault that the check of the built pages finds.
  `http://timber.dev/`, `https://www.timber.dev/` and
  `https://boomdrivedev.github.io/timber/` each lead to
  `https://timber.dev/`. The served page's `Pricing` and `Sign up` reach
  the cloud.
- **A live check reads it.** The site's moon project gains `live`, the
  tests under `site/live/`, which ask those addresses over the network.
  It is tagged `check-site-live` alone, never replayed, and required by no
  gate: a person or an agent runs it by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `site`: the Pages site holds `timber.dev` as its custom domain with
  HTTPS enforced; `timber.dev` serves the site and its other addresses
  lead to it; and the site's live check is a task of its own.

## Impact

- GitHub: the Pages site of `boomdrivedev/timber`, its custom domain and
  HTTPS, set by GitHub's Pages API with the person's `gh` login, which
  holds the repository's admin.
- New `site/live/site.test.mjs`, which reuses `faults` of
  `site/scripts/pages.mjs`. `site/moon.yml`'s new task `live`.
- Words: `site/README.md`'s commands, the comment of
  `.moon/workspace.yml` that lists the live runs' tags, and
  `.github/workflows/pages.yml`'s comment on the custom domain.
- No crate, no clause of the statement, no new dependency. No page,
  build or deploy of the site changes.

## Out of scope

- The family bar and footer of every page, which `@agentplot/site-theme`
  draws from its family list. The commit this site pins names timber
  `tailrace` and links every member under `agentplot.github.io`, and the
  list's newest commit still names timber's site
  `agentplot.github.io/timber/`. It waits on a change of site-theme that
  names `https://timber.dev/`, and then a change of this site's pin.
- The records of `timber.dev`, which the cloud's program declares, and
  `app.timber.dev`'s pricing and sign-up: boomdrive-cloud's
  `the-cloud-serves-production-at-app-timber-dev` and
  `each-products-pricing-is-a-public-page`, which stand.
