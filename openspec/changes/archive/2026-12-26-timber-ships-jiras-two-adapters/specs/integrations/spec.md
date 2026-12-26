# Spec Delta

## ADDED Requirements

### Requirement: timber gives the adapter jira

timber SHALL give the adapter `jira` for integrations, whose releases install
`jira_version` (`jira-version-target`) and which tells Jira of deploys
(`jira-deployments`). It SHALL name no `runs`, so each of its releases is run
by what its table or its integration names
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@2e9ed38abb8b`).

#### Scenario: Versions and deploys

- **WHEN** `[integrations.jira]` names `site`, `runs = { ci = "github-actions" }`, `deployments = true` and `credential = "JIRA_DEPLOYS"`, and `releases.cli` names `channel = "stable"`, `project = "SHOP"` and `credential = "JIRA_VERSIONS"`
- **THEN** the installations answer `jira` of `cli`, run by `github-actions`, its target `jira_version` with that `site`, `project` and `JIRA_VERSIONS`, and `jira` is told of each installation that is no release with `JIRA_DEPLOYS`

#### Scenario: No runs anywhere

- **WHEN** neither `[integrations.jira]` nor its `releases.cli` names `runs`
- **THEN** the policy is unreadable naming `[integrations.jira.releases.cli]` and `runs`

#### Scenario: The repository's own jira

- **WHEN** the file defines `[adapters.jira]` with `tells.deployment.program`
- **THEN** that program tells Jira of deploys, and timber's own code does not

### Requirement: An integration's table holds the settings that its tell takes

timber's own definition of an integration SHALL say which settings its tell
takes. Where the integration is told of deploys, one of them that is missing
or of another form SHALL make the policy unreadable, naming the table and the
key and never its value. The tell of `jira` SHALL take `site`, `https://` and
a host alone. A repository's definition of a tell SHALL name no settings.

#### Scenario: Deploys alone

- **WHEN** `[integrations.jira]` names `site` and `deployments = true`, and holds no release table
- **THEN** the policy is read, and `jira` is told of each installation with that `site`

#### Scenario: No site

- **WHEN** `[integrations.jira]` names `deployments = true` and no `site`
- **THEN** the policy is unreadable naming `[integrations.jira]` and `site`

#### Scenario: A site that is no address of a host

- **WHEN** `site` is `acme.atlassian.net`, `http://acme.atlassian.net` or `https://acme.atlassian.net/jira`
- **THEN** the policy is unreadable naming `[integrations.jira]` and `site`

#### Scenario: Settings in a repository's definition

- **WHEN** `[adapters.tracker.tells.deployment]` names `program` and `settings`
- **THEN** the policy is unreadable naming that table and `settings`

## MODIFIED Requirements

### Requirement: A release takes the settings that it does not name from its integration

Each key of `[integrations.<name>]` but `on`, `adapter`, `deployments`,
`credential`, `credentials`, `runs` and `releases` SHALL be a setting of
each of its releases that does not name that key itself. A release SHALL
take no credential from its integration's table. Where the integration is on
and holds no release table, such a setting that its tell does not take, or
that is told of no deploy, SHALL make the file unreadable naming the table
and the key.

#### Scenario: One setting for each release

- **WHEN** `[integrations.github]` names `draft = true`, `releases.cli` names no `draft`, and `releases.web` names `draft = false`
- **THEN** the target of `cli/github` has `draft = true`, and that of `web/github` has `draft = false`

#### Scenario: A setting that no release takes

- **WHEN** `[integrations.github]` names `draft = true` and holds no release table
- **THEN** the policy is unreadable naming `[integrations.github]` and `draft`

#### Scenario: A site with nothing to use it

- **WHEN** `[integrations.jira]` names `site` alone
- **THEN** the policy is unreadable naming `[integrations.jira]` and `site`
