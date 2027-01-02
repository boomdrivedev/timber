# The site

timber's site at https://timber.dev, an
[Astro](https://astro.build) site with [Starlight](https://starlight.astro.build).
It is the component `site` of timber's policy: `site:release` packs the
pages into `timber-site.tar.gz`, which main's gate builds on the pool (off
since 28 December 2026, until GitHub's jobs run again), and
timber's apply of the installation `live`, in `.github/workflows/timber.yml`,
deploys each version that `beta` takes to the Worker `timber-site`
through timber's `cloudflare_workers`. `wrangler.jsonc` names the Worker
and its two custom domains, `timber.dev` and `www.timber.dev`, which
serve the same pages; each page names its canonical address at
`https://timber.dev`.

```sh
devenv shell -- site-dev                      # http://localhost:4321/
devenv shell -- moon run site:build           # dist/, with every internal link checked
devenv shell -- moon run site:test            # the build's pages: address, links, no price
devenv shell -- moon run site:release         # timber-site.tar.gz, the archive timber publishes
devenv shell -- moon run site:live            # what a reader of timber.dev gets; needs the network
devenv shell -- bash -c 'cd site && bun run shots <dir>'   # screenshots, after a build
```

## Where the pages live

`src/content/docs/`, one file per page, in the sidebar `astro.config.mjs`
lists: the overview (`overview.mdx`), the sidebar's first page, which
holds what timber is and does, how it works, how it fits, the guides
(`guides/self-hosting.mdx`, and `guides/integrations/`, one page per kind
of thing timber binds, listed in the sidebar by their `order`), the
reference (`reference/errors.mdx`, the kinds of an error and the exit
codes), the design and the roadmap. The start page (`index.mdx`), which the
header's mark leads to and no sidebar lists, speaks to a team's lead and
says what timber solves for them.

## Pricing and sign-up

Every page's header links `Pricing` and `Sign up`, and the start page's
hero links `Get started` and `See pricing`, to timber's pricing and
sign-up in the cloud, at `app.timber.dev`. The start page's section
`routes` shows the three routes a team can take timber by, each one click
away: Boomdrive's sign-up, timber's sign-up and the download, timber's
latest GitHub release. It asks three questions and marks the route that
the rule of `routes.ts` names from the answers. The site holds no price,
plan or limit: it leads a reader to what timber costs only by those links.
`site:test` checks each page the build wrote: its address under
https://timber.dev, the two links in its header and the two in the start
page's hero, the start page's story, its promise as its one `h1` and the
six things it solves as `h2`s in order, the start page's routes and their
questions, the kinds of an error and the exit codes in the tables of the
errors page, no amount of money in its words outside its code, and no
address at `github.io` of the family's old sites or link to eddy's site,
which does not answer yet. It tests the rule that
names a route against every set of answers.

## The look and the diagram

The family's header, footer and diagram are `@agentplot/site-theme`'s,
taken from GitHub at the commit `package.json` names.

| file | what |
|---|---|
| `src/styles/diagrams.css` | the diagram's palette, the only colours it draws with: the family's tokens, timber's accent, `--ap-accent`, the theme's ok colour for a landing, and its warning colour for a version a policy refuses |
| `src/diagrams/installations.ts` | how it works, still: a channel moves and the installations that follow it converge, one on its own, one waiting on an approver, one pulling, each reporting what it runs |
| `src/diagrams/pipeline.ts` | the overview, still: the pipeline from the landing to the installations, the artifact with its referrers and the channels in a store the user owns |
| `src/components/Hero.astro` | the start page's hero: the page's title above the promise, the subhead, Get started and See pricing to the cloud, `timber init` with no account, and the release record beside them |
| `src/components/landing/` | the start page's sections, its release record (`Record.astro`) and their stylesheet (`landing.css`), kept together, apart from the documentation's components, so the landing can be lifted out to a site of its own; `routes.ts` holds the three routes, the questions and the rule that names one, which `Routes.astro` draws and `scripts/routes.test.mjs` tests |
| `src/components/Figure.astro` | a diagram drawn wide and tall, the tall one on a phone |
| `src/components/Header.astro` | the family's header, with eddy named and not linked until its site answers |
| `src/components/SocialIcons.astro` | the header's Pricing and Sign up, then Starlight's GitHub icon, on every page |
| `src/app.ts` | the addresses a reader leaves the site by, the one place that names them: timber's pricing and sign-up in the cloud, Boomdrive's sign-up (`boomdriveSignUp`) and the download (`download`), timber's latest GitHub release; the header's links, the start page's hero, routes and close, and the check of the built pages read them there |
| `scripts/pages.mjs` | the faults of one built page, which `scripts/pages.test.mjs` finds in every page of `dist/` for `site:test` |
| `scripts/shots.mjs` | screenshots of every page at 1280 and 390 pixels in both themes, and the `routes` shot: the start page's section `routes` with answers chosen |

The diagram makes one claim, that the bytes that passed the gate are the
bytes that run, and is drawn still: it shows a shape, not a mechanism in
motion. Change it in its own file; the wide and tall layouts share the
same text.
