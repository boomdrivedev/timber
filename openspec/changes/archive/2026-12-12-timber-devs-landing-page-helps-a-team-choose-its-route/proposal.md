# timber.dev's landing page helps a team choose its route

## Why

A team can take timber in three ways: Boomdrive, where the family's tools
work together across hosts; timber's tools with timber's cloud alone; or
timber open source with no cloud. timber.dev's landing page and sign-up
help a team choose one of them, each with what it gives and its first
step, by questions a team's lead answers in a few words, with each route
one click away whatever the answers
(`timber-devs-sign-up-helps-a-team-choose-one-of-three-routes@2b956593e969`).
The start page names none of the three today: its hero and its close lead
to timber's sign-up and to `timber init`, and Boomdrive only in its foot.

## What Changes

- **The start page shows the three routes.** A new section, `Choose your
  route`, between `No cloud` and the close, shows Boomdrive, timber with
  timber's cloud, and timber open source, each with what it gives and its
  first step: `Sign up for Boomdrive` to Boomdrive's sign-up; `Sign up for
  timber` to timber's sign-up and `Download timber` to timber's latest
  release; `Download timber` and `timber init`. Each route's call is one
  click away, whatever the reader answers, and the page says that a team
  on timber alone can move to Boomdrive later with its records.
- **Three questions name the route that fits.** Above the routes, the
  section asks where the team's work runs, whether it wants the rest of
  the family, and whether its records may live in a cloud. Once each is
  answered, the page marks the route that fits and says why in a line.
  The rule that names it is one function of the site, which the site's
  tests hold to every answer.
- **The site names two more addresses in one place.** `src/app.ts` names
  Boomdrive's sign-up, the cloud's `/auth/sign-in?product=boomdrive` at
  `app.boomdrive.dev`, as boomdrive.dev links it, and the download,
  timber's latest GitHub release.
- **The close and the foot lead to the routes.** The close says a reader
  who is not sure can answer the three questions, and the foot links
  `Choose a route` beside `Why timber` and `No cloud`.
- **The check of the built pages holds the start page to its routes.**
  `site:test` finds a fault of a new kind, `routes`, where the start page
  lacks a route, a route's first step at its address, or one of the three
  questions. The live check reads the routes' first steps as a reader
  gets them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `site`: the start page helps a team choose one of three routes, by
  three questions and a rule the site's tests hold; the check of the
  built pages finds a `routes` fault; and the live check finds no
  `routes` fault on the served start page and reads each route's first
  step.

## Impact

- New `site/src/components/landing/routes.ts`, the three routes and the
  rule that names one from the answers, and
  `site/src/components/landing/Routes.astro`, the section, with a small
  script that marks the route.
- `site/src/components/landing/Landing.astro`, `Close.astro` and
  `landing.css`; `site/src/app.ts`.
- `site/scripts/pages.mjs` and `site/scripts/pages.test.mjs`; a new
  `site/scripts/routes.test.mjs`; `site/scripts/shots.mjs`, which
  shoots the section with answers chosen; `site/live/site.test.mjs`;
  `site/moon.yml`'s `test` inputs and its comments on `test` and `live`;
  `site/README.md`.
- One decision proposed to Boom, for the questions and the rule that
  name a route.
- No crate, no clause of the statement, no new dependency, no new file
  type and no new folder. The deploy of the site does not change.

## Out of scope

- The cloud's sign-up. The decision binds it too: it helps a team choose
  its route and keeps the route the team chose. The sign-up is
  boomdrive-cloud's, and its coaching waits on a change there. The page
  leads to it by the links the cloud already defines, whose `product`
  keeps Boomdrive or timber: `https://app.timber.dev/auth/sign-in` names
  timber, and `?product=boomdrive` at `app.boomdrive.dev` names Boomdrive.
  The page adds no parameter of its own to either
  (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`).
- The move from timber alone to Boomdrive with the records a team has.
  The page says that it can be made, as the decision does; making it is
  the work of the cloud and of `timber init`'s mapping
  (`a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign`),
  each in a change of its own.
- The hero. Its `Get started` and `See pricing` stay as the site's spec
  holds them, to timber's sign-up and pricing, and the routes sit below
  it, where the lead has read what timber solves.
- The self-hosting guide, `/guides/self-hosting/`, which says there is
  no hosted timber. Its words wait on a change of the documentation that
  says what timber's cloud keeps
  (`timber-needs-no-part-of-the-cloud-and-the-cloud-signs-no-timber-claim`);
  the routes do not link it.
- `timber init`, which the page names as route 3's first step, is
  timber's design: the theme's banner says on every page that timber is
  designed, not built. Building it is the work of its own change.
