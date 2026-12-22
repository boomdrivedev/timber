## MODIFIED Requirements

### Requirement: No run of alchemy reads the host's own Alchemy or Cloudflare settings

Each run SHALL see no variable of the host's beginning `ALCHEMY_` or
`CLOUDFLARE_`, and SHALL see `ALCHEMY_HOME` set to the operation's own
empty folder and `ALCHEMY_TELEMETRY_DISABLED` set to `1`, so that no
profile of the host's is read; a credential the installation names is
set after (118, `timber-keeps-no-credential`).

#### Scenario: A host signed in to Alchemy

- **WHEN** timber runs with `ALCHEMY_PROFILE`, `ALCHEMY_STAGE` and `CLOUDFLARE_API_TOKEN` set, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** each run sees no `ALCHEMY_PROFILE` and no `ALCHEMY_STAGE`, sees `ALCHEMY_HOME` a folder of its own, empty, and sees `CLOUDFLARE_API_TOKEN` set to the installation's credential `CF_PRODUCTION`
