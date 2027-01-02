# alchemy-adapter Specification

## Purpose
timber's own adapter for a stage of an Alchemy program, `alchemy`: a
definition timber ships, which deploys the program at the version's
revision to the stage an installation names and reads the version the
stage runs from the stack's output.

## Requirements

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

The adapter's apply SHALL run the program's own `alchemy deploy <program>
--stage <stage>`, once, in a worktree at the revision the verified index names
(`at_revision = true`), wherever the checkout is.

#### Scenario: A stage deployed

- **WHEN** the version `1.2.0` of `control-plane` is applied to an installation naming `stage = "production"`, and timber runs with no terminal
- **THEN** the program's own `alchemy` is run once with `deploy`, `alchemy.run.ts`, `--stage`, `production` and `--yes`, seeing `TIMBER_INDEX`, `TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES`, `TIMBER_AT` and `TIMBER_PROOF`

#### Scenario: A checkout at another revision

- **WHEN** the checkout's head is not the revision the index names
- **THEN** `alchemy deploy` runs the program of the index's revision, and the checkout stays as it is

### Requirement: The alchemy adapter installs the program's packages

The definition SHALL name `packages = "bun"`, so the program's packages
are installed from its own lockfile before the deploy and before the
read, which loads the program too (`adapter-definitions`).

#### Scenario: A fresh checkout

- **WHEN** a stage is applied in a checkout whose program has a `bun.lock` and no `node_modules`
- **THEN** `bun install --frozen-lockfile --ignore-scripts` is run in the program's folder, and then `alchemy deploy`

#### Scenario: An install that fails

- **WHEN** the install exits 1
- **THEN** the apply answers unreadable in bun's last lines, and `alchemy deploy` is not run

### Requirement: The alchemy adapter runs the Alchemy that the lockfile fixes

Each run of `alchemy` SHALL be of the package that the program's own lockfile
fixes, by `bun x --no-install --bun alchemy`, so a later merge changes nothing
of how an older version deploys, and the host needs no `alchemy`. Where the
program's packages hold none, a run before it SHALL fail saying to add it, and
neither one on the `PATH` nor one of a folder above the version's own SHALL run.

#### Scenario: Another Alchemy in the shell

- **WHEN** the version's lockfile fixes one Alchemy, and the shell's `PATH` holds a newer one
- **THEN** the read, the deploy and the report are each run by the lockfile's

#### Scenario: A program without Alchemy in its packages

- **WHEN** the lockfile holds no `alchemy`, and the shell's `PATH` holds one
- **THEN** the apply answers unreadable saying to add `alchemy` and commit the lockfile, and none is run

### Requirement: The alchemy adapter names Alchemy's own store on a disk

The definition SHALL name `state = ".alchemy/state/{{stack}}/{{stage}}"`, where
Alchemy's `localState` keeps a stage, so a deploy whose state is there is refused
and a worktree in which one left some stays (`adapter-definitions`). What else
Alchemy writes under `.alchemy`, such as its log, SHALL keep no worktree.

#### Scenario: A program that keeps its state elsewhere

- **WHEN** a deploy writes `.alchemy/log/` in its worktree and no `.alchemy/state/`
- **THEN** the worktree goes away with the apply

### Requirement: The alchemy adapter's deploy asks in a terminal and is given yes in a job

Where a person is at timber's terminal and the run carries no yes, the
deploy SHALL have the terminal and SHALL be given no `--yes`, so Alchemy
shows its plan and asks the person there, and their answer decides. In
every other run the deploy SHALL be given `--yes` and no terminal: in a
job, with no terminal, with `timber apply --yes`, and under a start that
`--params` gives, whatever its standard input is. The definition names
`asking = { job = ["--yes"] }`.

#### Scenario: A stage deployed from a terminal

- **WHEN** the version `1.2.0` of `control-plane` is applied to an installation naming `stage = "production"`, and a person runs `timber apply` in a terminal without `--yes`
- **THEN** the program's own `alchemy` is run once with `deploy`, `alchemy.run.ts`, `--stage` and `production`, with the terminal as its standard input and output, so Alchemy shows its plan and asks the person there

#### Scenario: A stage deployed by a start of the drive, in a terminal

- **WHEN** a computer runs `timber apply --yes --params <file>` for a start that it took from its drive, and its standard input and output are a terminal
- **THEN** the program's own `alchemy` is run once with `deploy`, `alchemy.run.ts`, `--stage`, `production` and `--yes`, and nobody is asked

### Requirement: No run of alchemy reads the host's own Alchemy or Cloudflare settings

Each run SHALL see no variable of the host's beginning `ALCHEMY_` or
`CLOUDFLARE_`, and SHALL see `ALCHEMY_HOME` set to the operation's own
empty folder and `ALCHEMY_TELEMETRY_DISABLED` set to `1`, so that no
profile of the host's is read; a credential the installation names is
set after (118, `timber-keeps-no-credential`).

#### Scenario: A host signed in to Alchemy

- **WHEN** timber runs with `ALCHEMY_PROFILE`, `ALCHEMY_STAGE` and `CLOUDFLARE_API_TOKEN` set, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** each run sees no `ALCHEMY_PROFILE` and no `ALCHEMY_STAGE`, sees `ALCHEMY_HOME` a folder of its own, empty, and sees `CLOUDFLARE_API_TOKEN` set to the installation's credential `CF_PRODUCTION`

### Requirement: The alchemy adapter reads the stack's output

The adapter's read SHALL run the program's own `alchemy state read
<stack>/<stage>/output --config <program>`, and take the index from
`/timber/index` and the time from `/timber/at` of its answer. A program
SHALL return `timber`, holding `TIMBER_INDEX` as `index` and
`TIMBER_AT` as `at`, among its stack's outputs for the adapter to read
what the stage runs (89, 91). Each run of `alchemy` that a read makes SHALL be
`bun x --no-install --bun alchemy`.

#### Scenario: A stage deployed by timber

- **WHEN** `alchemy state read control-plane/production/output --config alchemy.run.ts` prints `{"url": "https://app.example.com", "timber": {"index": "sha256:<i2>", "at": "2026-12-08T10:00:00Z"}}`
- **THEN** current answers `sha256:<i2>`, and report answers it converged at `2026-12-08T10:00:00Z`

#### Scenario: A stage never deployed

- **WHEN** `alchemy state read` prints `null`, and `alchemy state list control-plane/production --config alchemy.run.ts` exits 1 saying `control-plane/production: path does not exist`
- **THEN** current answers absent, and an apply goes on to deploy the stage

#### Scenario: A stage whose first deploy stopped half way

- **WHEN** `alchemy state read` prints `null`, and `alchemy state list` lists the stage or fails with other words
- **THEN** current answers unreadable, and never absent

### Requirement: What Alchemy says before its answer is no part of it

What Alchemy, its state store or the program prints on standard output before
the answer of a read, `null` among the answers, SHALL be no part of it, before a
deploy and after it alike (`adapter-definitions`).

#### Scenario: An Alchemy that speaks before its answer

- **WHEN** `alchemy state read` prints `Refreshing Cloudflare State Store credentials` and the store's `url:`, each on a line, and then the stack's output, or `null` for a stage never deployed
- **THEN** current and report answer what the output holds, and absent for the stage never deployed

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
