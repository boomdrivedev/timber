## MODIFIED Requirements

### Requirement: A definition holds its keys and no other

A definition SHALL be a table whose keys are `settings`, `credentials`,
`credential`, `drop`, `env`, `at_revision`, `folder`, `apply`, `read`,
`code` and `runs`. It SHALL name `apply` where it names no `code`. Any
other key, or a key of another form, SHALL make the definition
unreadable, naming the definition's table, where it is written, and the
key (C.12, `timber-meets-each-system-through-an-adapter`).

#### Scenario: A command line in a definition

- **WHEN** the repository's `[adapters.fly]` names `command = "flyctl deploy"` beside its `apply`
- **THEN** an apply of an installation that names `fly` is unreadable naming `[adapters.fly]`, `.config/timber.toml` and `command`, and no program is run

#### Scenario: A definition with no apply

- **WHEN** the host's bindings file defines `[adapters.fly]` with `settings` and no `apply` or `code`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.fly]` and `apply`

### Requirement: A definition's settings are named, each required or given a default

`settings` SHALL map each setting's name to a table holding at most
`type` and `default`, a value of the setting's type. A setting with no
default SHALL be required. A string default MAY name `{{component}}` and
`{{installation}}`. A setting named `credentials` or `credential`, one
whose table holds any other key, or a default of another type SHALL make
the definition unreadable naming it.

#### Scenario: A default from the component

- **WHEN** a definition names `settings.stack = { default = "{{component}}" }`, and an installation of the component `control-plane` gives no `stack`
- **THEN** the setting `stack` is `control-plane`

#### Scenario: A setting named credentials

- **WHEN** a definition names `settings.credentials = {}`
- **THEN** the definition is unreadable naming `settings.credentials`

#### Scenario: A default of another type

- **WHEN** a definition names `settings.draft = { type = "boolean", default = "no" }`
- **THEN** the definition is unreadable naming `settings.draft`

### Requirement: An installation's target table gives the definition's settings and no other

An installation's table under `target.<adapter>` SHALL hold the
definition's settings, each of its type, and `credentials`, or
`credential` where the definition names one. A key the definition does
not name, a setting of another type, or a required setting left out
SHALL answer desired, current and apply unreadable, naming the
installation and the key, and no program SHALL be run (45).

#### Scenario: A key the adapter does not read

- **WHEN** an installation's `target.alchemy` names `stage = "production"` and `region = "eu"`
- **THEN** desired, current and apply answer unreadable naming the installation and `region`, and no program is run

#### Scenario: A required setting left out

- **WHEN** an installation's `target.alchemy` names no `stage`
- **THEN** apply answers unreadable naming the installation and `stage`, and no program is run

### Requirement: Placeholders name the settings and what timber gives

A string of a run, of `env` or of `folder` SHALL name `{{<setting>}}`,
`{{component}}`, `{{installation}}`, `{{scratch}}`, an empty folder of
the operation's own, and `{{repository}}`, `{{repository_owner}}` and
`{{repository_name}}`; an apply's run and `env` SHALL also name
`{{index}}`, `{{version}}`, `{{tag}}`, `{{files}}`, `{{notes}}` and
`{{at}}`, and a role of `runs` those its code fills in it. Any other
placeholder SHALL make the definition unreadable naming it.

#### Scenario: A placeholder that names nothing

- **WHEN** a definition's apply names `{{region}}`, and `settings` names no `region`
- **THEN** the definition is unreadable naming `{{region}}`

#### Scenario: The version in an apply's run

- **WHEN** a definition's apply names `["tool", "--version", "{{version}}"]`, and the version `1.2.0` is applied
- **THEN** `tool` is given `--version` and `1.2.0`

### Requirement: A read knows no version

A read's runs, a role its code runs outside an apply, and `folder` SHALL
name no placeholder of the version, `{{index}}`, `{{version}}`,
`{{tag}}`, `{{files}}`, `{{notes}}` or `{{at}}`, since the core asks
current before it judges the head's claims; one that names one SHALL
make the definition unreadable naming the placeholder and `read`, the
role or `folder` (42, `a-reconciler-verifies-before-every-apply`).

#### Scenario: A read that names the files

- **WHEN** a definition's `read.run` names `{{files}}`
- **THEN** the definition is unreadable naming `{{files}}` and `read`

#### Scenario: A role run outside an apply that names the tag

- **WHEN** a definition names `code = "github_release"`, and its role `latest` names `{{tag}}`
- **THEN** the definition is unreadable naming `{{tag}}` and `latest`

### Requirement: The definition says how its credentials are handed

`credentials` SHALL be `path` or `value`. With it, an installation's
`credentials` SHALL map variables to credential names of the host's
`[credentials]`, or, where the definition names `credential`, the
installation's `credential` SHALL name one. `path` hands each file's
path in its variable, which timber never opens. `value` hands the file's
text, with trailing whitespace trimmed, read at the moment of use (118,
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

### Requirement: An apply runs its runs in order and stops at the first that fails

An apply of a definition that names `apply` SHALL run each run in order.
The first run that exits other than zero SHALL answer the apply
unreadable, naming the program and carrying its standard error verbatim,
and no later run SHALL be run (59, 90). The apply SHALL answer converged
once every run exits zero.

#### Scenario: A run that fails

- **WHEN** a definition names two runs, and the first exits 1 printing `no such stage` on its standard error
- **THEN** apply answers unreadable naming the first run's program and carrying `no such stage`, and the second run is not run

### Requirement: Current and report run the read

Where a definition names `read`, current SHALL run the read and answer
the digest at `index`; report SHALL answer it with the text at `at`. A
run that fails, an answer that is no JSON, or a pointer that finds
nothing, no digest or no text SHALL answer unreadable with the reason
and the program's words where it gave some, never a guess (89, 91).

#### Scenario: A stage that runs a version

- **WHEN** the read's last run prints `{"timber": {"index": "sha256:<i2>", "at": "2026-12-08T10:00:00Z"}}`, and the definition names `index = "/timber/index"` and `at = "/timber/at"`
- **THEN** current answers `sha256:<i2>`, and report answers it converged at `2026-12-08T10:00:00Z`

#### Scenario: A stage that records no index

- **WHEN** the read's last run prints `{"url": "https://example.com"}`
- **THEN** current and report answer unreadable naming `/timber/index`

### Requirement: A definition with no read holds no marker

Where a definition names no `read` and no `code`, current and report
SHALL answer unreadable, saying the adapter reads nothing of what runs,
and never a digest (119).

#### Scenario: An adapter that reads nothing

- **WHEN** a version is applied through a definition that names no `read`, and current and report are asked
- **THEN** each answers unreadable saying the adapter reads nothing of what runs

## ADDED Requirements

### Requirement: A setting's type is a string, a boolean or a list of outputs

A setting's `type` SHALL be `string`, where it is not written,
`boolean` or `outputs`; any other SHALL make the definition unreadable
naming the setting. A placeholder SHALL name a string setting alone, and
one that names a setting of another type SHALL make the definition
unreadable naming the placeholder.

#### Scenario: A type the reader does not know

- **WHEN** a definition names `settings.replicas = { type = "number" }`
- **THEN** the definition is unreadable naming `settings.replicas`

#### Scenario: A placeholder of a boolean

- **WHEN** a definition names `settings.draft = { type = "boolean", default = false }` and an apply naming `{{draft}}`
- **THEN** the definition is unreadable naming `{{draft}}`

### Requirement: A boolean setting is true or false

An installation SHALL give a `boolean` setting as `true` or `false`.
Any other value SHALL answer desired, current and apply unreadable,
naming the installation and the setting, with the value in no words, and
no program SHALL be run. One left out SHALL be its default.

#### Scenario: A boolean given as text

- **WHEN** a definition names `settings.draft = { type = "boolean", default = false }`, and an installation gives `draft = "yes"`
- **THEN** apply answers unreadable naming the installation and `draft`, and no program is run

#### Scenario: A boolean left out

- **WHEN** that installation gives no `draft`
- **THEN** its table reads `draft` as false

### Requirement: An outputs setting names outputs every system keeps by their names

An installation SHALL give an `outputs` setting as a list of output
names, possibly empty, each once, each letters, digits, `.`, `-` and
`_`, neither beginning nor ending with `.`. Any other SHALL answer
desired, current and apply unreadable, naming the installation, the
setting and the name at fault, and no program SHALL be run.

#### Scenario: A name with a space

- **WHEN** a definition names `settings.assets = { type = "outputs" }`, and an installation gives `assets = ["flume linux"]`
- **THEN** apply answers unreadable naming `assets` and `flume linux`, and no program is run

#### Scenario: A name given twice

- **WHEN** an installation gives `assets = ["flume.tar.gz", "flume.tar.gz"]`
- **THEN** apply answers unreadable naming `assets`, and no program is run

#### Scenario: No output

- **WHEN** an installation gives `assets = []`
- **THEN** its table reads, naming no output

### Requirement: An apply refuses an output the version holds no file of

Before its first run, an apply SHALL be refused, naming the output and
the version, where an `outputs` setting names an output of which the
version's index holds no file artifact, and no program SHALL be run (42).

#### Scenario: An output the version does not carry

- **WHEN** an installation gives `assets = ["flume-x86_64-linux.tar.gz"]`, and the index of the version applied holds no file artifact of that output
- **THEN** apply is refused naming `flume-x86_64-linux.tar.gz` and the version, and no program is run

### Requirement: A definition may name its one credential's variable

A definition that names `credentials` MAY name `credential`, the
variable its one credential is handed in. Its installations SHALL then
name `credential`, a host credential's name, non-empty, with no
whitespace, and no `credentials`. A `credential` that is `PATH`, `HOME`
or `TMPDIR`, one `env` sets, or one beginning `TIMBER_` SHALL make the
definition unreadable naming it.

#### Scenario: A token in the definition's variable

- **WHEN** a definition names `credentials = "value"` and `credential = "GH_TOKEN"`, an installation names `credential = "flume-releases"`, and the file `flume-releases` names holds `ghp_abc`
- **THEN** each run is given `GH_TOKEN` set to `ghp_abc`, and no argument holds `ghp_abc`

#### Scenario: Credentials where the definition names the variable

- **WHEN** that definition's installation names `credentials = { GH_TOKEN = "flume-releases" }`
- **THEN** desired, current and apply answer unreadable naming the installation and `credentials`

#### Scenario: A credential's name with whitespace

- **WHEN** that definition's installation names `credential = "flume releases"`
- **THEN** apply answers unreadable naming the installation and `credential`, and no program is run

#### Scenario: A credential in PATH

- **WHEN** a definition names `credentials = "value"` and `credential = "PATH"`
- **THEN** the definition is unreadable naming `credential` and `PATH`

### Requirement: The checkout's repository is given to every run

`{{repository}}` SHALL be the checkout's repository as the binding reads
it from its remote, `<owner>/<name>`, `{{repository_owner}}` its owner
and `{{repository_name}}` its name. Where it is unread, current, report
and apply of a definition that names one SHALL answer unreadable with
the reason, and no program SHALL be run.

#### Scenario: The repository in a run

- **WHEN** the checkout's remote is `git@github.com:acme/web.git`, and a definition's apply names `["tool", "--repo", "{{repository}}", "--owner", "{{repository_owner}}"]`
- **THEN** `tool` is given `--repo`, `acme/web`, `--owner` and `acme`

#### Scenario: A checkout whose repository is unread

- **WHEN** the checkout has no remote, and a definition's read names `{{repository}}`
- **THEN** current answers unreadable with the reason, and no program is run

### Requirement: An apply hands its runs the version's notes

Before its first run, an apply of a definition that names `{{notes}}`
SHALL write the version's notes, read through the store by digest, to a
file of the apply's own, which `{{notes}}` names and which is removed
after the apply. An index that names no notes, or notes that are not
UTF-8, SHALL refuse the apply naming the version and its notes, and no
program SHALL be run (134).

#### Scenario: The notes in an apply's run

- **WHEN** a definition's apply names `["tool", "--notes-file", "{{notes}}"]`, and the version applied holds its notes
- **THEN** `tool` is given `--notes-file` and a file holding the notes' bytes, which is gone once the apply ends

#### Scenario: A version published before notes

- **WHEN** the version's index names no artifact of the ecosystem `notes`
- **THEN** apply is refused naming the version and its notes, and no program is run

### Requirement: A definition may name timber's code and its runs by role

A definition MAY name `code`, a code of timber's own, today
`github_release` alone, and SHALL then name `runs`, a table of each run
that code asks for by its role, and no `apply` or `read`. A `code`
timber holds none of, a role missing or one the code does not ask for,
or settings lacking one the code reads or of another type SHALL make the
definition unreadable naming it
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A code timber does not hold

- **WHEN** the host's `[adapters.fly]` names `code = "fly"` and `runs`
- **THEN** every command bound by the file is unreadable naming `[adapters.fly]` and `fly`

#### Scenario: A role left out

- **WHEN** a definition names `code = "github_release"`, and its `runs` names no `latest`
- **THEN** the definition is unreadable naming `runs` and `latest`

#### Scenario: A code and an apply

- **WHEN** a definition names `code = "github_release"` and `apply`
- **THEN** the definition is unreadable naming `apply`

#### Scenario: A setting the code reads, of another type

- **WHEN** a definition names `code = "github_release"` and `settings.draft = {}`
- **THEN** the definition is unreadable naming `settings.draft`

### Requirement: A code fills its own placeholders, a list as whole arguments

A role's run MAY name the placeholders its code fills in that role. A
placeholder that the code fills with a list SHALL stand as a whole
argument, filling one argument for each item and none for an empty list;
one inside a longer argument SHALL make the definition unreadable naming
it and the role.

#### Scenario: A list of files

- **WHEN** the role `upload` is `["gh", "release", "upload", "{{tag}}", "--clobber", "{{lacking}}"]`, and the code fills `{{lacking}}` with two files
- **THEN** `gh` is given `release`, `upload`, the tag, `--clobber` and each file as an argument of its own

#### Scenario: A list inside an argument

- **WHEN** the role `upload` names `"--files={{lacking}}"`
- **THEN** the definition is unreadable naming `{{lacking}}` and `upload`

### Requirement: A code answers current, report and apply through the definition's runs

Current, report and apply of a definition that names `code` SHALL be
answered by that code, which runs each role it picks as every run of a
definition is run, through `drop`, `env`, the credentials and the
folder, and reads what each printed and how it exited. desired SHALL
answer the head, once the table is read, and no program SHALL be run
(88, 89, 91).

#### Scenario: A host's run for a role

- **WHEN** the host's `[adapters.github_release]` is timber's own definition with the role `latest` running `/opt/gh/bin/gh` in place of `gh`, and current is asked
- **THEN** `/opt/gh/bin/gh` is run with the role's arguments, seeing the variables the definition sets and none it drops

#### Scenario: The head of a code definition

- **WHEN** desired is asked of an installation naming `github_release`, with a head that answers `i2`
- **THEN** it answers `i2`, and no program is run
