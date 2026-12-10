## MODIFIED Requirements

### Requirement: The alchemy adapter's settings

`stage` SHALL be required. `stack` SHALL default to the installation's
component's name, `folder` to the checkout's root, `.`, and `program`
to `alchemy.run.ts`, the program's file in `folder`. Every run SHALL run
in `folder`. Credentials SHALL be handed by value, each in the variable
the installation names.

#### Scenario: A stage alone

- **WHEN** an installation of the component `control-plane` names `target.alchemy = { stage = "production" }`
- **THEN** the stack is `control-plane`, every run runs in the checkout's root, and the program is `alchemy.run.ts`

#### Scenario: A program in a folder of its own

- **WHEN** an installation names `target.alchemy = { stage = "staging", folder = "workers/control-plane" }`
- **THEN** every run runs in `workers/control-plane` of the checkout, with the program `alchemy.run.ts` there

### Requirement: The alchemy adapter deploys the program at the version's revision

The adapter's apply SHALL run `alchemy deploy <program> --stage
<stage> --yes`, once, in the checkout at the revision the verified index
names (`at_revision = true`), and so SHALL be refused where the checkout
is at another revision or holds a change to a tracked file.

#### Scenario: A stage deployed

- **WHEN** the version `1.2.0` of `control-plane` is applied to an installation naming `stage = "production"`, with the checkout at the index's revision
- **THEN** `alchemy` is run once with `deploy`, `alchemy.run.ts`, `--stage`, `production` and `--yes`, seeing `TIMBER_INDEX`, `TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES` and `TIMBER_AT`

#### Scenario: A checkout at another revision

- **WHEN** the checkout's head is not the revision the index names
- **THEN** the apply is refused naming both revisions, and `alchemy` is not run

### Requirement: No run of alchemy reads the host's own Alchemy or Cloudflare settings

Each run SHALL see no variable of the host's beginning `ALCHEMY_` or
`CLOUDFLARE_`, and SHALL see `ALCHEMY_HOME` set to the operation's own
empty folder and `ALCHEMY_TELEMETRY_DISABLED` set to `1`, so that no
profile of the host's is read; a credential the installation names is
set after (118, `timber-keeps-no-credential`).

#### Scenario: A host signed in to Alchemy

- **WHEN** timber runs with `ALCHEMY_PROFILE`, `ALCHEMY_STAGE` and `CLOUDFLARE_API_TOKEN` set, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }`
- **THEN** each run sees no `ALCHEMY_PROFILE` and no `ALCHEMY_STAGE`, sees `ALCHEMY_HOME` a folder of its own, empty, and sees `CLOUDFLARE_API_TOKEN` set to the text of the file `cf-production` names

## REMOVED Requirements

### Requirement: timber ships the alchemy adapter

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "timber ships the alchemy adapter that an installation names".

## ADDED Requirements

### Requirement: timber ships the alchemy adapter that an installation names

timber SHALL ship a definition named `alchemy`, read by the same reader
as a host's or a repository's, and bound on every host under that name.
A host's or a repository's `[adapters.alchemy]` SHALL stand over it
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: An installation that names alchemy

- **WHEN** the repository's file names `[installations.control-plane.production.target.alchemy]` with `stage = "production"`, and neither the host nor the repository defines `alchemy`
- **THEN** an apply of `production` runs timber's own `alchemy` definition

#### Scenario: The shipped definition reads

- **WHEN** timber's own `alchemy` definition is read
- **THEN** it reads with no refusal, its settings `stage`, `stack`, `folder` and `program`, its credentials handed by value
