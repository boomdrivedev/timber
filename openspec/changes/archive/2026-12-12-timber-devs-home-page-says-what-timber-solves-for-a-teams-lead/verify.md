# Verify

The change holds. The checks pass, every task is done, the change is
valid, and the work meets each requirement and scenario of its spec
that can be read before the deploy.

The branch `change/timber-devs-home-page-says-what-timber-solves-for-a-teams-lead`
was read at `a3bd7098`, cut from `bolt/timber-dev-says-what-timber-solves`
at `8fd95c4`.

## The checks

`sluice exec bolt/timber-dev-says-what-timber-solves`, run once with no
command, ran the checks that the branch's changes since `8fd95c4` affect,
and passed:

| task | outcome |
|---|---|
| `root:format` | passed: 509 files, none changed |
| `root:lint-biome` | passed: 32 files, one info, the deprecation of `linter.rules.recommended` in `biome.json` |

The gate requires `#check-static` alone. `site` has no task of that tag,
so only the root's tasks ran for the site's files.

## OpenSpec

- `openspec instructions apply --change timber-devs-home-page-says-what-timber-solves-for-a-teams-lead --json`:
  state `all_done`. Its 17 tasks, 1.1 to 3.7, are each done.
- `openspec validate timber-devs-home-page-says-what-timber-solves-for-a-teams-lead --strict`:
  `Change 'timber-devs-home-page-says-what-timber-solves-for-a-teams-lead' is valid`.

## The requirements

The built pages were read in `site/dist/` with `site/scripts/pages.mjs`'s
`faults`, without a new build. The build was from before `a3bd7098`, which
changes only `landing.css` and `tasks.md`, so the pages' headings and links
are the same. The 19 pages hold no fault of any kind.

### Every page links to the cloud's pricing and sign-up

- **Every page's header**: met. No page has a `header` fault.
- **The start page's hero**: met. The hero's `.actions` hold
  `Get started` to `https://app.timber.dev/auth/sign-in` and
  `See pricing` to `https://app.timber.dev/pricing`, from `src/app.ts`.
- **A hero with the header's words**: met. In `pages.test.mjs`,
  `a hero with the header's words is a hero` gives one `hero` fault
  that names `index.html`.
- Only `src/app.ts` names each address. No other file under `site/src`
  or in `astro.config.mjs` names `app.timber.dev`. `NoCloud` and `Close`
  get the cloud's host from `signUp`.

### timber.dev serves the site

- **The apex serves the start page** and **Every other address leads to
  the apex**: met in the code. `site/live/site.test.mjs` expects no fault
  of any kind, so the kind `story` is in it. The test runs after the
  Pages workflow deploys the page, as the design's risk says. It was not
  run here.

### The start page speaks to the lead who answers for every release

- **The built start page holds the promise**: met. The one `h1` is
  `Own release safety without watching every merge.`
- **A start page with another headline**: met. `a start page whose h1 is
  not the promise is a story` expects one `story` fault that names
  `index.html` and the promise.
- **Another page's headline**: met. `another page's headings are no
  story` reads `how-it-works/index.html` with the `h1` `How it works`.
- The page sells what timber solves, not its features. The features are
  on `/overview/`. The proposed decision
  `timbers-features-are-read-on-the-sites-overview` (task 1.5) is in Boom
  and is not yet accepted.

### The start page answers what the lead answers for, in order

- **The built start page holds the six in order**: met. The `h2`s of
  `dist/index.html` are `Why`'s heading, the six in the spec's order, and
  then `WorksWith`, `NoCloud` and `Close`.
- **A start page that lacks one**: met. `a start page that lacks one of
  the six is a story, naming it` checks
  `Audit questions, answered with an export.`
- **A start page that holds them out of order**: met. `a start page
  with the six out of order is a story` puts `No lock-in. Your history
  stays yours.` first.
- Each section shows a record or a command of timber's:
  `timber status api` (Visibility), `timber promote` (People), the two
  `.config/timber.toml` policies (Pace), `timber export` and
  `timber verify` (Evidence), the revoked key's drawing (Offboarding),
  and `timber verify history.tar` (Ownership).

### The documentation starts at its overview

- **The overview and its link**: met. `dist/overview/index.html` exists,
  and the start page links `/overview/` (`Documentation`, in the page's
  foot). The overview has the start page's sections from `8fd95c4`: `One
  store, three jobs`, `What it never does`, `Where you meet it` and `Its
  first user`. The pipeline's drawing comes before them.
- **The sidebar lists it first**: met. The first link of
  `how-it-works/index.html`'s `nav.sidebar` is `/overview/`.

## Notes

- The `hero` fault reads every `.actions` on the start page. `Close` has
  `.actions` too, so if the hero lost its calls, the check would still
  find `Get started` and `See pricing` in `Close`. The hero has both calls
  now, and task 2.1 tells the check to read `.actions`.
- The work that stays after the archive is in `tasks.md`'s "Workflow
  follow-up": `site:live` after the deploy, the pin of
  `@agentplot/site-theme` for "The Boomdrive family", and the questions
  for the three routes.
