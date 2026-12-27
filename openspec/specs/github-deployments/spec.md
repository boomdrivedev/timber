# github-deployments Specification

## Purpose
Says what timber keeps on GitHub for each deploy that a repository turned on: one deployment of the version's tag, its states, and which installations have one.

## Requirements

### Requirement: GitHub gets one deployment of the version's tag for each deploy

timber's adapter `github` SHALL, when a deploy starts, create one deployment
in the checkout's repository. Its ref SHALL be the version's tag, and its
name the component and the installation, joined. Its payload SHALL name the
drive, the component, the installation, the channel and the version. It SHALL
ask for no status check and no merge
(`timbers-action-records-each-deploy-on-github@668db2147bec`).

#### Scenario: A deploy that starts

- **WHEN** `1.2.0` of `site`, whose tag is `site-v1.2.0`, starts to deploy to `production` from `stable`
- **THEN** GitHub is asked for one deployment with the ref `site-v1.2.0` and the name `site-production`, an empty list of required checks, no automatic merge, and the five names in its payload

#### Scenario: An answer lost on the way

- **WHEN** GitHub makes the deployment, the answer does not arrive, and timber tries again
- **THEN** the deployment with no status is used, and no second one is made

### Requirement: The deployment's status follows the deploy

The deployment SHALL have the status `in_progress` once the deploy started,
`success` with the installation's address once it succeeded, and `failure`
with why once it failed. Why SHALL be the line that every tool is told, cut
at 140 characters, and no word of the target's. Each status
SHALL carry the address of the run where there is one
(`timbers-forge-entry-names-the-version-it-applied@d6d3ced141a1`).

#### Scenario: A deploy that succeeds

- **WHEN** a job deploys to `site/production` at `https://acme.example`, and its report is signed
- **THEN** the one deployment has `in_progress` and then `success`, `success` with `https://acme.example`, and each with the address of the job's run

#### Scenario: A deploy that fails

- **WHEN** the deploy to `site/production` started, and the target's program exits 3 with words of its own
- **THEN** the deployment has the status `failure` with `the target's apply ended with exit code 3 (site/production)`, and no request to GitHub holds the program's words

#### Scenario: An installation with a long name

- **WHEN** a deploy fails, and its line has more than 140 characters for the installation's name
- **THEN** the status holds the first 140 of them

### Requirement: A state with no deployment of its own apply finds or makes one

Where an apply made no deployment, `failed` SHALL make one and set its
status, and SHALL change no other. `succeeded` SHALL set the status of the
newest deployment of that drive, installation, channel and version, unless
it is active already, and SHALL make one where there is none.

#### Scenario: Refused before it started

- **WHEN** `1.2.0` runs with an active deployment, and a new apply of it is told as failed with no `started`
- **THEN** a second deployment has the status `failure`, and the first stays active

#### Scenario: A report made again

- **WHEN** the newest deployment of `1.2.0` has the status `failure`, and an apply that finds `1.2.0` running signs the report
- **THEN** that deployment has the status `success`, and no other is made

### Requirement: A newer deploy makes the earlier ones inactive

Once a deploy succeeded, timber SHALL mark `inactive` each other deployment
of the same drive, component, installation and channel that is neither
inactive nor failed. It SHALL leave each deployment whose payload names
another, or that timber did not make.

#### Scenario: The version before

- **WHEN** `1.1.0` is active on `site/production` from `stable`, and `1.2.0` succeeds there
- **THEN** the deployment of `1.1.0` is inactive, and that of `1.2.0` is active

#### Scenario: A deploy that was cut off

- **WHEN** a run was killed and left `in_progress`, and the next deploy of that installation and channel succeeds
- **THEN** the deployment that was left is inactive

#### Scenario: One that another tool made

- **WHEN** a deployment with the same name holds no payload of timber's
- **THEN** its status is left as it is

### Requirement: Only an installation that anyone can open is shown on GitHub

GitHub SHALL be told of a deploy only where the installation has an address
whose host is public: a name of more than one label that does not end in
`localhost`, `local`, `internal`, `test` or `home.arpa`, or an IP address in
a public range. For any other the run SHALL say once that GitHub shows no
deploy of it, and why, whether or not a key is there, and no key SHALL be read
(`a-forge-shows-a-deploy-only-where-anyone-can-open-it@878d842c2b62`).

#### Scenario: A public address

- **WHEN** `site/production` names `address = "https://acme.example"`
- **THEN** GitHub is told of its deploys

#### Scenario: No address

- **WHEN** `api/production` names no `address`
- **THEN** GitHub is asked nothing, and the run says that `api/production` has no address

#### Scenario: No address and no credential

- **WHEN** `[integrations.github]` names `deployments = true` and no `credential`, and a host deploys to `api/production`, which names no `address`
- **THEN** the run says once that `api/production` has no address, and names no `credential`

#### Scenario: Addresses of one host or one network

- **WHEN** an installation's address has the host `site.localhost`, `deneb`, `127.0.0.1`, `10.0.0.8`, `[::1]` or `nas.home.arpa`
- **THEN** GitHub is asked nothing, and the run names the address

### Requirement: A job tells GitHub with its own token

Where `github-actions` runs the deploy, timber's adapter `github` SHALL be
handed the job's own token, `TIMBER_GITHUB_TOKEN`, whatever `credential` the
integration names, and no place SHALL be read for it. Anywhere else it SHALL
be handed the key that `credential` names. `gh` SHALL see no other token or
setting of the host's (`timber-keeps-no-credential`).

#### Scenario: In a job

- **WHEN** `[integrations.github]` names `deployments = true` and no `credential`, and a job deploys
- **THEN** GitHub is told with the job's token, and no store is read for it

#### Scenario: On a host with no credential

- **WHEN** the same table stands, and a host deploys to an installation at a public address
- **THEN** the deploy succeeds, GitHub is asked nothing, and the run names `[integrations.github]` and `credential`

#### Scenario: A job that sets no token

- **WHEN** a job whose file was written before `deployments` deploys
- **THEN** the deploy succeeds, and the run names `github` and `TIMBER_GITHUB_TOKEN`
