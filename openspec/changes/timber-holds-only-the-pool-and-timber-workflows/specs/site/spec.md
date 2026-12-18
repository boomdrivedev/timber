## RENAMED Requirements

- FROM: `### Requirement: The custom domain is a setting of the Pages site`
- TO: `### Requirement: The custom domain is the Worker's, named in the site's Wrangler configuration`

## MODIFIED Requirements

### Requirement: The custom domain is the Worker's, named in the site's Wrangler configuration

The site's build SHALL write no `CNAME` file. `site/wrangler.jsonc` SHALL
name the Worker `timber-site` and its one custom domain, `timber.dev`, so
that Cloudflare gives the Worker the name and its certificate when the
site deploys (`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`,
`timber-ships-an-adapter-for-each-place-a-site-is-served@a68585b3d739`).
No workflow and no setting of GitHub's Pages SHALL deploy the site.

#### Scenario: No CNAME

- **WHEN** `site:test` reads what `site:build` wrote
- **THEN** it finds no file named `CNAME`

#### Scenario: The Pages site's settings

- **WHEN** `site/wrangler.jsonc` is read
- **THEN** it names `timber-site`, a compatibility date, and the route `timber.dev` as a custom domain, and `.github/workflows/` holds no workflow that deploys to GitHub Pages

### Requirement: timber.dev serves the site

`https://timber.dev/` SHALL serve the start page that timber's apply of
the installation `live` last deployed to the Worker `timber-site`, over
HTTPS with a certificate for `timber.dev`. Each stylesheet the page
links SHALL answer, and the page SHALL hold no fault that the check of
the built pages finds. `http://timber.dev/`, `https://www.timber.dev/`
and `https://boomdrivedev.github.io/timber/` SHALL each lead to
`https://timber.dev/` by a permanent redirect
(`each-products-site-holds-no-price-and-the-cloud-serves-its-pricing`).

#### Scenario: The apex serves the start page

- **WHEN** `site:live` asks `https://timber.dev/`
- **THEN** it answers `200` over a certificate valid for `timber.dev`, the page holds no fault of the kinds `address`, `header`, `hero`, `story`, `routes` or `price`, and each stylesheet the page links answers `200`

#### Scenario: Every other address leads to the apex

- **WHEN** `site:live` asks each of `http://timber.dev/`, `https://www.timber.dev/` and `https://boomdrivedev.github.io/timber/`, following no redirect
- **THEN** each answers `301` with the location `https://timber.dev/`

## ADDED Requirements

### Requirement: The site is a component that timber publishes and applies

`site:release` SHALL pack the pages `site:build` wrote into
`site.tar.gz`, the output of the component `site`, which main's gate
builds on the pool. The installation `live` SHALL follow `beta` and
deploy through `cloudflare_workers` in `timber.yml`'s job
(`a-site-is-a-component-that-timber-publishes-and-applies@745e48ce99fd`,
`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`).
No workflow SHALL build or deploy the site by steps of its own.

#### Scenario: The release task

- **WHEN** `moon run site:release` runs after `site:build`
- **THEN** `site/site.tar.gz` holds `index.html` at its root and every file `site:build` wrote to `dist/`

#### Scenario: The installation

- **WHEN** the policy file profile reads the tree's `.config/timber.toml`
- **THEN** `live` of `site` follows `beta`, is run by `ci = "github-actions"` with `setup = "proto"`, and names `target.cloudflare_workers` with `folder = "site"` and `credentials = { CLOUDFLARE_API_TOKEN = "cloudflare-sites" }`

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
