# Spec Delta

## ADDED Requirements

### Requirement: A tool's program gets the version's issues

A tell's program SHALL see `TIMBER_ISSUES`, the keys of the version's issues
(`version-issues`) in order with one space between them. It SHALL be unset
where the version has none. Where the version's commits cannot be read, it
SHALL be unset, the program SHALL be run, and the run SHALL say once that the
tool was told no issues, naming why.

#### Scenario: Two issues

- **WHEN** an apply deploys `1.2.0`, whose commits name `SHOP-142` and `SHOP-9`
- **THEN** the program sees `TIMBER_ISSUES=SHOP-9 SHOP-142` at each state

#### Scenario: No issue

- **WHEN** the version's commits name none, and `TIMBER_ISSUES` is set where timber runs
- **THEN** the program sees no `TIMBER_ISSUES`

#### Scenario: Commits that cannot be read

- **WHEN** the history lacks a commit of the version
- **THEN** the program is run for `started` and `succeeded` with no `TIMBER_ISSUES`, and the run names that commit once

### Requirement: A tool's program is told that the version before is inactive

After it told `succeeded`, and only then, an apply SHALL tell each tool that a
repository's own program tells `inactive` for the version before: the one that
the newest counted report before its own names, among those of the same
installation and channel. Where there is none, or it names the version
deployed, it SHALL tell no `inactive`
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@2e9ed38abb8b`).

#### Scenario: A newer version

- **WHEN** `site/production` runs `1.1.0` from `stable` with its report recorded, and an apply deploys `1.2.0`
- **THEN** `tracker` is told `started` and `succeeded` of `1.2.0`, and then `inactive` of `1.1.0`

#### Scenario: A move back

- **WHEN** `stable` moves back from `1.2.0` to `1.1.0`, and an apply deploys it
- **THEN** `tracker` is told `succeeded` of `1.1.0`, and then `inactive` of `1.2.0`

#### Scenario: The same version applied again

- **WHEN** `site/production` runs `1.2.0` with its report recorded, and an apply runs again, or deploys `1.2.0` again
- **THEN** no tool is told `inactive`

#### Scenario: A first deploy

- **WHEN** no counted report of `site/production` on `stable` is recorded, and an apply deploys `1.2.0`
- **THEN** `tracker` is told `started` and `succeeded` alone

#### Scenario: A deploy that fails

- **WHEN** `1.1.0` runs, the deploy of `1.2.0` fails, and the next apply deploys it
- **THEN** the first apply tells no `inactive`, and the second tells it of `1.1.0`

#### Scenario: Another channel

- **WHEN** the newest report of `site/production` is of a version from `beta`, and an apply deploys the first version from `stable`
- **THEN** no tool is told `inactive`

#### Scenario: A tool that timber's own code tells

- **WHEN** `github` and `jira` are told of a deploy by timber's own code, and a version ran before
- **THEN** neither is told `inactive`, and the run says nothing of it

### Requirement: The state inactive names the version before

At `inactive` the program SHALL see `TIMBER_VERSION`, `TIMBER_TAG`,
`TIMBER_INDEX` and `TIMBER_ISSUES` of the version before, and nothing of the
new version. It SHALL see no `TIMBER_FILES`, and timber SHALL read no file of
that version. The other variables SHALL be as at `succeeded`.

#### Scenario: The version before, in variables

- **WHEN** `1.2.0` succeeded on `site/production` after `1.1.0`, whose commits name `SHOP-9`
- **THEN** the program sees `TIMBER_STATE=inactive`, `TIMBER_VERSION=1.1.0`, `TIMBER_TAG=site-v1.1.0`, the index of `1.1.0`, `TIMBER_ISSUES=SHOP-9` and `TIMBER_INSTALLATION=site/production`, and no variable holds `1.2.0`

#### Scenario: Commits of the version before that cannot be read

- **WHEN** the history lacks a commit of `1.1.0`
- **THEN** the program is run for `inactive` with no `TIMBER_ISSUES`, and the run says once that the tool was told no issues of `1.1.0`

### Requirement: An inactive that was not told changes no deploy

A tool that does not take `inactive` SHALL be tried for its minute and named
in the run's output with the version before, as for any other state. Where the
version before cannot be read, the program SHALL not be run for `inactive`,
and the run SHALL say so once for each such tool, with why. Neither SHALL
change the apply's answer or its exit.

#### Scenario: Not taken

- **WHEN** `tracker` takes `started` and `succeeded`, and answers `503` to `inactive`
- **THEN** the run names `tracker`, `site/production`, `1.1.0`, `inactive` and `503`, does not say that `tracker` still shows the deploy as started, and exits as it would

#### Scenario: Reports that cannot be read

- **WHEN** `1.2.0` succeeded, and the drive store does not answer the installation's reports
- **THEN** `tracker` is told no `inactive`, and the run says that it was not told which version `1.2.0` replaced, with the drive store's words

## MODIFIED Requirements

### Requirement: A deploy succeeded once its report is recorded

An apply SHALL tell `succeeded` once it signed its report and the drive store
recorded it, whether or not the store then takes the attach. An apply that
finds the version running and its report recorded SHALL tell nothing. One
that finds the version running and records a report that was missing SHALL
tell `succeeded`
(`timbers-forge-entry-names-the-version-it-applied@d6d3ced141a1`,
`timber-records-a-report-before-it-attaches-it@138b591e69d1`).

#### Scenario: After the report

- **WHEN** an apply deploys `1.2.0` and signs its report
- **THEN** each tool is told `succeeded` after the report is signed and recorded

#### Scenario: Applied again

- **WHEN** the installation runs the head already, and its newest report names it
- **THEN** no tool is told anything

#### Scenario: A report made again

- **WHEN** the installation runs the head already, no report names it, and the apply signs one
- **THEN** each tool is told `succeeded` and no `started`

#### Scenario: A report that the store refuses

- **WHEN** an apply deploys `1.2.0` and records its report, and the store refuses the attach
- **THEN** each tool is told `started` and `succeeded`, once each, and the apply's answer holds the store's words

#### Scenario: A recorded report attached later

- **WHEN** the store refused the attach of a recorded report, and the next apply finds the version running and attaches that report
- **THEN** no tool is told anything, and no second report is signed

### Requirement: The version's files are read before the tool's minute

Before a tool's program is told a state other than `inactive`, timber SHALL
read the version's files for it, in a minute of their own that ends before the tool's minute begins. A
read that failed SHALL be tried again within that minute, and one that still
runs when the minute ends SHALL be ended, with nothing of it left running
after the command. The program SHALL then not be run for that state.

#### Scenario: Files that take 40 seconds

- **WHEN** the read of the version's files takes 40 seconds, and the tool is up
- **THEN** its program is run with the whole of its own minute

#### Scenario: Files that take longer than a minute

- **WHEN** the version's store answers nothing for longer than a minute
- **THEN** the read is ended when its minute is over, the program is not run, and the run says that the tool was told nothing of this state, since the version's files were not read in a minute

### Requirement: A tool's program gets the deploy in variables

A tell's program SHALL be run as written, with no shell and no terminal, in
the checkout. It SHALL see what an apply's run sees, and `TIMBER_DRIVE`,
`TIMBER_INSTALLATION` as `<component>/<installation>`, `TIMBER_CHANNEL`,
`TIMBER_STATE` as `started`, `succeeded`, `failed` or `inactive`, `TIMBER_ADDRESS`,
`TIMBER_RUN`, the address of the run, and `TIMBER_WHY`, why it failed. One
that has no value SHALL be unset.

#### Scenario: A deploy that succeeded in a job

- **WHEN** a job of GitHub Actions deploys `1.2.0` of `site`, whose channel is `stable`, to `production` at `https://acme.example`
- **THEN** the program sees `TIMBER_VERSION=1.2.0`, `TIMBER_INSTALLATION=site/production`, `TIMBER_CHANNEL=stable`, `TIMBER_STATE=succeeded`, `TIMBER_ADDRESS=https://acme.example`, the drive, and in `TIMBER_RUN` the address of that job's run

#### Scenario: A host with no address to give

- **WHEN** a host deploys to an installation that names no `address`, and `TIMBER_RUN` is set where timber runs
- **THEN** the program sees no `TIMBER_ADDRESS`, no `TIMBER_RUN` and no `TIMBER_WHY`

#### Scenario: A repository with no component

- **WHEN** the file declares no component, and an apply deploys to `production`
- **THEN** the program sees `TIMBER_INSTALLATION=repository/production`

#### Scenario: Braces in an argument

- **WHEN** a tell names `program = ["tracker", "{{version}}"]`
- **THEN** the program is given `{{version}}` as written
