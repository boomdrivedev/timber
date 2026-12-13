# Design

## Context

The start page, `site/src/content/docs/index.mdx`, renders
`site/src/components/landing/Landing.astro` under the hero, inside an
element of the class `not-content`. `Landing.astro` renders the landing's
sections in the mockup's order, ending `WorksWith`, `NoCloud` and
`Close`; their one stylesheet is `landing/landing.css`, whose rules sit
under `.landing` and whose own tokens (`--card`, `--well`,
`--accent-soft`, `--accent-line`, `--bd-accent` for Boomdrive's accent)
come from the family's `--ap-*` tokens. The landing is kept apart from
the documentation's components, so it can be lifted out to a site of its
own.

`site/src/app.ts` is the one place of the site that names the cloud's
addresses: `pricing` and `signUp`, `https://app.timber.dev/auth/sign-in`.
The cloud reads that link as timber's sign-up, whatever it names, and
`/auth/sign-in?product=boomdrive` at `app.boomdrive.dev` as Boomdrive's,
the link boomdrive.dev's own header holds (boomdrive-cloud's README,
"Linking to sign-up"). timber's GitHub release follows its stable with
the binaries the gate built (`timbers-own-github-release-follows-its-stable`),
so `https://github.com/boomdrivedev/timber/releases/latest` always leads
to timber's newest download.

`site/scripts/pages.mjs` gives the faults of one built page, of the kinds
`address`, `header`, `hero`, `price` and `story`; it writes the start
page's promise and headings out, as the decision gives them, and reads
none of them from the components. `site/scripts/pages.test.mjs` runs it
on small pages (`faults`) and on every page of `dist/` (`the built
site`), for `site:test`, which runs `bun test scripts/`.
`site/live/site.test.mjs` runs it on the page `https://timber.dev/`
serves and expects no fault of any kind.

The decision is `timber-devs-sign-up-helps-a-team-choose-one-of-three-routes@2b956593e969`.
It leaves the questions to the design: "such as how many hosts it runs
and whether it wants the rest of the family".

## Goals / Non-Goals

**Goals:**

- A lead who reads to the bottom of the start page answers three
  questions and sees the route that fits, with why, and can take any of
  the three by one click whatever they answered.
- The rule that names a route is one function, held by the site's tests
  to every answer, and the page's routes and questions are held by the
  check of the built pages.
- Each address the routes lead to is named in `src/app.ts` alone.

**Non-Goals:**

- A check of the marking in a browser. The rule's tests hold what route
  each answer names, and the screenshots hold how the marked route is
  drawn; `site:test` runs no browser.
- Keeping the answers. The page forgets them on leaving; the sign-up
  keeps the route by the product its link names (see the proposal's Out
  of scope).
- A mockup. No mockup of this section was accepted; the section takes
  the landing's look, its eyebrow, its `sents` headings, its cards and
  its buttons, and the task that draws it compares it with the sections
  around it.

## Decisions

1. **The routes and the rule are one module, `landing/routes.ts`.** It
   exports `routes`, the three routes in order, each with its `id`
   (`boomdrive`, `timber-cloud`, `open-source`), its `name`, what it
   `gives`, its first `step` in words, and its `calls`, each a link's
   words and address from `src/app.ts`; and `routeFor(answers)`, the
   rule, which takes `{ hosts, family, cloud }`, each `undefined` until
   answered, and gives `{ route, why }` or `undefined`. `Routes.astro`
   renders the routes from it, the section's script imports `routeFor`
   from it, and `site/scripts/routes.test.mjs` tests it.
   - Not taken: the rule written as CSS, radio inputs and `:has()`
     selectors that mark a route with no script. No test can read a rule
     written as selectors, and the spec holds the rule to every answer.
   - Not taken: the routes written out in `Routes.astro` and again in the
     script. Two copies of a route's name would drift.

2. **Three questions, two answers each, read in one order.** `hosts`,
   "Where does your team's work run?", `one` ("On one machine") or
   `several` ("Across several hosts"); `family`, "Do you want the rest of
   the Boomdrive family with timber?", with the line "The merge queue,
   your agents' places and the runner, in one account.", `yes` ("Yes, the
   whole family") or `no` ("timber alone"); `cloud`, "May your records
   live in a cloud?", `yes` ("Yes") or `no` ("No, only on our own
   hosts"). The rule reads them in the spec's order, each `why` the line
   the page says:
   - `cloud` `no` names `open-source`: "Every record stays on your own
     hosts: timber needs no cloud." Boomdrive's route starts with its
     sign-up in the cloud, and the family's tools meet across hosts only
     through it (`a-store-syncs-only-through-boomdrive-cloud`), so a team
     that keeps every record on its own hosts takes timber open source,
     whatever else it answers.
   - else `family` `yes` names `boomdrive`: "The family's tools work
     together across your hosts, in one account."
   - else `hosts` `several` names `timber-cloud`: "One ledger for the
     team across your hosts, with timber alone."
   - else `open-source`: "Start on one machine with `timber init`, and
     add the team's cloud when you're ready." This is what the section
     `No cloud` above it says, and a team on timber alone can move later
     with its records.
   - Not taken: one machine with timber alone and a cloud allowed naming
     `timber-cloud`. On one machine the cloud adds nothing timber needs
     yet, and the page would push a team into a sign-up it can make
     later.
   - Not taken: a third answer, "not sure". With two answers each, the
     rule is total over eight cases, and every route stays one click
     away for a lead who will not answer.
   A decision for timber and boomdrive-cloud is proposed to Boom for the
   questions and the rule, sourced from the decision this change builds,
   whose deciders leave the questions to the design.

3. **The section is `Routes.astro`, between `NoCloud` and `Close`.** It
   is a `section` with the `id` `routes` and the class `choose`,
   labelled by its `h2`: the eyebrow `Choose your route`; the `h2`, in
   `sents` spans, `Three ways to run timber.` `Pick the one that fits
   your team.`; a line, "Answer three questions and the page names the
   route that fits. Every route stays one click away, whatever you
   answer." Then a `form` of the class `questions`, with no action and
   no submit, holding one `fieldset` for each question, its `legend` the
   question, each answer a `label` around an `input` of the type `radio`
   whose `name` and `value` are the spec's. Then an `output`, with
   `aria-live="polite"`, which says "Answer the three questions, or take
   any route below." until the rule names a route. Then an `ol` of the
   class `routes`, one `li` of the class `route` for each route, whose
   `data-route` is its `id`: its `h3` the name, a `p` of what it gives,
   a `p` of its first step, a `p` of the class `fits` with the
   `hidden` attribute and the words `Fits your answers`, and its calls:
   - `boomdrive`, "Boomdrive": "timber with the rest of the Boomdrive
     family, working together across your hosts: the drive's work, its
     releases and timber's records in one account." First step: "Sign
     up for Boomdrive." Call: `Sign up for Boomdrive` to
     `boomdriveSignUp`. Its name carries Boomdrive's accent,
     `--bd-accent`.
   - `timber-cloud`, "timber with timber's cloud": "timber's tools with
     timber's cloud alone and no other tool of the family: one ledger
     for the organization, approvals and revocations from your phone,
     and a console of every channel and installation." First step:
     "Sign up for timber, then download timber." Calls: `Sign up for
     timber` to `signUp`, then `Download timber` to `download`.
   - `open-source`, "timber open source": "timber on your own hosts with
     no cloud: `timber init` makes your trust domain, its first key your
     own security key." First step: "Download timber and run `timber
     init`." Call: `Download timber` to `download`, then `timber init`
     as code.
   Each route's first call is a Starlight `LinkButton` in an element of
   the class `calls`, never of the class `actions`, which the check of
   the hero reads; a second call is a secondary `LinkButton`. Under the
   list, a line: "Start with timber alone and move to Boomdrive later:
   your records come with you."
   (`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`,
   `timber-dev-is-a-way-into-the-same-cloud`). The words name no plan,
   tier, price or limit (`nothing-commercial`,
   `each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).
   - Not taken: the routes in the hero, or `Get started` leading to
     `#routes`. The hero's calls are the spec's and the accepted
     mockup's, and the lead meets the routes after reading what timber
     solves.
   - Not taken: the routes in place of the close. The close is the
     mockup's, with the page's foot.

4. **A small script marks the route.** `Routes.astro`'s `<script>`,
   which Astro bundles as a module, imports `routeFor` and `routes`. On
   each `change` of the form it reads the three answers by `FormData`
   and asks the rule. Where the rule names a route, it sets `data-fits`
   on that route's `li` and on no other, shows that route's `fits`, and
   writes "<name> fits your answers. <why>" into the `output`; where it
   names none, it clears every mark and writes the first words again.
   No link changes. With no script, the routes stand with their calls
   and the questions name nothing.

5. **`src/app.ts` names the routes' two new addresses.**
   `boomdriveSignUp`, `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`,
   and `download`, `https://github.com/boomdrivedev/timber/releases/latest`,
   beside `pricing` and `signUp`. Its head comment says it names every
   address the site leads a reader out to for a route: the cloud's
   pricing and sign-up, for timber and for Boomdrive, and timber's
   download.
   - Not taken: Boomdrive's sign-up with no product. The cloud reads it
     as Boomdrive's at `app.boomdrive.dev` too, but naming the product,
     as boomdrive.dev does, keeps the route whatever address serves it.
   - Not taken: the flake, or a page of the site, as the download. The
     GitHub release holds the binaries for each platform the gate
     builds and follows timber's stable.

6. **The check of the routes is a fault of a new kind, `routes`.**
   `faults` of `pages.mjs`, for `index.html` alone, reads each element
   with a `data-route` inside `#routes`, in order, each link inside it
   with its words, and each radio `input` inside `#routes` with its
   `name` and `value`. It finds a `routes` fault, naming the page and
   the route, for the first of `boomdrive`, `timber-cloud` and
   `open-source` that the routes do not hold in order after the one
   before it; one naming the page and the link's words, for each call
   of the spec that its route does not hold at its address, read from
   `src/app.ts`; and one naming the page and the question, for each of
   `hosts`, `family` and `cloud` that lacks one of its answers.
   `pages.mjs` writes the route ids, the calls' words and the questions
   out, as the spec gives them, and reads none from `routes.ts`, so the
   page cannot stray from the spec and pass. The live check needs no
   change for the kind: it expects no fault of any kind.

7. **The live check reads the routes' first steps.** A test of
   `site/live/site.test.mjs`, `each route's first step answers`, reads
   the served start page, finds the addresses of `Sign up for Boomdrive`
   and `Download timber` inside `#routes`, asks each following no
   redirect, and expects a status below `400`. timber's sign-up is
   already asked by the test of the header's `Sign up`.

8. **The close and the foot lead to the routes.** `Close.astro`'s
   paragraph ends "Not sure which? Answer three questions." with the
   words `Answer three questions` linking `#routes`. The foot's
   `Product` list holds `Choose a route` (`#routes`) after `No cloud`.

9. **The section's styles are the landing's.** `landing.css` takes
   rules under `.landing .choose` alone: the head as the other
   sections' heads; the questions in a row of three at 64rem and up and
   one column under, each answer a pill whose `input` is visually
   hidden but focusable, with a visible focus ring and a checked state
   in `--accent-soft` and `--accent-line`; the routes in a row of three
   cards at 64rem and up and one column under; a route with
   `data-fits` drawn in `--accent-line` and `--accent-soft`, its `fits`
   as the landing's `chip acc`. No `--ap-*` token and no Starlight
   variable is defined. At 390 pixels, in both themes, nothing scrolls
   sideways. The new files are of the types the folder already holds,
   under treefmt, Biome and `site:build`'s and `site:test`'s inputs, so
   no setting changes; `site:test`'s inputs name the new test file.

## Risks / Trade-offs

- [The live check fails until the page is deployed] `site:live` reads
  the served page, which lacks the routes until this change lands and
  the Pages workflow deploys it. → Run `site:live` after the deploy, as
  its spec says, never before.
- [The rule's line can outrun the routes' cards] A route's words in
  `routes.ts` and its card are one source, but the `why` lines are
  written beside the rule. → The rule's tests check each `why` is
  non-empty, and the screenshots show the line under each answer set the
  task tries.
- [Route 3 names a command not yet built] A reader may run `timber
  init` today. → The theme's banner says on every page that timber is
  designed, not built.
- [Boomdrive's sign-up is another product's address] It changes when
  the cloud does. → It is named once, in `src/app.ts`, and `site:live`
  asks it.
- [The routes' words age as the cloud and the family change] → The
  change that moves a route changes `routes.ts` and the spec in the same
  branch, as the decision's consequences say.
