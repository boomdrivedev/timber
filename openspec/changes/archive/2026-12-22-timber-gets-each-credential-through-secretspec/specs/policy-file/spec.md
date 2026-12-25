## MODIFIED Requirements

### Requirement: An installation's target is one adapter's table, carried as written

An installation's `target` SHALL be a table of exactly one key, the name
of the adapter the installation's target is reached through, whose value
is a table, the adapter's settings and its `credentials`, which the
profile SHALL carry as written and read nothing of (C.10, 136,
`timber-meets-each-system-through-an-adapter`). A `target` naming no
adapter or two, or whose adapter's value is not a table, SHALL be
unreadable naming the table and `target`.

#### Scenario: A target's settings carried as written

- **WHEN** `[installations.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site", closures = ["site"] }`
- **THEN** the installation's target is `nix_cache`, with those settings as written

#### Scenario: A target naming no profile

- **WHEN** `[installations.site]` names `channel = "stable"` and `target = {}`
- **THEN** the channels and the installations are unreadable naming `[installations.site]` and `target`

#### Scenario: An adapter's settings and credentials carried as written

- **WHEN** `[installations.control-plane.production.target.alchemy]` names `stage = "production"` and `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** the installation's target is `alchemy`, with `stage` and `credentials` as written
