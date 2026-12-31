# integrations Specification

## Purpose
The tables `[integrations.<name>]` of `.config/timber.toml`: how a
repository turns a tool on and off by its name, what each adapter gives an
integration, and how each release table becomes an installation.

## Requirements

### Requirement: A table turns on an integration by its name

A table `[integrations.<name>]` SHALL turn on the integration `<name>`,
whose adapter is the one that `adapter` names, or `<name>` where the table
names none. A table with no `on` SHALL be on. An `on` that is no boolean,
or an `adapter` that is no string, SHALL make the file unreadable naming
the table and the key
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys`).

#### Scenario: The adapter's own name

- **WHEN** the file declares the component `cli`, and `[integrations.github.releases.cli]` names `channel = "stable"`
- **THEN** the installations answer `github` of `cli`, whose target is `github_release`

#### Scenario: One tool twice

- **WHEN** `[integrations.github]` and `[integrations.mirror]`, which names `adapter = "github"`, each hold a table `releases.cli`
- **THEN** the installations answer `github` and `mirror` of `cli`, each with the target `github_release`

#### Scenario: An on that is no boolean

- **WHEN** `[integrations.github]` names `on = "no"`
- **THEN** the policy is unreadable naming `[integrations.github]` and `on`

### Requirement: An integration that is off has no installation

An integration whose table names `on = false` SHALL declare no installation
and make no channel, whatever its release tables hold. Its tables SHALL
still be held to the keys that timber knows. A release table of a component
that the file does not declare SHALL be left while it is off. Turned on
again, it SHALL declare what its tables name.

#### Scenario: Off, with its settings kept

- **WHEN** `[integrations.github]` names `on = false` and `[integrations.github.releases.cli]` names `channel = "stable"` and `files`
- **THEN** the installations answer no `github`, and timber's workflow sets no token for it

#### Scenario: Off, for a component that has gone

- **WHEN** `[integrations.github]` names `on = false` and holds `releases.gone`, and the file declares no component `gone`
- **THEN** the policy reads, and the installations answer no `github`

#### Scenario: A misspelled key while off

- **WHEN** `[integrations.github]` names `on = false` and `adaptr = "github"`, and holds no release table
- **THEN** the policy is unreadable naming `[integrations.github]` and `adaptr`

### Requirement: A table that names an integration's release while it is off is refused

Where a signer's `installations`, a channel's `followers_see`, an `after` or
a `require` names an installation that an integration's release table would
declare if it were on, the file SHALL be unreadable, naming that table, the
installation and that the integration is off.

#### Scenario: A signer's list

- **WHEN** `[signers.releases]` names `installations = ["cli.github"]`, and `[integrations.github]`, which holds `releases.cli`, names `on = false`
- **THEN** the policy is unreadable naming `[signers.releases]`, `cli.github` and that `[integrations.github]` is off

### Requirement: An integration's adapter is defined by the policy or by timber

An integration's adapter SHALL be the repository's `[adapters.<adapter>]`
where the policy defines one, and otherwise timber's own definition of an
integration by that name. An adapter that neither defines SHALL make the
policy unreadable, naming the integration's table, the adapter and the
adapters that timber gives
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A tool that nothing defines

- **WHEN** the file holds `[integrations.linear]`, and defines no `[adapters.linear]`
- **THEN** the policy is unreadable naming `[integrations.linear]`, `linear` and `github`

#### Scenario: A tool that the repository defines

- **WHEN** the file defines `[adapters.tracker]` with `release = "tracker_version"`, and `[integrations.tracker.releases.cli]` names `channel` and `runs`
- **THEN** the installations answer `tracker` of `cli`, whose target is `tracker_version`

#### Scenario: The repository's definition over timber's own

- **WHEN** the file defines `[adapters.github]` with `release = "our_release"`, and holds `[integrations.github.releases.cli]` with a `channel` and `runs`
- **THEN** the target of `github` of `cli` is `our_release`

### Requirement: timber gives the adapter github

timber SHALL give the adapter `github` for integrations, whose releases
install `github_release` and are run by `{ ci = "github-actions" }` where
no table says otherwise. Each version that a release table's channel takes
SHALL so have a GitHub release that carries the files that the table lists
(`a-github-release-target-runs-gh-with-a-token-read-at-use`).

#### Scenario: A release in GitHub Actions

- **WHEN** `[integrations.github.releases.cli]` names `channel = "stable"` and `files = ["cli-x86_64-linux.tar.gz"]` alone
- **THEN** the installations answer `github` of `cli`, following `stable` of `cli`, run by the CI service `github-actions`, its target `github_release` with those `files`

#### Scenario: A release of notes alone

- **WHEN** `[integrations.github.releases.cli]` names `channel = "stable"` and no `files`
- **THEN** an apply of `cli/github` makes a release of the version's notes that carries no file

### Requirement: A release's table is an installation of its component

A table `[integrations.<name>.releases.<component>]` SHALL be the
installation `<name>` of `<component>`, as if `[installations]` declared
it. Its target SHALL be the adapter that the definition names in
`release`. Where the file declares no component, `<component>` SHALL be
`repository`. A component that the file does not declare SHALL make the
file unreadable naming the table and the component.

#### Scenario: Followed, applied and shown

- **WHEN** a landed policy declares `cli/github` by a release table, and its channel moves
- **THEN** each reader of installations treats it as it does one of `[installations]`: the cloud is told what runs it, `timber apply` applies and signs it, `timber status` lists it, and a second `timber apply` runs it again

#### Scenario: A repository with no component

- **WHEN** the file declares no component, and `[integrations.github.releases.repository]` names `channel = "stable"`
- **THEN** the installations answer `github` of no component, as `[installations.github]` would

#### Scenario: A component that is not declared

- **WHEN** the file declares `cli` alone, and holds `[integrations.github.releases.web]`
- **THEN** the policy is unreadable naming `[integrations.github.releases.web]` and `web`

### Requirement: A release's table holds the adapter's settings and an installation's keys

A release's table SHALL hold each key of an installation but `target`, each
with the meaning and the refusals that it has in `[installations]`. Each
other key SHALL be a setting of the adapter that applies the release,
carried as written. `target` SHALL make the file unreadable, naming the
table and that the integration's adapter gives the target.

#### Scenario: A manual release after another installation

- **WHEN** `[integrations.github.releases.cli]` names `channel = "stable"`, `policy = "manual"`, `approvers = ["@release"]` and `files`
- **THEN** `github` of `cli` follows its own made channel `github`, waits on `@release`, and its target's settings are `files` alone

#### Scenario: A setting that the adapter does not read

- **WHEN** `[integrations.github.releases.cli]` names `file = ["cli.tar.gz"]`
- **THEN** `timber check` is refused naming `cli/github`, `file` and the settings that `github_release` reads

#### Scenario: A target of its own

- **WHEN** `[integrations.github.releases.cli]` names `target.github_release = {}`
- **THEN** the policy is unreadable naming `[integrations.github.releases.cli]` and `target`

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

### Requirement: What runs a release is named by its table, its integration or its adapter

A release's `runs` SHALL be its own table's, or else its integration's, or
else its adapter's definition's. Where none names one, the file SHALL be
unreadable naming the release's table and `runs`.

#### Scenario: The integration's runs

- **WHEN** `[integrations.github]` names `runs = { kind = "timber/apply" }`, and its release tables name none
- **THEN** each of its releases is run by the kind `timber/apply`

#### Scenario: No runs anywhere

- **WHEN** the repository's `[adapters.tracker]` names `release` alone, and neither `[integrations.tracker]` nor its `releases.cli` names `runs`
- **THEN** the policy is unreadable naming `[integrations.tracker.releases.cli]` and `runs`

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

### Requirement: An installation's key in an integration's table is refused

A key of an installation but `runs`, such as `channel` or `approvers`, in
`[integrations.<name>]` SHALL make the file unreadable, naming the table,
the key and that a release's table holds it.

#### Scenario: One channel for all releases

- **WHEN** `[integrations.github]` names `channel = "stable"`
- **THEN** the policy is unreadable naming `[integrations.github]`, `channel` and `[integrations.github.releases.<component>]`

### Requirement: A release whose name an installation has is refused

Where an `[installations]` table declares the name of a release's
installation in the same component, the file SHALL be unreadable naming
both tables, whether the integration is on or off.

#### Scenario: The old table beside the new

- **WHEN** the file holds `[installations.cli.github]` and `[integrations.github.releases.cli]`
- **THEN** the policy is unreadable naming both tables and `cli/github`

#### Scenario: The same name in another component

- **WHEN** the file holds `[installations.web.github]` and `[integrations.github.releases.cli]`
- **THEN** the installations answer `github` of `cli` and `github` of `web`

### Requirement: Integrations are read at the landed head, and a release's files at the judging revision

timber SHALL read `[integrations]` and the definitions of its adapters at
the default branch's landed head, as it reads each installation. An apply
of a release SHALL read its `files` at the version's judging revision
(`the-policy-is-read-from-a-landed-revision`).

#### Scenario: A branch that turns a tool on

- **WHEN** a branch adds `[integrations.github.releases.cli]`, which has not landed on the default branch
- **THEN** `timber apply` of `cli/github` finds no such installation

#### Scenario: A file that a later landing adds

- **WHEN** the judging revision of `1.2.0` lists `cli-x86_64-linux.tar.gz`, and the landed head lists `cli-aarch64-darwin.tar.gz` beside it
- **THEN** the apply of `1.2.0` to `cli/github` attaches `cli-x86_64-linux.tar.gz` alone

#### Scenario: A release that was an installation with a target

- **WHEN** the judging revision declares `[installations.cli.github]` with `target.github_release.files`, and the landed head declares `[integrations.github.releases.cli]`
- **THEN** the apply of that version to `cli/github` attaches the outputs that `files` named at the judging revision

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

### Requirement: An integration names what its tell's program sees of the host

`pass_env` in `[integrations.<name>]` SHALL name the host's variables that the
program of the repository's own that tells its tool sees beside the few
(`adapter-definitions`). Its releases SHALL take it too, as any other setting.
Where the integration holds no release table, and no such program tells it of a
deploy, it SHALL make the file unreadable naming the table and `pass_env`.

#### Scenario: A program that needs a variable

- **WHEN** `[integrations.tracker]` names `deployments = true` and `pass_env = ["TRACKER_SITE"]`, and a program of the repository's tells it
- **THEN** the program sees `TRACKER_SITE`

#### Scenario: No deploy to tell of

- **WHEN** `[integrations.tracker]` names `pass_env` alone
- **THEN** the policy is unreadable naming `[integrations.tracker]` and `pass_env`
