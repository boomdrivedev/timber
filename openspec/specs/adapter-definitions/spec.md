# adapter-definitions Specification

## Purpose
An adapter definition: a table of TOML that tells timber which programs
an installation's apply runs and how it reads what runs, from timber's
own, the host's or the repository's definitions, so that an installation
names an adapter and its settings and never a command line.

## Requirements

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

### Requirement: An apply's placeholders name the verified version

In an apply, `{{index}}` SHALL be the verified index's digest,
`{{version}}` its version, `{{tag}}` its tag, `{{files}}` the folder of
its files, and `{{at}}` the moment the apply's first run starts, in
RFC 3339 in UTC to the second, from the host's clock, the same in every
run of the apply (90).

#### Scenario: One moment for every run

- **WHEN** an apply of two runs starts its first run at `2026-12-08T10:00:00Z`, and its second a minute later
- **THEN** both runs see `TIMBER_AT` `2026-12-08T10:00:00Z`

### Requirement: A read knows no version

A read's runs, and `folder`, SHALL name no placeholder of the version,
`{{index}}`, `{{version}}`, `{{tag}}`, `{{files}}` or `{{at}}`, since the
core asks current before it judges the head's claims; one that names
one SHALL make the definition unreadable naming the placeholder and
`read` or `folder` (42, `a-reconciler-verifies-before-every-apply`).

#### Scenario: A read that names the files

- **WHEN** a definition's `read.run` names `{{files}}`
- **THEN** the definition is unreadable naming `{{files}}` and `read`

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

### Requirement: A run sees the host's variables less those the definition drops

Each run SHALL see the host's variables but those `drop` names, each a
variable's name or a prefix ending `*`; then the definition's `env`; then
the credentials; then, for an apply's run, `TIMBER_INDEX`,
`TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES` and `TIMBER_AT`, set to
the values of their placeholders (118, `timber-keeps-no-credential`).

#### Scenario: A host's own setting dropped

- **WHEN** a definition names `drop = ["ALCHEMY_*"]` and `env = { ALCHEMY_HOME = "{{scratch}}" }`, and timber runs with `ALCHEMY_PROFILE` and `ALCHEMY_HOME` set
- **THEN** each run sees no `ALCHEMY_PROFILE`, and `ALCHEMY_HOME` is the operation's own empty folder

#### Scenario: The version in an apply's variables

- **WHEN** the version `1.2.0` of the component `web`, at index `i2`, is applied
- **THEN** each run of the apply sees `TIMBER_INDEX` `i2`, `TIMBER_VERSION` `1.2.0` and `TIMBER_TAG` `web-v1.2.0`, and no run of the read sees any of them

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

### Requirement: An apply at the version's revision needs the checkout there

Where a definition names `at_revision = true`, its apply SHALL be
refused, naming both revisions, unless the checkout's head is the
revision the verified index names, and refused, naming the checkout,
where a tracked file differs from that head. An index that names no
revision SHALL be refused naming the index. No program SHALL be run.

#### Scenario: A checkout at another revision

- **WHEN** the definition names `at_revision = true`, the index names the revision `r2`, and the checkout's head is `r3`
- **THEN** apply is refused naming `r2` and `r3`, and no program is run

#### Scenario: A checkout with a change

- **WHEN** the checkout's head is `r2`, the index names `r2`, and a tracked file holds a change
- **THEN** apply is refused naming the checkout, and no program is run

### Requirement: An apply hands its runs the version's files

Before its first run, an apply SHALL write each file artifact the
verified index holds, read through the store by its digest, under its
name in `{{files}}`, a folder of the apply's own; an artifact the store
does not hold SHALL answer the apply unreadable naming it, with no
program run (42, 90).

#### Scenario: The version's files

- **WHEN** the version's index holds the file artifacts `worker` and `page`, and its apply runs
- **THEN** each run sees `TIMBER_FILES` naming a folder that holds `worker` and `page`, each with the bytes the store holds under its digest

### Requirement: An apply runs its runs in order and stops at the first that fails

An apply SHALL run each run in order. The first run that exits other
than zero SHALL answer the apply unreadable, naming the program and
carrying its standard error verbatim, and no later run SHALL be run
(59, 90). The apply SHALL answer converged once every run exits zero.

#### Scenario: A run that fails

- **WHEN** a definition names two runs, and the first exits 1 printing `no such stage` on its standard error
- **THEN** apply answers unreadable naming the first run's program and carrying `no such stage`, and the second run is not run

### Requirement: A push adapter answers the head it is handed

A definition's desired SHALL answer the head the core read from the
channel's chain, once the installation's table is read, and run no
program (88).

#### Scenario: The head handed

- **WHEN** desired is asked of an installation that names a definition's adapter, with a head that answers `i2`
- **THEN** it answers `i2`, and no program is run

### Requirement: Current and report run the read

Current SHALL run the read and answer the digest at `index`; report
SHALL answer it with the text at `at`. A run that fails, an answer that
is no JSON, or a pointer that finds nothing, no digest or no text SHALL
answer unreadable with the reason and the program's words where it gave
some, never a guess (89, 91).

#### Scenario: A stage that runs a version

- **WHEN** the read's last run prints `{"timber": {"index": "sha256:<i2>", "at": "2026-12-08T10:00:00Z"}}`, and the definition names `index = "/timber/index"` and `at = "/timber/at"`
- **THEN** current answers `sha256:<i2>`, and report answers it converged at `2026-12-08T10:00:00Z`

#### Scenario: A stage that records no index

- **WHEN** the read's last run prints `{"url": "https://example.com"}`
- **THEN** current and report answer unreadable naming `/timber/index`

### Requirement: A definition with no read holds no marker

Where a definition names no `read`, current and report SHALL answer
unreadable, saying the adapter reads nothing of what runs, and never a
digest (119).

#### Scenario: An adapter that reads nothing

- **WHEN** a version is applied through a definition that names no `read`, and current and report are asked
- **THEN** each answers unreadable saying the adapter reads nothing of what runs

### Requirement: An operation's folders are removed after it

The folders an operation makes, `{{scratch}}` and an apply's
`{{files}}`, SHALL be removed once its last run exits, whatever it
answers.

#### Scenario: A failed apply's folders

- **WHEN** an apply's run fails
- **THEN** neither its `{{scratch}}` nor its `{{files}}` folder remains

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

- **WHEN** the host's bindings file defines `[adapters.dash0]`
- **THEN** an apply of an installation naming `dash0` runs the host's definition, and not timber's Dash0 target

#### Scenario: A name no source defines

- **WHEN** an installation names `target.fly`, and neither the repository, nor the host, nor timber defines `fly`
- **THEN** apply is absent naming `fly`, and no program is run

#### Scenario: The host's definition over timber's shipped definition

- **WHEN** timber ships `nix_cache`, and the host's bindings file defines `[adapters.nix_cache]` with an apply of its own
- **THEN** an apply of an installation naming `nix_cache` runs the host's apply alone
