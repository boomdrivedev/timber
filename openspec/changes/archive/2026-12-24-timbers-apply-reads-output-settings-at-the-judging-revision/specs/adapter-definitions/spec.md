## RENAMED Requirements

- FROM: `### Requirement: A setting's type is a string, a boolean or a list of outputs`
- TO: `### Requirement: A setting's type is a string, a boolean, an output or a list of outputs`

## MODIFIED Requirements

### Requirement: A definition's settings are named, each required or given a default

`settings` SHALL map each setting's name to a table holding at most
`type` and `default`, a value of the setting's type. A setting with no
default SHALL be required. A default of a string or an output MAY name
`{{component}}` and `{{installation}}`. A setting named `credentials` or `credential`, one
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

#### Scenario: An output's default from the component

- **WHEN** a definition names `settings.archive = { type = "output", default = "{{component}}.tar.gz" }`, and an installation of the component `site` gives no `archive`
- **THEN** the setting `archive` names the output `site.tar.gz`

### Requirement: A setting's type is a string, a boolean, an output or a list of outputs

A setting's `type` SHALL be `string`, where it is not written,
`boolean`, `output` or `outputs`; any other SHALL make the definition
unreadable naming the setting. A placeholder SHALL name a string setting
or an output setting, and one that names a setting of another type SHALL
make the definition unreadable naming the placeholder.

#### Scenario: A type the reader does not know

- **WHEN** a definition names `settings.replicas = { type = "number" }`
- **THEN** the definition is unreadable naming `settings.replicas`

#### Scenario: A placeholder of a boolean

- **WHEN** a definition names `settings.draft = { type = "boolean", default = false }` and an apply naming `{{draft}}`
- **THEN** the definition is unreadable naming `{{draft}}`

#### Scenario: A placeholder of an output

- **WHEN** a definition names `settings.archive = { type = "output" }` and an apply `["tar", "-xzf", "{{files}}/{{archive}}"]`, and an installation gives `archive = "site.tar.gz"`
- **THEN** `tar` is given `-xzf` and the path of `site.tar.gz` in the folder of the version's files

### Requirement: An apply refuses an output the version holds no file of

Before its first run, an apply SHALL be refused, naming the output and
the version, where an `output` or an `outputs` setting names an output of
which the version's index holds no file artifact, and no program SHALL be
run (42).

#### Scenario: An output the version does not carry

- **WHEN** an installation gives `assets = ["flume-x86_64-linux.tar.gz"]`, and the index of the version applied holds no file artifact of that output
- **THEN** apply is refused naming `flume-x86_64-linux.tar.gz` and the version, and no program is run

#### Scenario: One output the version does not carry

- **WHEN** a setting `archive` of the type `output` is `site.tar.gz`, and the index of the version applied holds no file artifact of that output
- **THEN** apply is refused naming `site.tar.gz` and the version, and no program is run

## ADDED Requirements

### Requirement: An output setting names one output every system keeps by its name

An installation SHALL give an `output` setting as the name of one output,
letters, digits, `.`, `-` and `_`, neither beginning nor ending with `.`,
the form an `outputs` setting gives each of its names. Any other value,
or a default that fills to one, SHALL answer desired, current and apply
unreadable, naming the installation, the setting and the name at fault,
and no program SHALL be run.

#### Scenario: A name with a slash

- **WHEN** a definition names `settings.archive = { type = "output" }`, and an installation gives `archive = "dist/site.tar.gz"`
- **THEN** apply answers unreadable naming the installation, `archive` and `dist/site.tar.gz`, and no program is run

#### Scenario: A list in place of a name

- **WHEN** an installation gives `archive = ["site.tar.gz"]`
- **THEN** apply answers unreadable naming the installation and `archive`, and no program is run
