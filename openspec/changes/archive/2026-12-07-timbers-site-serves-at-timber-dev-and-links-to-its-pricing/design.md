# Design

## Context

See proposal.md for why. The site is Astro with Starlight. `site/astro.config.mjs` sets `site: "https://boomdrivedev.github.io"` and `base: "/timber"`, and the pages of `site/src/content/docs/` write each internal link with the base, as `/timber/how-it-works/`: 35 such links in 11 pages. `starlight-links-validator` fails the build where an internal link names no page. `site/scripts/shots.mjs` serves `dist/` under `/timber`. `.github/workflows/pages.yml` builds `site/` with bun and deploys `site/dist` by `actions/deploy-pages`, so GitHub reads no `CNAME` file from the build. The site's moon project holds `toolchain`, `install` and `build`, and no test.

The family's header, banner and footer are `@agentplot/site-theme`'s. Its `Header` draws the family bar above Starlight's own header, which draws the overridable `SocialIcons` in its right group, shown at 50rem and wider, and again in the mobile menu's footer on a page with a sidebar. The start page uses the splash template, which has no sidebar and so no mobile menu. Its hero is `site/src/components/Hero.astro`, which draws the actions of `index.mdx`'s frontmatter.

In the cloud, `app.timber.dev` names timber by its address. Its `/pricing` shows timber's plans to anyone, and its `/auth/sign-in` is the sign-up link too: a sign-up there founds an Account on timber's Free plan (`the-cloud-serves-production-at-app-timber-dev`, `each-products-pricing-is-a-public-page`, both of boomdrive-cloud). The cloud's program declares `timber.dev`'s site records in production's stage: four A and four AAAA records at the apex, and `www.timber.dev` a CNAME to `boomdrivedev.github.io`.

Boomdrive's site already serves at its apex: it is built for the root of `https://boomdrive.dev`, its custom domain is a setting of its Pages site, and no program of its own sets it.

The claims this design rests on:

- `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@fc61c748acd8`: timber.dev serves timber's site at its apex from this repository, holding no price, and its pricing and sign-up links lead to `app.timber.dev`. The site's records are the cloud's, and the Pages site keeps its custom domain as a setting.
- `no-public-repository-holds-a-price@9e9675e9b973`: no public repository holds a price, a plan or a limit, and a public site links to sign-up on the app's domain.
- `boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app@a34b01477c8e`: the shape this change copies, a site built for its domain's root, whose Pages custom domain and HTTPS are settings that GitHub keeps.
- `timber-dev-is-a-way-into-the-same-cloud@33ed04ca51ca`: `app.timber.dev` is a way into the same cloud.
- `each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@1c550fb50c1d` and `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`: the site's check is a task of the site's project, whose inputs are what its tests read.
- `each-tracked-file-has-a-formatter@7bd720a7a6c1` and `every-language-with-a-linter-is-linted@fa518abcee17`: the new `.mjs` and `.ts` files are Biome's, as `site/scripts/` and `site/src/` already are, and the new `.astro` file is excluded from treefmt as `treefmt.nix` excludes every `.astro` file of the site, since Biome formats only its frontmatter.

It departs from two:

- `nothing-commercial@80a056165cac`, which counts pricing or a hosted plan that the site names as breaking it. The header and the hero name `Pricing` and `Sign up` and link to the cloud. The person's decision `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@fc61c748acd8` is later, binds timber, and has the site link there. The site holds no price, plan or limit (decision 4), and task 4.1 proposes to Boom a new version of `nothing-commercial` that says a site's link to its product's pricing and sign-up on the app's address does not break it.
- `openspec/config.yaml`'s rule that a scenario is checkable by the conformance suite or a crate's tests. No crate reads the site, so its scenarios are checked by `site:test` and `site:build`, the site's own tasks.

## Goals / Non-Goals

**Goals:**

- The same pages, at `https://timber.dev/`, with every link between them working.
- A reader on any page reaches timber's pricing and sign-up in one click.
- A check that fails where a page holds an amount of money, the old address, or a link under `/timber/`.

**Non-Goals:**

- A redirect from `boomdrivedev.github.io/timber` that this repository writes. GitHub sends a project site's `github.io` address to its custom domain once the domain is set.
- The family bar's and footer's link to timber's site, which the theme's family list gives.
- A check that the links answer. The cloud's pages are the cloud's, and no check of this repository reaches the network.

## Decisions

### 1. The site is built for the root of timber.dev

`astro.config.mjs` sets `site: "https://timber.dev"` and drops `base`. Starlight then writes each page's canonical link and the sitemap under `https://timber.dev/`. Every internal link of the pages drops its `/timber` prefix: `/timber/how-it-works/` becomes `/how-it-works/`, and a hero action's `link` likewise. `shots.mjs` serves `dist/` at the server's root. `devenv.nix`'s `site-dev` comment and the READMEs name `http://localhost:4321/`.

Alternatives: keep the base and serve the site under `timber.dev/timber/`. The decision serves the site at the apex. Write each link through a function of the base, as Boomdrive's site does with `url()`. timber's pages are MDX that Starlight renders, whose links are plain Markdown. With no base, a root path is the page's address, and the links validator already fails one that names no page.

### 2. The custom domain is the Pages site's setting

The build writes no `CNAME`, and no workflow or program sets the domain. The person sets `timber.dev` as the custom domain of `boomdrivedev/timber`'s Pages site once the cloud's records stand, and enforces HTTPS once GitHub's certificate is approved. GitHub keeps both. `pages.yml`'s comment says so, beside its note that the Pages source is GitHub Actions.

Alternatives: a `CNAME` file in `site/public/`. A site deployed by `actions/deploy-pages` ignores it. A step of `pages.yml` that sets the domain by GitHub's API. It needs a token that administers the repository's Pages in a workflow that only builds and deploys, for a setting that GitHub keeps once set, and Boomdrive's site has none.

### 3. The header and the start page's hero hold the two links

`site/src/app.ts` names the two addresses once: `pricing`, `https://app.timber.dev/pricing`, and `signUp`, `https://app.timber.dev/auth/sign-in`. `site/src/components/SocialIcons.astro` overrides Starlight's `SocialIcons`: it draws `Pricing` and `Sign up` as text links, in that order, then Starlight's own `SocialIcons`, the GitHub icon. `astro.config.mjs` names it under `components`. So every page's header holds both at 50rem and wider, and the mobile menu's footer holds them on every page with a sidebar. `Hero.astro` draws, after the actions of the start page's frontmatter, `Pricing` and `Sign up` as actions of the variant `minimal` with the external icon, from `app.ts`. The start page's primary action stays `How it works`.

Neither link opens a new tab. The links name no product and no plan: `app.timber.dev` names timber by its address.

Alternatives: the links in the sidebar. The start page has no sidebar. A header of timber's own around the theme's. The theme's `Header` is the family's, and Starlight's `SocialIcons` is the slot it leaves for a site's links. The links in the theme, for every product's site. Only Boomdrive and timber have a cloud's pricing, and Boomdrive's site is no Starlight site. `?product=timber` on each link. `app.timber.dev` names timber whatever the link says.

### 4. The check reads the built pages

`site/scripts/pages.mjs` exports `faults(path, html)`, which gives each fault of one built page with its kind and words that name the page:

- `address`: a canonical link outside `https://timber.dev/`, an `href` or `src` that begins `/timber/`, or the words `boomdrivedev.github.io/timber`.
- `header`: a header without `Pricing` then `Sign up` at their addresses.
- `hero`: on the start page alone, a hero whose actions lack either link.
- `price`: an amount of money, a `$`, `€` or `£` followed by a digit, in the page's words outside `code` and `pre`.

It reads the HTML with Bun's built-in `HTMLRewriter`, so the site takes no new dependency.

`site/scripts/pages.test.mjs` is `bun test`'s. Its tests under `faults` give `faults` small pages, written in the test, for each fault and for an amount inside `code`. Its tests under `the built site` read every `.html` file under `dist/`, one test for each kind, each expecting no fault of its kind, and one that fails where `dist/` holds a `CNAME` or no start page. So a task can run the one test of the behavior it lands, by `bun test`'s `-t`.

`site/moon.yml`'s `test` runs `bun test scripts/`, depends on `~:build`, and is tagged `check-fast`. Its inputs are the two scripts and the build's inputs, since what it reads is made from them. It is not `check-static`: it builds the site, which no gate runs.

Alternatives: a shell script with `grep` over `dist/`. It cannot tell a page's code from its words, and HTML is no line format. A Rust test in a crate. No crate reads the site, and the site's check belongs to the site's project. An HTML parser from npm. Bun's `HTMLRewriter` reads what the check needs.

### 5. The repository's words name timber.dev

The README's links to the site and the roadmap, CLAUDE.md's section on the site, `site/README.md`, the comments of `site/moon.yml`, `astro.config.mjs` and `pages.yml`, `devenv.nix`'s `site-dev` comment, and the Claude Code plugin's `homepage` and README name `https://timber.dev`. The claim kinds under `https://agentplot.github.io/timber/claim/` are names that timber writes, not the site's address, and stay.

## Risks / Trade-offs

- [The site breaks between landing and the custom domain] → A site built for the root, served at `boomdrivedev.github.io/timber/`, loads no style and its links reach nothing, and a site built under `/timber`, served at `timber.dev`, links to nothing. The person sets the domain in the same sitting as the landing's deploy (Migration Plan).
- [The links lead nowhere until the cloud serves `app.timber.dev`] → The site's change lands after the cloud's `the-cloud-serves-production-at-app-timber-dev` is applied to production.
- [`nothing-commercial` and the decision disagree until the person accepts the new version] → The design names the departure, and the claim's new version is proposed in this change.
- [The check's amount of money misses a price written in words, as `nine dollars`, and a plan's name or limit] → It catches the common form. A reviewer reads a page's words; the site's pages say what timber does, and no page names a plan.
- [The family bar and footer link timber's old address] → GitHub sends it to `timber.dev` once the domain is set, until site-theme's family list names `https://timber.dev/`.

## Migration Plan

1. The cloud lands `the-cloud-serves-production-at-app-timber-dev`, and production's pipeline applies it: `app.timber.dev` answers, and `timber.dev`'s site records stand.
2. Land this change. Its push to `main` runs `pages.yml`, which deploys the site built for the root.
3. In the same sitting, the person sets the custom domain of `boomdrivedev/timber`'s Pages site to `timber.dev` (Settings → Pages → Custom domain), and once GitHub's certificate is approved, ticks Enforce HTTPS.
4. Read `https://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/`: each reaches the start page at `https://timber.dev/`, and its `Pricing` reaches the cloud's pricing.

Rollback: revert the change and clear the custom domain. The site is built under `/timber` again and serves at `boomdrivedev.github.io/timber`.
