# site Specification

## Purpose
timber's site, built from `site/`, published by timber as the component `site` and deployed to its Worker: where it is served, the links that lead a reader to timber's pricing and sign-up in the cloud, and the check of its built pages that holds it to no price (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

## Requirements

### Requirement: The site is served at the root of timber.dev

The site SHALL be built for the root of `https://timber.dev`, under no base path. Each page's canonical address SHALL begin `https://timber.dev/`. Each link and asset of the site's own SHALL begin `/` and never `/timber/`, and every internal link SHALL name a page the build wrote.

#### Scenario: Every page at the root

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** each page's canonical link begins `https://timber.dev/`, and no `href` or `src` of the site's own begins `/timber/`

#### Scenario: Every internal link names a page

- **WHEN** `site:build` runs
- **THEN** it ends with no error, and its check of links finds every internal link of every page at a page it wrote

### Requirement: No page links to an old address

No page of the site SHALL name an address at `boomdrivedev.github.io` or
`agentplot.github.io`
(`a-family-site-links-another-only-at-site-themes-address-for-it@566502be506b`).
The type of a claim that timber or sluice signs, such as
`https://agentplot.github.io/sluice/run/v1`, is a name: a page MAY hold
it, and no page SHALL link to it. While eddy's site does not answer, each
page SHALL name eddy with no link.

#### Scenario: The built pages

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** none names an address at either host but a claim's type

#### Scenario: A new link to an old address

- **WHEN** `site:test` runs its check on a page that links to `https://agentplot.github.io/sluice/`
- **THEN** the check finds a fault of the kind `address`, naming the page and the address

#### Scenario: A claim's type

- **WHEN** `site:test` runs its check on a page whose code holds `https://agentplot.github.io/timber/claim/policy_change/v1`, and on one that links to it
- **THEN** the first has no fault, and the second a fault of the kind `address`

#### Scenario: eddy has no link

- **WHEN** `site:test` runs its check on a page that names eddy with no link, and on one that links to `https://eddy.boomdrive.dev/`
- **THEN** the first has no fault, and the second a fault of the kind `address`

### Requirement: The custom domains are the Worker's, named in the site's Wrangler configuration

The site's build SHALL write no `CNAME` file. `site/wrangler.jsonc` SHALL
name the Worker `timber-site` and its two custom domains, `timber.dev`
and `www.timber.dev`, so that Cloudflare gives the Worker each name and
its certificate when the site deploys
(`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`,
`timber-ships-an-adapter-for-each-place-a-site-is-served@a68585b3d739`).
No workflow and no setting of GitHub's Pages SHALL deploy the site.

#### Scenario: No CNAME

- **WHEN** `site:test` reads what `site:build` wrote
- **THEN** it finds no file named `CNAME`

#### Scenario: The Pages site's settings

- **WHEN** `site/wrangler.jsonc` is read
- **THEN** it names `timber-site`, a compatibility date, and the routes `timber.dev` and `www.timber.dev`, each as a custom domain, and `.github/workflows/` holds no workflow that deploys to GitHub Pages

### Requirement: Every page links to the cloud's pricing and sign-up

The header of every page that a reader stays on SHALL hold a link with the words `Pricing` to `https://app.timber.dev/pricing` and a link with the words `Sign up` to `https://app.timber.dev/auth/sign-in`, in that order. The start page's hero SHALL hold among its actions a link with the words `Get started` to the sign-up address and a link with the words `See pricing` to the pricing address. The site SHALL name each of the two addresses in one place of its source.

#### Scenario: Every page's header

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** the header of each page that a reader stays on holds a link `Pricing` to `https://app.timber.dev/pricing`, followed by a link `Sign up` to `https://app.timber.dev/auth/sign-in`

#### Scenario: The start page's hero

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its hero's actions hold a link `Get started` to `https://app.timber.dev/auth/sign-in` and a link `See pricing` to `https://app.timber.dev/pricing`

#### Scenario: A hero with the header's words

- **WHEN** `site:test` runs its check on a start page whose hero's actions hold `Pricing` and `Sign up` at the cloud's addresses, and neither `Get started` nor `See pricing`
- **THEN** the check finds a fault of the kind `hero`, naming the page

### Requirement: A page that only sends its reader on needs no header

The check of the built pages SHALL ask no header of a page that only sends its reader on at once to another page of the site, as each address that a claim gives does.

#### Scenario: A page that only sends its reader on

- **WHEN** `site:test` reads the page at `/claim/promotion/v1`, which sends its reader on at once to `/claims/#promotion`
- **THEN** the check finds no fault of the kind `header`, and the section that it leads to is on the page `/claims/`

### Requirement: The site holds no price, plan or limit

No page SHALL hold a price, a plan of the cloud's, or a limit of a plan. The site SHALL lead a reader to what timber costs only by its link to the cloud's pricing (`no-public-repository-holds-a-price`). Outside a page's code, no page's words SHALL hold an amount of money: a `$`, `€` or `£` followed by a digit.

#### Scenario: The built pages hold no amount of money

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** no page's words outside its `code` and `pre` elements hold a `$`, `€` or `£` followed by a digit

#### Scenario: A page that holds a price

- **WHEN** `site:test` runs its check on a page whose words hold `$9 a seat a month`
- **THEN** the check fails, naming the page and the words `$9`

#### Scenario: An amount in a page's code

- **WHEN** `site:test` runs its check on a page whose words hold `$9` only inside a `code` element
- **THEN** the check passes

### Requirement: The site's check is a task of its own

The site's moon project SHALL hold the task `test`, tagged `check-fast` alone, which depends on `site:build` and runs the site's tests of its built pages. Its inputs SHALL name its tests and every input of `site:build` (`one-task-per-check`, `a-test-tasks-key-changes-only-with-what-its-tests-read`).

#### Scenario: The task and its layer

- **WHEN** `moon query tasks` lists the project `site`'s tasks
- **THEN** `site:test` is tagged `check-fast` and no other tag, and depends on `site:build`

### Requirement: timber.dev serves the site

`https://timber.dev/` SHALL serve, over HTTPS, the start page that
timber's apply of `live` last deployed to the Worker `timber-site`, its
stylesheets answering and no fault of the pages' check in it.
`http://timber.dev/` SHALL lead there by a permanent redirect
(`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

#### Scenario: The apex serves the start page

- **WHEN** `site:live` asks `https://timber.dev/`
- **THEN** it answers `200` over a certificate valid for `timber.dev`, the page holds no fault of the kinds `address`, `header`, `hero`, `story`, `routes` or `price`, and each stylesheet the page links answers `200`

#### Scenario: Plain HTTP leads to the apex

- **WHEN** `site:live` asks `http://timber.dev/`, following no redirect
- **THEN** it answers `301` with the location `https://timber.dev/`

### Requirement: www.timber.dev serves the site too

`https://www.timber.dev/` SHALL serve the pages that `https://timber.dev/`
serves, from the same Worker and with no redirect, each page's canonical
address staying under `https://timber.dev/`
(`each-tools-site-is-served-at-its-own-name-under-boomdrive-dev@bb6f8621e541`).

#### Scenario: www serves the start page

- **WHEN** `site:live` asks `https://www.timber.dev/`, following no redirect
- **THEN** it answers `200` over a certificate valid for `www.timber.dev`, the page holds no fault of the pages' check, its canonical address being under `https://timber.dev/`, and each stylesheet the page links answers `200` at `www.timber.dev`

### Requirement: The served site leads to the cloud's pricing and sign-up

The `Pricing` and `Sign up` links of the page that `https://timber.dev/` serves SHALL reach the cloud at `app.timber.dev`. The pricing address SHALL answer with its page, and the sign-up address SHALL answer with no error, where the cloud sends a reader on to its sign-in (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

#### Scenario: Pricing and Sign up answer

- **WHEN** `site:live` asks the addresses of the `Pricing` and `Sign up` links in the header of the page that `https://timber.dev/` serves, following no redirect
- **THEN** the pricing address, `https://app.timber.dev/pricing`, answers `200`, and the sign-up address, `https://app.timber.dev/auth/sign-in`, answers with a status below `400`

### Requirement: The site's live check is a task of its own

The site's moon project SHALL hold the task `live`, which runs the tests under `site/live/`, tagged `check-site-live` and no other tag. It reaches the network, so moon SHALL never replay it, and it SHALL depend on no task. No gate SHALL require its tag: a person or an agent runs it by hand (`a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier`). `site:test` SHALL run none of its tests.

#### Scenario: The task and its tag

- **WHEN** `moon task site:live` shows the task
- **THEN** it is tagged `check-site-live` and no other tag, it depends on no task, and its cache is off

#### Scenario: The check of the built pages runs no live test

- **WHEN** `site:test` runs
- **THEN** it runs no test of a file under `site/live/`

### Requirement: The start page speaks to the lead who answers for every release

The start page SHALL speak to the technical lead of a team of five or more, who answers for every release, and SHALL sell what timber solves for that lead, never a list of its features (`timber-dev-speaks-to-the-lead-who-answers-for-every-release`). Its one `h1` SHALL be the promise, `Own release safety without watching every merge.`

#### Scenario: The built start page holds the promise

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its one `h1`, its words with their spaces collapsed, is `Own release safety without watching every merge.`

#### Scenario: A start page with another headline

- **WHEN** `site:test` runs its check on a start page whose `h1` is `timber`
- **THEN** the check finds a fault of the kind `story`, naming the page and the promise

#### Scenario: Another page's headline

- **WHEN** `site:test` runs its check on a page other than the start page, whose `h1` is `How it works`
- **THEN** the check finds no fault of the kind `story`

### Requirement: The start page answers what the lead answers for, in order

The start page's `h2` headings SHALL hold, in this order and among others, the six things it solves: `Know what runs where, and who let it out.`, `Agents write code now. Releases still need a person.`, `Fast by default. Careful where it counts.`, `Audit questions, answered with an export.`, `Someone leaves. A laptop goes missing. Revoke once.` and `No lock-in. Your history stays yours.` Each one's section SHALL show a record or a command of timber's.

#### Scenario: The built start page holds the six in order

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its `h2` headings, each one's words with their spaces collapsed and `’` read as `'`, hold the six headings in their order, with other headings between them

#### Scenario: A start page that lacks one

- **WHEN** `site:test` runs its check on a start page whose `h2` headings hold five of the six, with no `Audit questions, answered with an export.`
- **THEN** the check finds a fault of the kind `story`, naming the page and `Audit questions, answered with an export.`

#### Scenario: A start page that holds them out of order

- **WHEN** `site:test` runs its check on a start page whose `h2` headings hold the six with `No lock-in. Your history stays yours.` first
- **THEN** the check finds a fault of the kind `story`, naming the page

### Requirement: The documentation starts at its overview

The page `/overview/` SHALL hold what timber is and does: the one store's three jobs, what it never does, where a reader meets it and its first user, with the drawing of the pipeline from the landing to the installations. The sidebar of every page of the documentation SHALL list it first, and the start page SHALL link it.

#### Scenario: The overview and its link

- **WHEN** `site:test` reads what `site:build` wrote
- **THEN** it finds `overview/index.html`, and the start page holds a link to `/overview/`

#### Scenario: The sidebar lists it first

- **WHEN** `site:test` reads the page that `site:build` wrote for `/how-it-works/`
- **THEN** the first link of its sidebar is to `/overview/`

### Requirement: The start page shows three routes, each one click away

The start page SHALL show, in its section `routes`, three routes in this order, each with what it gives and its first step as a link, whatever the reader answers (`timber-devs-sign-up-helps-a-team-choose-one-of-three-routes`): `boomdrive`, with `Sign up for Boomdrive` to Boomdrive's sign-up; `timber-cloud`, with `Sign up for timber` to timber's sign-up and `Download timber`; `open-source`, with `Download timber` and `timber init --key`. The site's source SHALL name each address once.

#### Scenario: The built start page holds the three routes

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its section `routes` holds `boomdrive`, `timber-cloud` and `open-source` in that order; `boomdrive` links `Sign up for Boomdrive` to `https://app.boomdrive.dev/auth/sign-in?product=boomdrive`; `timber-cloud` links `Sign up for timber` to `https://app.timber.dev/auth/sign-in` and `Download timber` to `https://github.com/boomdrivedev/timber/releases/latest`; and `open-source` links `Download timber` to that release

#### Scenario: A start page that lacks a route

- **WHEN** `site:test` runs its check on a start page whose section `routes` holds `boomdrive` and `timber-cloud` and no `open-source`
- **THEN** the check finds a fault of the kind `routes`, naming the page and `open-source`

#### Scenario: A route whose first step leads elsewhere

- **WHEN** `site:test` runs its check on a start page whose route `boomdrive` links `Sign up for Boomdrive` to `https://app.timber.dev/auth/sign-in`
- **THEN** the check finds a fault of the kind `routes`, naming the page and `Sign up for Boomdrive`

#### Scenario: Another page has no routes

- **WHEN** `site:test` runs its check on a page other than the start page, which holds no section `routes`
- **THEN** the check finds no fault of the kind `routes`

### Requirement: Three questions ask for the route

The start page's section `routes` SHALL ask three questions above its routes, each answered by one of two choices: `hosts`, where the team's work runs, `one` machine or `several` hosts; `family`, whether it wants the rest of the Boomdrive family with timber, `yes` or `no`; and `cloud`, whether its records may live in a cloud, `yes` or `no`.

#### Scenario: The built start page holds the three questions

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its section `routes` holds the question `hosts` with the answers `one` and `several`, `family` with `yes` and `no`, and `cloud` with `yes` and `no`

#### Scenario: A start page that lacks a question

- **WHEN** `site:test` runs its check on a start page whose section `routes` holds the questions `hosts` and `family` and no `cloud`
- **THEN** the check finds a fault of the kind `routes`, naming the page and `cloud`

### Requirement: The answers name the route that fits

Once each of the three questions is answered, the start page SHALL mark the one route that fits and say why in a line, and until then it SHALL mark none. One rule names the route, read in this order: `cloud` `no` names `open-source`; else `family` `yes` names `boomdrive`; else `hosts` `several` names `timber-cloud`; else `open-source`. Every route keeps its link whichever is marked.

#### Scenario: No cloud names timber open source

- **WHEN** the site's tests give the rule `cloud` `no`, with each answer of `hosts` and of `family`
- **THEN** it names `open-source` each time

#### Scenario: The family names Boomdrive

- **WHEN** the site's tests give the rule `cloud` `yes` and `family` `yes`, with `hosts` `one` and with `hosts` `several`
- **THEN** it names `boomdrive` each time

#### Scenario: Several hosts with timber alone name timber's cloud

- **WHEN** the site's tests give the rule `cloud` `yes`, `family` `no` and `hosts` `several`
- **THEN** it names `timber-cloud`

#### Scenario: One machine with timber alone names timber open source

- **WHEN** the site's tests give the rule `cloud` `yes`, `family` `no` and `hosts` `one`
- **THEN** it names `open-source`

#### Scenario: An unanswered question names no route

- **WHEN** the site's tests give the rule the answers of two questions and none for the third, for each of the three
- **THEN** it names no route

### Requirement: The served start page's routes lead to their first steps

The links of the routes of the page that `https://timber.dev/` serves SHALL reach their first steps: Boomdrive's sign-up SHALL answer with no error, where the cloud sends a reader on to its sign-in, and the download SHALL answer with no error, where GitHub sends a reader on to timber's latest release.

#### Scenario: Boomdrive's sign-up and the download answer

- **WHEN** `site:live` asks the addresses of `Sign up for Boomdrive` and `Download timber` in the section `routes` of the page that `https://timber.dev/` serves, following no redirect
- **THEN** `https://app.boomdrive.dev/auth/sign-in?product=boomdrive` and `https://github.com/boomdrivedev/timber/releases/latest` each answer with a status below `400`

### Requirement: The site is a component that timber publishes and applies

`site:release` SHALL pack the pages `site:build` wrote into
`timber-site.tar.gz`, the output of the component `site`, which main's gate
builds on the pool. The installation `live` SHALL follow `beta` and
deploy through `cloudflare_workers` in `timber.yml`'s job
(`a-site-is-a-component-that-timber-publishes-and-applies@745e48ce99fd`,
`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`).
No workflow SHALL build or deploy the site by steps of its own.

#### Scenario: The release task

- **WHEN** `moon run site:release` runs after `site:build`, by hand while main's gate has it off (since 28 December 2026)
- **THEN** `site/timber-site.tar.gz` holds `index.html` at its root and every file `site:build` wrote to `dist/`

#### Scenario: The installation

- **WHEN** the policy file profile reads the tree's `.config/timber.toml`
- **THEN** `live` of `site` follows `beta`, is run by `ci = "github-actions"` with `setup = "proto"`, and names `target.cloudflare_workers` with `folder = "site"`, `archive = "timber-site.tar.gz"` and `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`

### Requirement: The site builds with the bun that .prototools pins

`.prototools` SHALL pin bun, and `site:toolchain` SHALL fail, naming
both, where the bun the site's tasks run is another release, on a host
and on a pool set up by proto alike. `site:build` SHALL run Astro under
that bun, never under a Node.js the machine has
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: The shell's bun

- **WHEN** `moon run site:toolchain` runs in the devenv shell
- **THEN** it names bun at its `.prototools` pin, and fails naming both releases where the shell's bun is another

#### Scenario: The build's runtime

- **WHEN** `site/moon.yml`'s `build` task is read
- **THEN** it runs `bun --bun run build`

### Requirement: Each address that a claim gives leads to what it means

The site SHALL say, on one page, what each claim that timber signs holds,
member by member, with an example of each, and that timber claims no SLSA
level. Each address at `https://timber.dev/` that a signed claim gives, its
type, its build type, its builder and a rebuild's policy, SHALL lead to its
place on that page.

#### Scenario: A move's type opened

- **WHEN** a reader of a move opens `https://timber.dev/claim/promotion/v1`
- **THEN** the site leads to what a promotion's claim holds

#### Scenario: A build type opened

- **WHEN** a reader of a build record opens `https://timber.dev/build/output/v1`
- **THEN** the site leads to what an output's build record holds

### Requirement: Each example of a record is given as it is signed and opened

The site SHALL give, for each kind of record that timber reads, two files
under `/examples/forms/`: `<kind>.json`, the envelope's own bytes as its
signer wrote them, and `<kind>.opened.json`, the same envelope with its
payload and its signatures decoded. The page that says what each claim holds
SHALL link both, and SHALL say which one a DSSE library opens and which one
is for reading alone.

#### Scenario: A record copied from the site

- **WHEN** a public DSSE library reads the bytes of `/examples/forms/promotion.json`
- **THEN** it opens the envelope, and gives the payload that `/examples/forms/promotion.opened.json` shows

#### Scenario: A run of the merge queue's checks

- **WHEN** the subjects of `/examples/forms/run.opened.json` are read
- **THEN** each check's digest is 64 hex digits, as sluice writes a check's key, and the entry `executor` names `https://github.com/acme/shop` at `annotations.repository`

### Requirement: The page of the stores lists each name in a registry

The page `/guides/integrations/stores/` SHALL hold a table with a row for each
type and each annotation's key that timber writes in a registry or a layout,
and what it is for. `site:test` SHALL read the names from the code that spells
them, and SHALL refuse a page that lacks one and a page that gives a name of
timber's that the code does not write.

#### Scenario: The built page

- **WHEN** `site:test` reads the page that `site:build` wrote at `/guides/integrations/stores/`
- **THEN** its tables hold a row for each name

#### Scenario: A name that the page lacks

- **WHEN** the code spells `dev.timber.causes`, and the page's tables hold no row of it
- **THEN** the check finds a fault of the kind `names`, naming the page and `dev.timber.causes`

### Requirement: The reference page lists each kind of error and each exit code

The site SHALL hold the page `/reference/errors/`, titled `Errors and exit
codes`, which its sidebar lists. It SHALL show an error as `--json` prints
it, say what each member holds, and list each word of `kind` with what it
means and its exit code, then every exit code: 0, 1, 2, 3 and 4
(`every-tool-prints-an-error-in-one-json-form`). It SHALL say that a reader
passes over a member that it does not know.

#### Scenario: The built page

- **WHEN** `site:test` reads the page that `site:build` wrote at `/reference/errors/`
- **THEN** its tables hold a row for each of `absent` with 4, `refused` with 1 and `unreadable` with 3, and a row for each of the codes 0, 1, 2, 3 and 4

#### Scenario: A page that lacks a kind

- **WHEN** `site:test` runs its check on a reference page whose tables hold no `unreadable`
- **THEN** the check finds a fault of the kind `errors`, naming the page and `unreadable`
