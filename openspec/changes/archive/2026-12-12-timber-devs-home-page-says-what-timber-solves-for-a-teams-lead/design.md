# Design

## Context

The start page, `site/src/content/docs/index.mdx`, is a Starlight page
with `template: splash`. `site/src/components/Hero.astro` overrides
Starlight's hero: on the start page it draws the title, the tagline, the
page's actions, then `Pricing` and `Sign up` from `src/app.ts`, and the
pipeline's drawing, `src/diagrams/hero.ts`. The family's header, banner
and footer are `@agentplot/site-theme`'s, and the header's `Pricing` and
`Sign up` are `src/components/SocialIcons.astro`'s. The sidebar's first
entry, `Start`, links `/`.

`site/scripts/pages.mjs` gives the faults of one built page, of the kinds
`address`, `header`, `hero` and `price`; `site/scripts/pages.test.mjs`
runs it on small pages written in the test (`faults`) and on every page
under `dist/` (`the built site`), for `site:test`. `site/live/site.test.mjs`
runs it on the page that `https://timber.dev/` serves and expects no
fault of any kind.

The page to build is the mockup in blueprints,
`design/research/2026-12-12-timber-dev-landing.html` at `c3a03c52`, which
the decision `timber-dev-speaks-to-the-lead-who-answers-for-every-release@9bd8eb6074fa`
names as its origin and the narrative
`timber-dev-says-what-timber-solves-for-a-teams-lead@7f9334c2e46b` shows
in four images. Read it with
`git -C ~/.local/share/boomdrive/repositories/boomdrivedev/blueprints/blueprints.git show c3a03c52:design/research/2026-12-12-timber-dev-landing.html`.
It draws with the family theme's tokens and timber's accent, and the
theme's tokens are already on every page of the site.

## Goals / Non-Goals

**Goals:**

- The start page is the mockup's page, section by section, in the site's
  frame: the family's header, banner and footer, Starlight's search and
  theme picker.
- The landing's sections are kept together, apart from the
  documentation's components, so the landing can be lifted out to a site
  of its own later without a search of the tree.
- `site:test` holds the start page to the decision's promise, its six
  headings in order, and its calls to the cloud.
- What the start page says today is kept, as the documentation's first
  page.

**Non-Goals:**

- The mockup's own header and its theme button. The family's header
  holds the site's `Pricing` and `Sign up`, and Starlight's theme picker
  sets the theme.
- A check of each word of the page. The check holds the promise and the
  six headings, which the decision gives word for word; the rest of the
  page's words are the mockup's, held by review.
- Building what the page shows. See the proposal's Out of scope.

## Decisions

1. **The landing is a folder of Astro components that the start page
   renders.** `site/src/components/landing/` holds one component for each
   section of the mockup below the hero (`Why`, `Visibility`, `People`,
   `Pace`, `Evidence`, `Offboarding`, `Ownership`, `WorksWith`,
   `NoCloud`, `Close`), `Record.astro`, the hero's release record, and
   `Landing.astro`, which renders the sections in that order. Their
   stylesheet is `landing/landing.css`, which `Landing.astro` and
   `Record.astro` import, so only the start page loads it. The body of
   `index.mdx` is `<Landing />` alone, in an element of the class
   `not-content`, so Starlight's styles of Markdown leave the sections
   alone, and no heading takes Starlight's anchor link and its words.
   - Not taken: the sections as Markdown in `index.mdx`. Starlight's
     content styles change the mockup's layout, and each heading takes an
     anchor link whose words the check of the headings would read.
   - Not taken: a page of its own outside Starlight, at
     `src/pages/index.astro`. Starlight owns `/` for `index.mdx`, and the
     page would need its own header, banner and footer, which the check
     of every page's header reads.

2. **The hero is the mockup's hero.** On the start page, `Hero.astro`
   draws the line above the headline, `Signed releases for engineering
   teams`; the one `h1`, `hero.title` of `index.mdx`, the promise; the
   subhead, `hero.tagline`, the decision's words; the calls, `Get
   started` to `signUp` with the right arrow and `See pricing` to
   `pricing`, both of `src/app.ts`, in an element of the class `actions`,
   whose links' words are those words alone; the line `Or try it on one
   machine with no account:` with `timber init` as code; and
   `landing/Record.astro` beside them, one release as timber records it,
   with the five rows and the `timber verify` line the mockup draws.
   `index.mdx` names its `title`, `Signed releases for engineering
   teams`, its `description`, the mockup's, `template: splash` and
   `hero.title` and `hero.tagline`, and no actions: the addresses stay
   named in `src/app.ts` alone. Every other page keeps Starlight's hero.
   - Not taken: `Pricing` and `Sign up` as the hero's calls. The
     narrative's hero holds the calls to get started and to see pricing,
     and the header of every page keeps `Pricing` and `Sign up`.

3. **The page's words, records and commands are the mockup's.** The
   decision accepted the mockup, and the narrative shows it. The records
   and commands are timber's design as the mockup draws it: `timber
   status`, `timber promote`, `timber export`, `timber verify`, `timber
   init`, and the policy file's `require`, `policy` and `approvers`
   (`every-tools-policy-spells-a-gate-with-require-policy-and-approvers`).
   The theme's banner says on every page that timber is designed, not
   built. The approvers are roles, `payments-lead` and `sre-oncall`, and
   the machines are a team's, `prod-eu` and `qa-mac-07`: no client and
   no private person (`public-design-names-no-client`). A number in a
   record or a command's output is the example's, and claims no
   measurement (`the-site-names-no-client-and-measures-only-our-own-work`).
   The page shows no testimonial, no customer's logo and no count of
   customers. The tools in `WorksWith` are named in words, not logos.
   - Not taken: each command and file in the syntax the specs give
     today. `command-line` has no `init` and no `export`, and
     `policy-file` still spells a channel's gate with `on_each_publish`
     and `bound_to`, so the page would mix the design with the specs of
     today, against the mockup the person accepted.

4. **The page holds no price and names the cloud only by what it gives.**
   `NoCloud` says what timber does on one machine and what the team gets
   at `app.timber.dev`, as the mockup does, naming no plan, tier, price
   or limit. This relies on `nothing-commercial@067e2af79d02`, whose
   breaks name a plan, a tier, a price or a customer, and which lets a
   product's site lead to its pricing and sign-up; and on
   `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing@c0b331e5e599`.
   The foot of the page, the mockup's footer, is the last part of
   `Close`, above the family's footer: timber's line, `Why timber` and
   `No cloud` (`#why`, `#no-cloud`), `Pricing` and `Sign in` from
   `src/app.ts`, then `Documentation` (`/overview/`), `Source` and
   `Design book`, then `Part of Boomdrive` with its line and
   `boomdrive.dev`. `Documentation` is the one word the mockup does not
   hold: the splash page has no sidebar, and a phone shows no menu, so
   the documentation is reached from the page.

5. **The overview keeps the start page's words of today.**
   `site/src/content/docs/overview.mdx`, titled `Overview`, holds the
   start page's tagline of today as its first paragraph, the pipeline's
   drawing under it by `Figure`, then the sections of today's start page
   unchanged. `src/diagrams/hero.ts` becomes `src/diagrams/pipeline.ts`,
   its function `pipelineSvg`, since it no longer draws a hero. The
   sidebar's first entry is `Overview`, `/overview/`, in place of
   `Start`; the header's mark leads to `/`. A decision for timber is
   proposed to Boom: what timber is and does is read on the overview,
   and the start page says what it solves.
   - Not taken: dropping those words. A reader who wants the features
     reads timber's documentation, as the decision's consequences say,
     and these words are its only summary.

6. **The check of the start page is a fault of a new kind, `story`.**
   `faults` of `pages.mjs`, for `index.html` alone, reads the words of
   each `h1` and `h2`, their spaces collapsed and `’` read as `'`. It
   finds a `story` fault, naming the page and the promise, where the page
   does not hold one `h1` whose words are the promise; and one naming the
   page and the heading, for the first of the six headings that the
   `h2`s do not hold in order after the one before it. `pages.mjs`
   writes the promise and the six headings out, as the decision gives
   them, and reads none of them from the components, so the page's words
   cannot stray from the decision and pass. The `hero` fault reads `Get
   started` and `See pricing` in place of `Pricing` and `Sign up`.
   `the built site` adds a test for each new requirement. The live check
   needs no change: it expects no fault of any kind.

7. **The landing's styles are the mockup's, on the family's tokens.**
   `landing.css` takes the mockup's rules for the sections, the record,
   the terminals and the figures. It defines the mockup's own tokens
   (`--card`, `--well`, `--term`, the soft and line mixes of the accent
   and of the ok colour) on the landing's root and on the hero's record,
   from the family's `--ap-*` tokens, and redefines no `--ap-*` token and
   no Starlight variable for any other page. The sections lay out at the
   mockup's widths, up to `72rem`, at 1280 pixels, and in one column with
   no sideways scroll at 390 pixels, in both themes. Biome formats and
   lints the stylesheet, as it does `src/styles/`, and treefmt's exclude
   of `site/**/*.astro` covers the new components, as it covers every
   component of the site: the folder needs no new setting.

## Risks / Trade-offs

- [The live check fails until the page is deployed] `site:live` reads
  the served page, which lacks `Get started`, `See pricing` and the
  story until this change lands and the Pages workflow deploys it. →
  Run `site:live` after the deploy, as its spec says, never before.
- [The page shows commands that timber does not yet have] A reader may
  try `timber init` today. → The theme's banner says on every page that
  timber is designed, not built, and the commands are the design's.
- [The check holds only the headings] A section's body can drift from
  the mockup with no fault. → The task that lays out the sections
  compares the start page's screenshots with the mockup.
- [The page's examples age as the design moves] A later decision can
  change a command or a key the page shows. → The change that makes it
  changes the start page in the same branch, as every page of the site.
