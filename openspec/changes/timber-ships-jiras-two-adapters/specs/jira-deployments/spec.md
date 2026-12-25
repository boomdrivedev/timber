# Spec Delta

## Purpose

Says what timber tells Jira of each deploy that a repository turned on: one deployment on the version's issues, its state, and which deploys Jira is not told of.

## ADDED Requirements

### Requirement: Jira gets one deployment for each move that is deployed

timber's adapter `jira` SHALL tell Jira of one deployment for each move of the
channel that an apply deploys to an installation. The deployment SHALL name
the component, the version, the installation, and the version's issues, and
SHALL carry the address of the run, or the installation's own where the run
has none.

#### Scenario: A deploy in a job

- **WHEN** a job deploys `1.2.0` of `site`, whose commits name `SHOP-9` and `SHOP-142`, to `production` at `https://acme.example`
- **THEN** Jira holds one deployment on `SHOP-9` and `SHOP-142`, which names `site`, `1.2.0` and `site/production` and carries the address of that run

#### Scenario: The same move deployed again

- **WHEN** a deploy of a move failed, and the next apply deploys the same move
- **THEN** Jira holds one deployment of it, with the state of the second apply

#### Scenario: Back to a version deployed before

- **WHEN** `stable` moves from `1.2.0` back to `1.1.0`, and it is deployed
- **THEN** Jira holds a new deployment of `1.1.0`, later in order than that of `1.2.0`

### Requirement: The deployment's state follows the deploy

The deployment SHALL be `in_progress` once the deploy started, `successful`
once it succeeded, and `failed`, with the line that every tool is told, once
it failed. That line SHALL be the only word of a failure that Jira is told. An
apply that failed before it started SHALL change no deployment that Jira holds
as successful.

#### Scenario: A deploy that fails

- **WHEN** the target's apply exits 3
- **THEN** the deployment is `failed` with `the target's apply ended with exit code 3 (site/production)`, and no request holds a word of the target's

#### Scenario: Refused before it started

- **WHEN** Jira holds the move's deployment as successful, and a new apply of it is told as failed with no `started`
- **THEN** the deployment stays successful

### Requirement: Jira shows what kind of installation it is by its name

An installation named `development`, `testing`, `staging` or `production`
SHALL be of that kind in Jira. Any other SHALL be of no kind, and SHALL be
shown by its own name.

#### Scenario: Two installations

- **WHEN** `1.2.0` is deployed to `site/production` and to `site/eu-west`
- **THEN** Jira holds the first as production and the second as unmapped, named `site/eu-west`

### Requirement: Jira is read before it is told

Before it tells a state, timber SHALL read the deployment that Jira holds for
that move and installation, and SHALL send nothing where Jira holds that state
of that version already. What it sends SHALL be numbered above what Jira
holds, so Jira keeps the newer.

#### Scenario: An answer lost on the way

- **WHEN** Jira takes `successful`, the answer does not arrive, and timber tries again
- **THEN** the second try finds the state, sends nothing, and the state counts as told

#### Scenario: Applied again

- **WHEN** the installation runs the version already, with its report recorded
- **THEN** Jira is asked nothing

### Requirement: A deploy with no address is not told to Jira

Where the installation names no `address`, Jira SHALL be asked nothing, no key
SHALL be read, and the run SHALL say once that Jira is not told of the deploy
since the installation names no address. Any address SHALL do, one that not
everyone can open among them, since only the site's own members see it.

#### Scenario: No address

- **WHEN** `[integrations.jira]` names `deployments = true` and `api/production` names no `address`
- **THEN** the deploy succeeds, Jira is asked nothing, and the run says once that `api/production` names no address

#### Scenario: An address inside a network

- **WHEN** the installation's address is `https://deneb.internal`
- **THEN** Jira is told of its deploys

### Requirement: A deploy whose version has no issue is not told to Jira

Where the version's commits name no issue, or cannot be read, Jira SHALL be
asked nothing, no key SHALL be read, and the run SHALL say once which it is.
Where Jira answers that it knows none of the issues, that answer SHALL be
final: the run SHALL say it once, and Jira SHALL be told no later state of
that deploy.

#### Scenario: No commit names an issue

- **WHEN** an apply deploys `1.2.1`, whose commits name no key
- **THEN** Jira is asked nothing, and the run says once that the commits of `1.2.1` name no issue

#### Scenario: Commits that cannot be read

- **WHEN** the history lacks a commit of `1.2.1`
- **THEN** the deploy succeeds, Jira is asked nothing, and the run names that commit, and does not say that there is no issue

#### Scenario: Keys that are no issue

- **WHEN** the version's commits name `UTF-8` alone, and Jira knows no such issue
- **THEN** Jira is asked once, not again for a minute, and the run says once that Jira knows none of `UTF-8`

### Requirement: Jira takes 500 issues of one deploy

Where the version has more than 500 issues, Jira SHALL be told of the first
500 in order, and the run SHALL say once how many were left out.

#### Scenario: A version of 520 issues

- **WHEN** an apply deploys a version whose commits name 520 issues
- **THEN** Jira is told of 500 of them, and the run says that 20 were left out

### Requirement: Jira is told with the site's own OAuth credential

The key SHALL be `<client id>:<client secret>` of an OAuth credential that the
site's administrator made, one entry of the installation's place, wherever the
deploy runs, a job of GitHub Actions among them. timber SHALL send it to
`https://api.atlassian.com` alone, for a token of a short life, and SHALL send
the policy's site no key. One of another form SHALL stop the telling with
nothing sent, naming the form.

#### Scenario: In a job

- **WHEN** a job deploys, and `[integrations.jira]` names `credential = "JIRA_DEPLOYS"`
- **THEN** `JIRA_DEPLOYS` is read from the place of the installation, and the job's own token is not used

#### Scenario: A key of another form

- **WHEN** `JIRA_DEPLOYS` holds no `:`
- **THEN** the deploy succeeds, Jira is sent nothing, and the run names `<client id>:<client secret>` and not the key's text

#### Scenario: Jira repeats the key

- **WHEN** Jira refuses each try with words that hold the client secret or the token that it gave
- **THEN** the run names the status, and holds neither
