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

The site's build SHALL write no `CNAME` file, and no file of the repository SHALL set the custom domain of the Pages site of `boomdrivedev/timber`. The domain, `timber.dev`, and its HTTPS SHALL be settings of the repository's Pages site, which the person sets and GitHub keeps (`boomdrive-dev-serves-the-site-at-its-apex-and-production-at-app`). `.github/workflows/pages.yml` SHALL publish the build to whichever domain those settings hold.

#### Scenario: No CNAME

- **WHEN** `site:test` reads what `site:build` wrote
- **THEN** it finds no file named `CNAME`

### Requirement: Every page links to the cloud's pricing and sign-up

The header of every page SHALL hold a link with the words `Pricing` to `https://app.timber.dev/pricing` and a link with the words `Sign up` to `https://app.timber.dev/auth/sign-in`, in that order. The start page's hero SHALL hold the same two links among its actions. The site SHALL name each of the two addresses in one place of its source.

#### Scenario: Every page's header

- **WHEN** `site:test` reads every page that `site:build` wrote
- **THEN** each page's header holds a link `Pricing` to `https://app.timber.dev/pricing`, followed by a link `Sign up` to `https://app.timber.dev/auth/sign-in`

#### Scenario: The start page's hero

- **WHEN** `site:test` reads the start page that `site:build` wrote
- **THEN** its hero's actions hold a link `Pricing` to `https://app.timber.dev/pricing` and a link `Sign up` to `https://app.timber.dev/auth/sign-in`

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
