# site Specification

## Purpose
timber's site, built from `site/` and published by GitHub Pages: where it is served, the links that lead a reader to timber's pricing and sign-up in the cloud, and the check of its built pages that holds it to no price (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

## Requirements

### Requirement: The site is served at the root of timber.dev

The site SHALL be built for the root of `https://timber.dev`, under no base path. Each page's canonical address SHALL begin `https://timber.dev/`. Each link and asset of the site's own SHALL begin `/` and never `/timber/`, and every internal link SHALL name a page the build wrote. No page SHALL name the site's old address, `boomdrivedev.github.io/timber`.

#### Scenario: Every page at the root

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** each page's canonical link begins `https://timber.dev/`, no `href` or `src` of the site's own begins `/timber/`, and no page holds `boomdrivedev.github.io/timber`

#### Scenario: Every internal link names a page

- **WHEN** `site:build` runs
- **THEN** it ends with no error, and its check of links finds every internal link of every page at a page it wrote

### Requirement: The custom domain is a setting of the Pages site

The site's build SHALL write no `CNAME` file, and no file or program of the repository SHALL set the custom domain of the Pages site of `boomdrivedev/timber`. The domain, `timber.dev`, and its HTTPS SHALL be settings of the repository's Pages site, set once by calls of GitHub's Pages API and kept by GitHub (`boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app`). `.github/workflows/pages.yml` SHALL publish the build to whichever domain those settings hold.

#### Scenario: No CNAME

- **WHEN** `site:test` reads what `site:build` wrote
- **THEN** it finds no file named `CNAME`

#### Scenario: The Pages site's settings

- **WHEN** GitHub's Pages API is asked for the Pages site of `boomdrivedev/timber`, by a login that holds the repository's admin
- **THEN** its `cname` is `timber.dev`, its `https_certificate` is `approved`, and its `https_enforced` is true

### Requirement: Every page links to the cloud's pricing and sign-up

The header of every page SHALL hold a link with the words `Pricing` to `https://app.timber.dev/pricing` and a link with the words `Sign up` to `https://app.timber.dev/auth/sign-in`, in that order. The start page's hero SHALL hold among its actions a link with the words `Get started` to the sign-up address and a link with the words `See pricing` to the pricing address. The site SHALL name each of the two addresses in one place of its source.

#### Scenario: Every page's header

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** each page's header holds a link `Pricing` to `https://app.timber.dev/pricing`, followed by a link `Sign up` to `https://app.timber.dev/auth/sign-in`

#### Scenario: The start page's hero

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its hero's actions hold a link `Get started` to `https://app.timber.dev/auth/sign-in` and a link `See pricing` to `https://app.timber.dev/pricing`

#### Scenario: A hero with the header's words

- **WHEN** `site:test` runs its check on a start page whose hero's actions hold `Pricing` and `Sign up` at the cloud's addresses, and neither `Get started` nor `See pricing`
- **THEN** the check finds a fault of the kind `hero`, naming the page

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

`https://timber.dev/` SHALL serve the start page that `.github/workflows/pages.yml` last deployed, over HTTPS with a certificate for `timber.dev`. Each stylesheet the page links SHALL answer, and the page SHALL hold no fault that the check of the built pages finds. `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/` SHALL each lead to `https://timber.dev/` by a permanent redirect (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

#### Scenario: The apex serves the start page

- **WHEN** `site:live` asks `https://timber.dev/`
- **THEN** it answers `200` over a certificate valid for `timber.dev`, the page holds no fault of the kinds `address`, `header`, `hero`, `story` or `price`, and each stylesheet the page links answers `200`

#### Scenario: Every other address leads to the apex

- **WHEN** `site:live` asks each of `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/`, following no redirect
- **THEN** each answers `301` with the location `https://timber.dev/`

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
