## ADDED Requirements

### Requirement: The start page shows three routes, each one click away

The start page SHALL show, in its section `routes`, three routes in this order, each with what it gives and its first step as a link, whatever the reader answers (`timber-devs-sign-up-helps-a-team-choose-one-of-three-routes`): `boomdrive`, with `Sign up for Boomdrive` to Boomdrive's sign-up; `timber-cloud`, with `Sign up for timber` to timber's sign-up and `Download timber`; `open-source`, with `Download timber` and `timber init`. The site SHALL name each address in one place of its source.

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

## MODIFIED Requirements

### Requirement: timber.dev serves the site

`https://timber.dev/` SHALL serve the start page that `.github/workflows/pages.yml` last deployed, over HTTPS with a certificate for `timber.dev`. Each stylesheet the page links SHALL answer, and the page SHALL hold no fault that the check of the built pages finds. `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/` SHALL each lead to `https://timber.dev/` by a permanent redirect (`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

#### Scenario: The apex serves the start page

- **WHEN** `site:live` asks `https://timber.dev/`
- **THEN** it answers `200` over a certificate valid for `timber.dev`, the page holds no fault of the kinds `address`, `header`, `hero`, `story`, `routes` or `price`, and each stylesheet the page links answers `200`

#### Scenario: Every other address leads to the apex

- **WHEN** `site:live` asks each of `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/`, following no redirect
- **THEN** each answers `301` with the location `https://timber.dev/`
