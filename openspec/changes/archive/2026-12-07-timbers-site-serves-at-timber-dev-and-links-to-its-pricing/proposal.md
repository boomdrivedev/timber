# timber's site serves at timber.dev and links to its pricing

## Why

timber.dev serves timber's site at its apex from GitHub Pages, holding no
price, and the cloud serves timber's pricing at `app.timber.dev/pricing`,
to anyone, with sign-up at the same address
(`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@fc61c748acd8`,
`no-public-repository-holds-a-price@9e9675e9b973`). The site is built for
`https://boomdrivedev.github.io/timber`, under the path `/timber`, and
links nowhere a reader can see what timber costs or sign up. The cloud's
changes `each-products-pricing-is-a-public-page` and
`the-cloud-serves-production-at-app-timber-dev` serve the pricing page,
`app.timber.dev` and the records of `timber.dev`, and name this change as
the one that moves the site and links it.

## What Changes

- **The site is built for the root of `https://timber.dev`.**
  `astro.config.mjs` names `https://timber.dev` as the site and no base
  path, and every internal link of the site's pages drops `/timber`. The
  screenshot script and the local server serve the site at their root.
- **The site links Pricing and Sign up to `app.timber.dev`.** Every
  page's header holds `Pricing`, to `https://app.timber.dev/pricing`, and
  `Sign up`, to `https://app.timber.dev/auth/sign-in`, before the GitHub
  icon. The start page's hero holds the same two among its actions, so a
  reader on a phone, whose start page has no menu, has them too. One
  module of the site names the two addresses.
- **The site holds no price, plan or limit.** It holds the two links'
  words and addresses alone. A check of the built pages fails where a
  page holds an amount of money, the old address or a link under
  `/timber/`.
- **The site's check is a moon task.** `site:test`, tagged `check-fast`,
  reads the pages `site:build` wrote and checks the links, the address
  and the absence of a price.
- **The repository names the new address.** The README, CLAUDE.md, the
  site's README, its `moon.yml`, the Pages workflow's comment,
  `devenv.nix`'s `site-dev` comment and the Claude Code plugin's
  `homepage` and README name `https://timber.dev`. The workflow's comment
  says that the custom domain is a setting of the repository's Pages site,
  which the person sets once the cloud's records stand.

## Capabilities

### New Capabilities

- `site`: timber's site, its address at the root of `timber.dev`, its
  links to the cloud's pricing and sign-up, the absence of any price on
  it, and the check of its built pages.

### Modified Capabilities

None.

## Impact

- `site/astro.config.mjs`, `site/src/content/docs/**/*.mdx`,
  `site/scripts/shots.mjs`, `site/src/components/Hero.astro`, a new
  `site/src/components/SocialIcons.astro` and `site/src/app.ts`, the new
  `site/scripts/pages.mjs` and `site/scripts/pages.test.mjs`, and
  `site/moon.yml`'s new task `test`.
- Words only: `README.md`, `CLAUDE.md`, `site/README.md`,
  `.github/workflows/pages.yml`, `devenv.nix`,
  `plugins/claude-code/.claude-plugin/plugin.json` and
  `plugins/claude-code/README.md`.
- The claim kinds under `https://agentplot.github.io/timber/claim/` are
  names timber writes into its claims, not the site's address, and stay.
- No crate, no clause of the statement, no new dependency.
- Departs from `nothing-commercial@80a056165cac`, which counts pricing or
  a hosted plan that the site names as breaking it: the site's header and
  hero name `Pricing` and `Sign up` and link to the cloud. The person's
  later decision
  `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@fc61c748acd8`
  binds timber and has each product's site link its pricing and sign-up
  on the app's address. The change proposes a new version of
  `nothing-commercial` to Boom that says so.

## Out of scope

- `app.timber.dev`, its pricing page and sign-up, and the records of
  `timber.dev`, the site's among them: boomdrive-cloud's
  `each-products-pricing-is-a-public-page` and
  `the-cloud-serves-production-at-app-timber-dev`. The site's links lead
  nowhere until those land and production's pipeline applies them.
- The Pages site's custom domain, `timber.dev`, and its HTTPS: settings
  of the repository's Pages site that the person sets by hand once the
  records stand (design, Migration Plan). No program declares them.
- The family list of `@agentplot/site-theme`, which names each member's
  site, timber's among them, and which the bar, the footer and the banner
  read: a change of site-theme, and then a change of this site's pin of
  it.
- Boomdrive's site and its links: boomdrive's
  `the-site-links-to-the-apps-pricing-and-sign-up`.
