# Spec Delta

## ADDED Requirements

### Requirement: An integration says which deploys its tool is told of

`deployments` in `[integrations.<name>]` SHALL say which deploys the tool is
told of: `true` each installation that is no release, `{ only = [...] }`
those that the list names as `<component>/<installation>`, and `false`, or
no `deployments`, none. Any other value, an empty list among them, SHALL
make the file unreadable naming the table and `deployments`.

#### Scenario: Each installation

- **WHEN** `[integrations.github]` names `deployments = true` and holds `releases.cli`, and the file declares `site/production` and `site/staging`
- **THEN** `github` is told of `site/production` and `site/staging`, and not of `cli/github`

#### Scenario: Those that are listed

- **WHEN** `[integrations.github]` names `deployments = { only = ["site/production"] }`
- **THEN** `github` is told of `site/production` alone

#### Scenario: A value of another form

- **WHEN** `[integrations.github]` names `deployments = "all"`, or `deployments = { only = [] }`
- **THEN** the policy is unreadable naming `[integrations.github]` and `deployments`

### Requirement: Each installation that only names is one that is deployed

An entry of `only` that names no installation of the file, or that names an
integration's release, SHALL make the file unreadable, naming the table and
the entry. In a repository that declares no component, `<component>` SHALL
be `repository`.

#### Scenario: An installation that is not there

- **WHEN** `[integrations.github]` names `deployments = { only = ["site/prod"] }`, and the file declares `site/production`
- **THEN** the policy is unreadable naming `[integrations.github]` and `site/prod`

#### Scenario: A release in the list

- **WHEN** the list names `cli/github`, which `[integrations.github.releases.cli]` declares
- **THEN** the policy is unreadable naming `cli/github`, and says that a release is no deploy

### Requirement: An integration names the key that tells its tool

`credential` in `[integrations.<name>]` SHALL name the key that timber tells
the tool with, by its SecretSpec name. No release SHALL take it. A
`credential` that is no such name SHALL make the file unreadable naming the
table and the key. A table that needs one and names none SHALL be read.

#### Scenario: Two keys of one tool

- **WHEN** `[integrations.github]` names `deployments = true` and `credential = "DEPLOYS"`, and `releases.cli` names `credential = "RELEASES"`
- **THEN** `github` is told of deploys with `DEPLOYS`, and `cli/github` is applied with `RELEASES`

#### Scenario: No key in the table

- **WHEN** `[integrations.github]` names `deployments = true` and no `credential`
- **THEN** the policy is read

### Requirement: An integration that is off is told of no deploy

An integration whose table names `on = false` SHALL be told of no deploy,
whatever its `deployments` holds. An entry of its `only` that names no
installation SHALL be left while it is off.

#### Scenario: Off, with its deployments kept

- **WHEN** `[integrations.github]` names `on = false` and `deployments = { only = ["gone/production"] }`
- **THEN** the policy is read, and no tool is told of a deploy

### Requirement: timber's github tells of deploys

timber's own definition of the integration `github` SHALL tell GitHub of a
deploy (`github-deployments`). Where the repository defines
`[adapters.github]`, that definition SHALL stand whole, and SHALL tell only
as its own `tells` says.

#### Scenario: Deployments turned on alone

- **WHEN** the file holds `[integrations.github]` with `deployments = true` and nothing else of integrations
- **THEN** the policy is read, and `github` is told of each installation

#### Scenario: The repository's own github

- **WHEN** the file defines `[adapters.github]` with `release` alone, and `[integrations.github]` names `deployments = true`
- **THEN** the policy is unreadable naming `[integrations.github]` and `deployments`

## MODIFIED Requirements

### Requirement: An integration that asks for what its adapter does not give is refused

An integration that is on SHALL make the file unreadable, naming its table,
the key and its adapter, where it holds `releases` and the definition names
no `release`; where it names `deployments`, and the definition no
`tells.deployment`; where it names `credential`, and `deployments` tells of
none or the tell takes no key; and where it names `credentials`. The refusal
of a credential SHALL say that a release names its own.

#### Scenario: Deploys that no adapter tells of

- **WHEN** the repository's `[adapters.tracker]` names `release` alone, and `[integrations.tracker]` names `deployments = true`
- **THEN** the policy is unreadable naming `[integrations.tracker]`, `deployments` and `tracker`

#### Scenario: Releases that the adapter does not give

- **WHEN** the repository's `[adapters.chat]` names no `release`, and the file holds `[integrations.chat.releases.cli]`
- **THEN** the policy is unreadable naming `[integrations.chat]`, `releases` and `chat`

#### Scenario: A credential for its releases

- **WHEN** `[integrations.github]` names `credential = "RELEASES"` and no `deployments`
- **THEN** the policy is unreadable naming `[integrations.github]` and `credential`, and says that a release's table names its own

#### Scenario: A credential that the tell does not take

- **WHEN** `[adapters.chat.tells.deployment]` names `program` alone, and `[integrations.chat]` names `deployments = true` and `credential = "CHAT"`
- **THEN** the policy is unreadable naming `[integrations.chat]`, `credential` and `chat`
