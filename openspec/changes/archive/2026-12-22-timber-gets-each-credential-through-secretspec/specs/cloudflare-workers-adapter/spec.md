## MODIFIED Requirements

### Requirement: No run of cloudflare_workers reads the host's own Cloudflare or Wrangler settings

Each run SHALL see no variable of the host's beginning `CLOUDFLARE_`,
`CF_` or `WRANGLER_`, SHALL see `XDG_CONFIG_HOME` inside the operation's
own folder and `WRANGLER_SEND_METRICS` set to `false`, so no login or
setting of the host's wrangler is read; a credential the installation
names is set after (`timber-keeps-no-credential`).

#### Scenario: A host signed in to Cloudflare

- **WHEN** timber runs with `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN` set, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CLOUDFLARE_SITES" }`
- **THEN** each run sees no `CLOUDFLARE_ACCOUNT_ID`, sees `CLOUDFLARE_API_TOKEN` set to the installation's credential `CLOUDFLARE_SITES`, and sees `WRANGLER_SEND_METRICS` set to `false`
