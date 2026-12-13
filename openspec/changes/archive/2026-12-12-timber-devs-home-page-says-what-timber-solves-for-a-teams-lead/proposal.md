# timber.dev's home page says what timber solves for a team's lead

## Why

timber.dev's home page speaks to the technical lead of a team of five or
more, who answers for every release and cannot read every pull request,
and sells what timber solves for that lead, never a list of its features
(`timber-dev-speaks-to-the-lead-who-answers-for-every-release@9bd8eb6074fa`).
The narrative `timber-dev-says-what-timber-solves-for-a-teams-lead@7f9334c2e46b`
shows the page, section by section, from its mockup in blueprints,
`design/research/2026-12-12-timber-dev-landing.html` at `c3a03c52`. The
start page today is a list of timber's features: one store with three
jobs, what it never does, the surfaces, its first user, under a tagline
that says what timber delivers.

## What Changes

- **The start page speaks to the lead.** Its hero holds the promise, `Own
  release safety without watching every merge.`, and the decision's
  subhead, with one release as timber records it beside them. Then the
  three questions that come to the lead, then one section for each thing
  it solves, each with a small record or command of timber's: know what
  runs where, and who let it out; agents write code, and releases still
  need a person; fast by default, careful where it counts; audit
  questions answered with an export; revoke once; no lock-in. Then the
  tools the lead keeps, timber with no cloud on one machine, one call to
  start, and that timber is part of Boomdrive.
- **The hero's calls are `Get started` and `See pricing`.** They lead to
  the cloud's sign-up and pricing at `app.timber.dev`, as the hero's
  `Sign up` and `Pricing` do now. The header of every page keeps
  `Pricing` and `Sign up`. The page holds no price, plan or limit, and
  names no client.
- **The features move to the documentation's first page.** The start
  page's words of today, and the drawing of the pipeline under its hero,
  become `/overview/`, which the sidebar lists first and the start page
  links.
- **The check of the built pages holds the start page to the decision.**
  `site:test` finds a fault where the start page's `h1` is not the
  promise, where its headings lack one of the six things it solves or
  hold them out of order, or where its hero lacks `Get started` or `See
  pricing` at the cloud's addresses.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `site`: the start page's hero leads to the cloud by `Get started` and
  `See pricing`; the start page speaks to the lead, with the promise and
  the six things it solves in order; the documentation starts at
  `/overview/`; and the live check of the served start page finds the
  new kind of fault too.

## Impact

- `site/src/content/docs/index.mdx`, the start page: new words, its body
  the landing's sections.
- New `site/src/components/landing/`: one Astro component for each
  section of the page, the hero's record, and their stylesheet, kept
  apart from the documentation's components.
- `site/src/components/Hero.astro`: the start page's hero, with the
  record in place of the pipeline's drawing.
- New `site/src/content/docs/overview.mdx`, with the start page's words
  of today and the pipeline's drawing, `site/src/diagrams/hero.ts`.
- `site/astro.config.mjs`'s sidebar; `site/scripts/pages.mjs` and
  `site/scripts/pages.test.mjs`; `site/README.md`.
- One decision proposed to Boom, for where timber's features are read.
- No crate, no clause of the statement, no new dependency, no new file
  type. The deploy of the site does not change.

## Out of scope

- The questions that help a team choose one of the three routes,
  Boomdrive, timber's tools with timber's cloud, or timber open source
  (`timber-devs-sign-up-helps-a-team-choose-one-of-three-routes@2b956593e969`).
  This page shows each route's first step, in its close and its foot, and
  asks no question. The questions wait on a later change of the start
  page and of the cloud's sign-up, which boomdrive-cloud keeps.
- The family's header, banner and footer, which `@agentplot/site-theme`
  draws at the commit `site/package.json` pins. That commit's footer
  names the family "The Flywheel family"; site-theme's newest commit
  names it "The Boomdrive family". This page says that timber is part of
  Boomdrive in its own foot. The family's footer waits on a change of
  this site's pin of site-theme.
- The commands and the policy file the page shows are timber's design,
  as the mockup draws them, and the theme's banner says on every page
  that timber is designed, not built. Building `timber init`, `timber
  export` and the gate's `policy` key is the work of their own changes.
