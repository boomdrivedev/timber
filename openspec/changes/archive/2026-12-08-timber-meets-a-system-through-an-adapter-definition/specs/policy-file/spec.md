## RENAMED Requirements

- FROM: `### Requirement: An environment's target is one profile's table, carried as written`
- TO: `### Requirement: An environment's target is one adapter's table, carried as written`

## MODIFIED Requirements

### Requirement: An environment's target is one adapter's table, carried as written

An environment's `target` SHALL be a table of exactly one key, the name
of the adapter the environment's target is reached through, whose value
is a table, the adapter's settings and its `credentials`, which the
profile SHALL carry as written and read nothing of (C.10, 136,
`timber-meets-each-system-through-an-adapter`). A `target` naming no
adapter or two, or whose adapter's value is not a table, SHALL be
unreadable naming the table and `target`.

#### Scenario: A target's settings carried as written

- **WHEN** `[environments.site]` names `channel = "stable"` and `target.nix_cache = { attic = "fleet:site", closures = ["site"] }`
- **THEN** the environment's target is `nix_cache`, with those settings as written

#### Scenario: A target naming no profile

- **WHEN** `[environments.site]` names `channel = "stable"` and `target = {}`
- **THEN** the channels and the environments are unreadable naming `[environments.site]` and `target`

#### Scenario: An adapter's settings and credentials carried as written

- **WHEN** `[environments.control-plane.production.target.alchemy]` names `stage = "production"` and `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }`
- **THEN** the environment's target is `alchemy`, with `stage` and `credentials` as written

## ADDED Requirements

### Requirement: The repository defines adapters under `[adapters.<name>]`

The profile SHALL read `[adapters]` as a table of tables, each an
adapter's definition, and SHALL carry with an environment's target the
definition of the adapter it names, as written, where the file writes
one, and none where it does not. It SHALL read nothing within a
definition (`timber-meets-each-system-through-an-adapter`).

#### Scenario: An environment whose adapter the repository defines

- **WHEN** the file defines `[adapters.fly]` and `[environments.web.production]` names `target.fly = { app = "acme-web" }`
- **THEN** the environments answer `production` of `web` with its target `fly`, its settings, and the definition `[adapters.fly]` as written

#### Scenario: An adapter the repository does not define

- **WHEN** the file defines no `[adapters.alchemy]` and an environment names `target.alchemy`
- **THEN** the environment's target is `alchemy` with no definition carried

#### Scenario: A definition the profile does not judge

- **WHEN** the file defines `[adapters.fly]` holding `command = "flyctl deploy"`
- **THEN** the environments answer carries that definition as written, and the profile answers no refusal of it

### Requirement: An `[adapters]` that is no table of tables is unreadable

An `[adapters]` that is not a table, or an `[adapters.<name>]` that is
not a table, SHALL make the channels and the environments unreadable,
naming the file, the revision and that table.

#### Scenario: A definition that is a string

- **WHEN** the file writes `[adapters]` with `fly = "flyctl deploy"`
- **THEN** the channels and the environments are unreadable naming `[adapters.fly]`
