## MODIFIED Requirements

### Requirement: A definition holds its keys and no other

A target's definition SHALL be a table whose keys are `settings`, `credentials`,
`credential`, `drop`, `env`, `at_revision`, `folder`, `apply`, `asking`,
`read`, `code` and `runs`. It SHALL name `apply` where it names no `code`. Any
other key, or a key of another form, SHALL make the definition
unreadable, naming the definition's table, where it is written, and the
key (C.12, `timber-meets-each-system-through-an-adapter`).

#### Scenario: A command line in a definition

- **WHEN** the repository's `[adapters.fly]` names `command = "flyctl deploy"` beside its `apply`
- **THEN** an apply of an installation that names `fly` is unreadable naming `[adapters.fly]`, `.config/timber.toml` and `command`, and no program is run

#### Scenario: A definition with no apply

- **WHEN** the host's bindings file defines `[adapters.fly]` with `settings` and no `apply` or `code`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.fly]` and `apply`

## ADDED Requirements

### Requirement: An integration's definition holds `release` and `runs` alone

A definition that names `release`, the name of the adapter that an
integration's releases install, SHALL hold `release` and, where it gives
them, `runs`, in the form of an installation's. Any other key beside
`release`, a `release` that is no name of an adapter, or a `runs` outside
its form SHALL make the policy unreadable naming the definition's table and
the key (`timber-meets-each-system-through-an-adapter`).

#### Scenario: A release beside an apply

- **WHEN** the policy's `[adapters.tracker]` names `release = "tracker_version"` and `apply`
- **THEN** the policy is unreadable naming `[adapters.tracker]` and `apply`

#### Scenario: What runs its releases

- **WHEN** the policy's `[adapters.tracker]` names `release = "tracker_version"` and `runs = { ci = "github-actions" }`
- **THEN** a release of an integration of `tracker` that names no `runs` is run by `github-actions`

### Requirement: An integration's definition is no target's and no host's

A definition that names `release` in a host's bindings file SHALL be
unreadable, naming the file, the definition's table and `release`, and that
the repository's policy defines an integration's adapter. An installation's
`target` that names such a definition of the policy's SHALL be unreadable
naming the definition's table and `release`.

#### Scenario: In a host's file

- **WHEN** a host's bindings file defines `[adapters.tracker]` with `release = "tracker_version"`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.tracker]`, `release` and `.config/timber.toml`

#### Scenario: As an installation's target

- **WHEN** the policy defines `[adapters.tracker]` with `release`, and `[installations.cli.live]` names `target.tracker = {}`
- **THEN** an apply of `cli/live` is unreadable naming `[adapters.tracker]` and `release`, and no program is run

### Requirement: A setting that fills a placeholder bears no name that timber gives

A string setting or an output setting that bears the name of a placeholder
that timber gives, such as `version` or `files`, SHALL make the definition
unreadable naming the setting. A boolean or a list of outputs, which fills
no placeholder, MAY bear one; a run of that definition that names the
placeholder SHALL then make the definition unreadable naming it.

#### Scenario: A list named files

- **WHEN** a definition names `settings.files = { type = "outputs" }`, and no run of it names `{{files}}`
- **THEN** the definition reads

#### Scenario: A string named version

- **WHEN** a definition names `settings.version = {}`
- **THEN** the definition is unreadable naming `settings.version`

#### Scenario: A run that names the list

- **WHEN** a definition names `settings.files = { type = "outputs" }` and an apply naming `{{files}}`
- **THEN** the definition is unreadable naming `{{files}}`
