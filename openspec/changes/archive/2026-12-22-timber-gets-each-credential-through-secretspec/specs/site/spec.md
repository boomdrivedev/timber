## MODIFIED Requirements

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
- **THEN** `live` of `site` follows `beta`, is run by `ci = "github-actions"` with `setup = "proto"`, and names `target.cloudflare_workers` with `folder = "site"` and `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`
