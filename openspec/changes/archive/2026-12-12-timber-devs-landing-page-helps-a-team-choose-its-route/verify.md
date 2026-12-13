# Verify

The change holds. The checks pass, every task is done, the change is
valid, and the work meets each requirement and scenario of its spec
that can be read before the deploy.

The branch `change/timber-devs-landing-page-helps-a-team-choose-its-route`
was read at `5c243741`, cut from `bolt/timber-dev-says-what-timber-solves`
at `6bea095`.

## The checks

`sluice exec bolt/timber-dev-says-what-timber-solves`, run once with no
command, ran the checks that the branch's changes since `6bea095` affect,
and passed:

| task | outcome |
|---|---|
| `root:format` | passed: 512 files, none changed |
| `root:lint-biome` | passed: 34 files, one info, the deprecation of `linter.rules.recommended` in `biome.json` |

The gate requires `#check-static` alone. `site` has no task of that tag,
so only the root's tasks ran for the site's files.

## OpenSpec

- `openspec instructions apply --change timber-devs-landing-page-helps-a-team-choose-its-route --json`:
  state `all_done`. Its 13 tasks, 1.1 to 4.1, are each done.
- `openspec validate timber-devs-landing-page-helps-a-team-choose-its-route --strict`:
  `Change 'timber-devs-landing-page-helps-a-team-choose-its-route' is valid`.

## The requirements

The built pages were read in `site/dist/` with `site/scripts/pages.mjs`'s
`faults`, without a new build. The build is from after `64e70c72`, and no
file under `site/src`, `site/public`, `astro.config.mjs`, `package.json`
or `bun.lock` changes after it. The 19 pages hold no fault of any kind.
`routeFor` was read from `routes.ts` for each of the eight sets of
answers and with each question left out.

### The start page shows three routes, each one click away

- **The built start page holds the three routes**: met. The section
  `#routes` of `dist/index.html` holds `boomdrive`, `timber-cloud` and
  `open-source` in that order. `boomdrive` links `Sign up for Boomdrive`
  to `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`.
  `timber-cloud` links `Sign up for timber` to
  `https://app.timber.dev/auth/sign-in` and `Download timber` to
  `https://github.com/boomdrivedev/timber/releases/latest`. `open-source`
  links `Download timber` to that release and shows `timber init`. The
  test `holds the start page's routes` reads every page of `dist/`.
- **A start page that lacks a route**: met. `a start page that lacks a
  route is routes, naming it` expects one `routes` fault that names
  `index.html` and `open-source`.
- **A route whose first step leads elsewhere**: met. `a route whose
  first step leads elsewhere is routes, naming the call` expects one
  `routes` fault that names `index.html` and `Sign up for Boomdrive`.
- **Another page has no routes**: met. `another page has no routes`
  reads `how-it-works/index.html` with no `#routes` and finds no fault.
- Only `site/src/app.ts` names each address. No other file under
  `site/src` or `astro.config.mjs` names `app.boomdrive.dev`,
  `app.timber.dev` or the release. `targets.mdx` names a GitHub API path
  `releases/latest`, which is no link of the site. `routes.ts` and
  `pages.mjs` import the addresses from `app.ts`. The tests write them
  out, so a wrong address in `app.ts` fails them.

### Three questions ask for the route

- **The built start page holds the three questions**: met. The radio
  inputs inside `#routes` are `hosts` `one` and `several`, `family` `yes`
  and `no`, and `cloud` `yes` and `no`, each in a `fieldset` with its
  `legend`.
- **A start page that lacks a question**: met. `a start page that lacks
  a question is routes, naming it` expects one `routes` fault that names
  `index.html` and `cloud`.

### The answers name the route that fits

- **No cloud names timber open source**: met. Each of the four sets of
  answers with `cloud` `no` gives `open-source`.
- **The family names Boomdrive**: met. `cloud` `yes` and `family` `yes`
  give `boomdrive` with `hosts` `one` and `several`.
- **Several hosts with timber alone name timber's cloud**: met.
  `several`, `no`, `yes` gives `timber-cloud`.
- **One machine with timber alone names timber open source**: met.
  `one`, `no`, `yes` gives `open-source`.
- **An unanswered question names no route**: met. Each question left
  out gives `undefined`.
- `scripts/routes.test.mjs` holds the five scenarios, a reason for each
  of the eight sets of answers, and each route's calls.
- The page marks the route: the script of `Routes.astro`, inlined in
  `dist/index.html`, sets `data-fits` and shows `Fits your answers` on
  the route the rule names, writes `<name> fits your answers. <why>`
  into the `output`, and clears every mark while the rule names none. It
  changes no link. It runs once on load too, so answers a browser
  restores mark their route.
- The rule is the proposed decision
  `timber-dev-names-a-route-by-the-cloud-then-the-family-then-the-hosts`
  (task 1.4), in Boom at `cd96688f587a`, from
  `timber-devs-sign-up-helps-a-team-choose-one-of-three-routes@2b956593e969`.
  It is not yet accepted.

### The served start page's routes lead to their first steps

- **Boomdrive's sign-up and the download answer**: met in the code.
  `site/live/site.test.mjs`'s `each route's first step answers` reads
  the served start page, finds the `href` of `Sign up for Boomdrive` and
  of `Download timber` inside `#routes`, asks each with no redirect, and
  fails on a status of `400` or more, naming the address. It was not
  run here. It passes only once the Pages workflow deploys the routes.

### timber.dev serves the site

- **The apex serves the start page**: met in the code.
  `timber.dev serves the start page` expects no fault of any kind from
  `faults("index.html", …)`, so the kind `routes` is in it. It was not
  run here, for the same reason.
- **Every other address leads to the apex**: unchanged by this change.

## Notes

- The close's paragraph links `Answer three questions` and the foot's
  `Product` list links `Choose a route`, both to `#routes`. The built
  start page holds two links to `#routes`.
- `landing.css` adds its rules under `.landing .choose` alone, its
  `@media` rule among them, and defines no custom property.
- The screenshots of tasks 3.2 and 3.6 were not taken again here.
- The work that stays after the archive is in `tasks.md`'s "Workflow
  follow-up": `site:live` after the deploy, the cloud's sign-up helping a
  team choose its route, and the self-hosting guide's words about a
  hosted timber.
