## MODIFIED Requirements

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

### Requirement: timber.dev serves the site

`https://timber.dev/` SHALL serve the start page that `.github/workflows/pages.yml` last deployed, over HTTPS with a certificate for `timber.dev`. Each stylesheet the page links SHALL answer, and the page SHALL hold no fault that the check of the built pages finds. `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/` SHALL each lead to `https://timber.dev/` by a permanent redirect (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

#### Scenario: The apex serves the start page

- **WHEN** `site:live` asks `https://timber.dev/`
- **THEN** it answers `200` over a certificate valid for `timber.dev`, the page holds no fault of the kinds `address`, `header`, `hero`, `story` or `price`, and each stylesheet the page links answers `200`

#### Scenario: Every other address leads to the apex

- **WHEN** `site:live` asks each of `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/`, following no redirect
- **THEN** each answers `301` with the location `https://timber.dev/`

## ADDED Requirements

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
