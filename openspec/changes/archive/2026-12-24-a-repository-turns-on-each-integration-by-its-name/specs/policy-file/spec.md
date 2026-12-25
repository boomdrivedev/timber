## MODIFIED Requirements

### Requirement: An installation is declared under its component

An installation SHALL be declared as `[installations.<name>]` where no
component is declared and `[installations.<component>.<name>]` where
components are (C.10), or by an integration's release table
(`integrations`).

#### Scenario: An installation of one of two components

- **WHEN** the file declares `lib` and `web`, and `[installations.web.site]` names `channel = "stable"`
- **THEN** `site` is an installation of `web`, following `stable` of `web`

#### Scenario: An installation that a release table declares

- **WHEN** the file declares `cli`, and `[integrations.github.releases.cli]` names `channel = "stable"`
- **THEN** `github` is an installation of `cli`, following `stable` of `cli`

### Requirement: The repository defines the adapters its installations name under `[adapters.<name>]`

The profile SHALL read `[adapters]` as a table of tables, each an
adapter's definition, and SHALL carry with an installation's target the
definition of the adapter it names, as written, where the file writes
one, and none where it does not. Of a definition it SHALL judge the names
of the keys alone, and of one that names `release` its form too
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: An installation whose adapter the repository defines

- **WHEN** the file defines `[adapters.fly]` and `[installations.web.production]` names `target.fly = { app = "acme-web" }`
- **THEN** the installations answer `production` of `web` with its target `fly`, its settings, and the definition `[adapters.fly]` as written

#### Scenario: An adapter the repository does not define

- **WHEN** the file defines no `[adapters.alchemy]` and an installation names `target.alchemy`
- **THEN** the installation's target is `alchemy` with no definition carried

#### Scenario: A definition the profile does not judge

- **WHEN** the file defines `[adapters.fly]` holding `apply = "flyctl deploy"`, a known key whose value is not of its form
- **THEN** the installations answer carries that definition as written, and the profile answers no refusal of it

### Requirement: Every table of the file is held to the keys it knows

The profile SHALL hold these tables to the keys that timber reads there:
the top level, each signer's, each root's, `[acceptance]`, `[layout]`,
`[upstream]`, each entry of a `require`, `[cache]`, each channel's, each
installation's with its `runs` and its `agents`, each `[[component]]`, each
projection's, `[version]`, `[build]`, each build output's, each adapter
definition's, `[workflow]` and `[secrets]`. An integration's table and a
release's SHALL be held to theirs as `integrations` says.

#### Scenario: A misspelled key in each table

- **WHEN** each of these tables in turn holds one key that is a known key of it with one letter left out
- **THEN** each answer names that table, that key and the known key

#### Scenario: A signer's verifier misspelled

- **WHEN** `[signers.main]` names `wrokflow` and `kinds`
- **THEN** the answer names `[signers.main]`, `wrokflow` and `workflow`

#### Scenario: A key in an adapter's definition

- **WHEN** `[adapters.fly]` holds `setings`, and no installation names `fly`
- **THEN** the answer names `[adapters.fly]`, `setings` and `settings`

#### Scenario: A key of what runs a release

- **WHEN** `[integrations.github.releases.cli]` names `runs = { cii = "github-actions" }`
- **THEN** the answer names that table's `runs`, `cii` and `ci`

### Requirement: A name that the writer chooses is never an unknown key

A name that the writer chooses SHALL NOT be judged: a channel's, an
installation's, an integration's, a component's, a signer's, a root's, an output's, an
adapter's, and in an adapter's definition a setting's, a variable's and a
program's. What an installation writes under `target.<adapter>`, and
each setting of a release's or an integration's table, SHALL be left to the
adapter that reads it.

#### Scenario: A channel of the writer's own

- **WHEN** the file holds `[channels.stabel]` with `policy = "manual"`
- **THEN** the channels answer lists `stabel`, and nothing is refused

#### Scenario: A setting that the adapter refuses

- **WHEN** an installation's `target.nix_cache` holds a setting that the adapter does not read
- **THEN** the policy is answered, and the adapter's reading refuses the setting

### Requirement: A setting that timber does not read yet says so

`tells` in an adapter's definition, and `approvals` in a channel's, an
installation's, a release's or an `agents` table SHALL be refused as unknown keys, in
words that say that this timber does not know the setting yet, and to
remove it until the timber that runs reads it. No closest key SHALL be
named for one.

#### Scenario: Integrations

- **WHEN** the file defines `[adapters.linear.tells.deployment]`
- **THEN** the answer names `[adapters.linear]` and `tells`, and says that this timber does not know it yet

#### Scenario: A number of approvals

- **WHEN** `[channels.stable]` names `approvals = 2`
- **THEN** the answer names `[channels.stable]` and `approvals`, says that this timber does not know it yet, and does not name `approvers`

## ADDED Requirements

### Requirement: A GitHub release's `assets` is read as `files`

Where an `[installations]` table names `target.github_release` with
`assets`, and the file defines no `[adapters.github_release]`, the profile
SHALL carry the setting as `files`, its value as written, at each revision.
A table that names both SHALL make the file unreadable naming the table,
`assets` and `files`. `assets` in an integration's release table SHALL be
carried as written, and so refused by the adapter.

#### Scenario: A release named the old way

- **WHEN** `[installations.cli.github]` names `target.github_release = { credential = "CLI_RELEASES", assets = ["cli.tar.gz"] }`
- **THEN** the installation's target is `github_release` with `credential = "CLI_RELEASES"` and `files = ["cli.tar.gz"]`

#### Scenario: Both names

- **WHEN** a `target.github_release` names `assets` and `files`
- **THEN** the policy is unreadable naming the installation's table, `assets` and `files`

#### Scenario: The old name in a release table

- **WHEN** `[integrations.github.releases.cli]` names `assets = ["cli.tar.gz"]`
- **THEN** `timber check` is refused naming `cli/github`, `assets` and `files`
