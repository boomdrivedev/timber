## RENAMED Requirements

- FROM: `### Requirement: An environment's target table gives the definition's settings and no other`
- TO: `### Requirement: An installation's target table gives the definition's settings and no other`

- FROM: `### Requirement: A credential's variable is the environment's own`
- TO: `### Requirement: A credential's variable is the installation's own`

## MODIFIED Requirements

### Requirement: A definition holds its keys and no other

A definition SHALL be a table whose keys are `settings`, `credentials`,
`drop`, `env`, `at_revision`, `folder`, `apply` and `read`, of which
only `apply` is required. Any other key, or a key of another form, SHALL
make the definition unreadable, naming the definition's table, where it
is written, and the key (C.12,
`timber-meets-each-system-through-an-adapter`).

#### Scenario: A command line in a definition

- **WHEN** the repository's `[adapters.fly]` names `command = "flyctl deploy"` beside its `apply`
- **THEN** an apply of an installation that names `fly` is unreadable naming `[adapters.fly]`, `.config/timber.toml` and `command`, and no program is run

#### Scenario: A definition with no apply

- **WHEN** the host's bindings file defines `[adapters.fly]` with `settings` and no `apply`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.fly]` and `apply`

### Requirement: The apply is a list of runs

`apply` SHALL be a non-empty list of runs, each a non-empty list of
strings: the program, found on `PATH`, and its arguments, each one
argument as written once its placeholders are filled. No run SHALL pass
through a shell.

#### Scenario: An apply of no runs

- **WHEN** a definition names `apply = []`
- **THEN** the definition is unreadable naming `apply`

#### Scenario: An argument that holds a space

- **WHEN** a run is `["tool", "--note", "{{note}}"]` and the installation gives `note = "two words"`
- **THEN** the program `tool` is given two arguments, `--note` and `two words`

### Requirement: A definition's settings are named, each required or given a default

`settings` SHALL map each setting's name to a table holding at most
`default`, a string. A setting with no default SHALL be required. A
default MAY name `{{component}}` and `{{installation}}`. A setting named
`credentials`, or one whose table holds any key but `default`, SHALL
make the definition unreadable naming it.

#### Scenario: A default from the component

- **WHEN** a definition names `settings.stack = { default = "{{component}}" }`, and an installation of the component `control-plane` gives no `stack`
- **THEN** the setting `stack` is `control-plane`

#### Scenario: A setting named credentials

- **WHEN** a definition names `settings.credentials = {}`
- **THEN** the definition is unreadable naming `settings.credentials`

### Requirement: An installation's target table gives the definition's settings and no other

An installation's table under `target.<adapter>` SHALL hold the
definition's settings, each a string, and `credentials`. A key the
definition does not name, a setting that is no string, or a required
setting left out SHALL answer desired, current and apply unreadable,
naming the installation and the key, and no program SHALL be run (45).

#### Scenario: A key the adapter does not read

- **WHEN** an installation's `target.alchemy` names `stage = "production"` and `region = "eu"`
- **THEN** desired, current and apply answer unreadable naming the installation and `region`, and no program is run

#### Scenario: A required setting left out

- **WHEN** an installation's `target.alchemy` names no `stage`
- **THEN** apply answers unreadable naming the installation and `stage`, and no program is run

### Requirement: Placeholders name the settings and what timber gives

A string of a run, of `env` or of `folder` SHALL name `{{<setting>}}`,
`{{component}}`, `{{installation}}` and `{{scratch}}`, an empty folder of
the operation's own; an apply's run and `env` SHALL also name
`{{index}}`, `{{version}}`, `{{tag}}`, `{{files}}` and `{{at}}`. Any
other placeholder SHALL make the definition unreadable naming it.

#### Scenario: A placeholder that names nothing

- **WHEN** a definition's apply names `{{region}}`, and `settings` names no `region`
- **THEN** the definition is unreadable naming `{{region}}`

#### Scenario: The version in an apply's run

- **WHEN** a definition's apply names `["tool", "--version", "{{version}}"]`, and the version `1.2.0` is applied
- **THEN** `tool` is given `--version` and `1.2.0`

### Requirement: The read names its runs and where its answer holds what runs

`read` SHALL be a table of `run`, a non-empty list of runs, and `index`
and `at`, each a JSON pointer, all three required. The last run's
standard output SHALL be read as one JSON document: `index` points at
the digest the installation runs, and `at` at the time it converged, as
text (89, 91).

#### Scenario: A read with no time

- **WHEN** a definition's `read` names `run` and `index` and no `at`
- **THEN** the definition is unreadable naming `read` and `at`

### Requirement: The definition says how its credentials are handed

`credentials` SHALL be `path` or `value`. With it, an installation's
`credentials` SHALL map variables to credential names of the host's
`[credentials]`. `path` hands each file's path in its variable, which
timber never opens. `value` hands the file's text, with trailing
whitespace trimmed, read at the moment of use (118,
`timber-keeps-no-credential`).

#### Scenario: A credential by its path

- **WHEN** a definition names `credentials = "path"`, an installation names `credentials = { AWS_SHARED_CREDENTIALS_FILE = "network-staging" }`, and the host's `[credentials]` maps `network-staging` to a file
- **THEN** each run is given `AWS_SHARED_CREDENTIALS_FILE` set to that file's path, and timber does not open the file

#### Scenario: A credential by its value

- **WHEN** a definition names `credentials = "value"`, an installation names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }`, and the file `cf-production` names holds the token and a newline
- **THEN** each run of the operation is given `CLOUDFLARE_API_TOKEN` set to the token without the newline, and the token is in no argument and no answer

#### Scenario: Credentials an adapter does not take

- **WHEN** a definition names no `credentials`, and an installation's table names `credentials`
- **THEN** desired, current and apply answer unreadable naming the installation and `credentials`

### Requirement: A credential the host cannot give stops the operation

A credential name the host's `[credentials]` lacks SHALL answer the
operation unreadable naming it and the bindings file. Under `value`, a
file that cannot be read SHALL answer unreadable naming the credential
and the path with the system's words, and a file of whitespace alone
SHALL answer unreadable naming the credential. No program SHALL be run.

#### Scenario: A credential the host does not name

- **WHEN** an installation names `credentials = { CLOUDFLARE_API_TOKEN = "cf-production" }`, and the host's `[credentials]` names no `cf-production`
- **THEN** apply answers unreadable naming `cf-production` and the bindings file, and no program is run

#### Scenario: An empty credential

- **WHEN** a definition hands credentials by value, and the file a credential names holds only a newline
- **THEN** apply answers unreadable naming the credential, and no program is run

### Requirement: A credential's variable is the installation's own

A variable an installation's `credentials` names SHALL NOT be `PATH`,
`HOME` or `TMPDIR`, one the definition's `env` sets, or one beginning
`TIMBER_`. One that is SHALL answer desired, current and apply
unreadable, naming the installation and the variable.

#### Scenario: A credential in PATH

- **WHEN** an installation names `credentials = { PATH = "cf-production" }`
- **THEN** apply answers unreadable naming the installation and `PATH`, and no program is run

### Requirement: A run's folder is the checkout's

Each run SHALL run in the checkout `timber apply` runs in, or in the
folder `folder` names inside it once its placeholders are filled. A
`folder` that is absolute, or that leaves the checkout, SHALL answer the
operation unreadable naming `folder`, and no program SHALL be run.

#### Scenario: A program's folder

- **WHEN** a definition names `folder = "{{folder}}"`, and an installation gives `folder = "workers/control-plane"`
- **THEN** every run runs in `workers/control-plane` of the checkout

#### Scenario: A folder outside the checkout

- **WHEN** an installation gives `folder = "../elsewhere"` to that definition
- **THEN** apply answers unreadable naming `folder`, and no program is run

### Requirement: A push adapter answers the head it is handed

A definition's desired SHALL answer the head the core read from the
channel's chain, once the installation's table is read, and run no
program (88).

#### Scenario: The head handed

- **WHEN** desired is asked of an installation that names a definition's adapter, with a head that answers `i2`
- **THEN** it answers `i2`, and no program is run

### Requirement: The repository's definition stands over the host's, and the host's over timber's own

An adapter's name SHALL be answered by the repository's definition at
the landed revision where it writes one, else by the host's, else by
timber's own, a code profile or a definition timber ships. The one that
stands SHALL be taken whole; no key SHALL be taken from another
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: The repository's definition over timber's own

- **WHEN** timber ships `alchemy`, and the repository's file at the landed head defines `[adapters.alchemy]` with an apply of its own
- **THEN** an apply of an installation naming `alchemy` runs the repository's apply alone

#### Scenario: The host's definition over timber's code

- **WHEN** the host's bindings file defines `[adapters.nix_cache]`
- **THEN** an apply of an installation naming `nix_cache` runs the host's definition, and not timber's Nix cache target

#### Scenario: A name no source defines

- **WHEN** an installation names `target.fly`, and neither the repository, nor the host, nor timber defines `fly`
- **THEN** apply is absent naming `fly`, and no program is run
