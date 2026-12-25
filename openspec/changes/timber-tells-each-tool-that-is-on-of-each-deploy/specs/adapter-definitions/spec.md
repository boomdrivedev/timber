# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: An integration's definition holds `release` and `runs` alone`
- TO: `### Requirement: An integration's definition holds `release`, `runs` and `tells` alone`

## ADDED Requirements

### Requirement: A definition names the program that tells a tool of a deploy

`[adapters.<name>.tells.deployment]` SHALL hold `program`, a non-empty list
of strings, the program found on `PATH` and its arguments. Where the program
takes a key, it SHALL hold `credentials`, `path` or `value`, and
`credential`, the variable that the key is handed in, with the meaning and
the refusals that an apply's definition gives them. Any other form SHALL make
the policy unreadable naming the table and the key.

#### Scenario: A program with a key

- **WHEN** the table names `program = ["tracker", "deploys", "add"]`, `credentials = "value"` and `credential = "TRACKER_TOKEN"`, and the place holds `abc` for the integration's `credential`
- **THEN** `tracker` is run with `deploys` and `add`, sees `TRACKER_TOKEN` set to `abc`, and no argument holds `abc`

#### Scenario: A program that takes no key

- **WHEN** the table names `program` alone
- **THEN** the program is run with no credential, and no place is read for it

#### Scenario: No program

- **WHEN** the table names `program = []`, or no `program`
- **THEN** the policy is unreadable naming `[adapters.tracker.tells.deployment]` and `program`

#### Scenario: A key in timber's variables

- **WHEN** the table names `credentials = "value"` and `credential = "TIMBER_TOKEN"`, or a `credential` and no `credentials`
- **THEN** the policy is unreadable naming the table and `credential`

## MODIFIED Requirements

### Requirement: An integration's definition holds `release`, `runs` and `tells` alone

A definition that names `release`, the adapter that an integration's
releases install, or `tells` SHALL be an integration's. It SHALL hold those
two and, beside `release`, `runs`, in the form of an installation's. `tells`
SHALL hold `deployment` alone. Any other key, a `release` that is no name of
an adapter, or a `runs` outside its form SHALL make the policy unreadable
naming the table and the key
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A release beside an apply

- **WHEN** the policy's `[adapters.tracker]` names `release = "tracker_version"` and `apply`
- **THEN** the policy is unreadable naming `[adapters.tracker]` and `apply`

#### Scenario: What runs its releases

- **WHEN** the policy's `[adapters.tracker]` names `release = "tracker_version"` and `runs = { ci = "github-actions" }`
- **THEN** a release of an integration of `tracker` that names no `runs` is run by `github-actions`

#### Scenario: A tell beside an apply

- **WHEN** the policy's `[adapters.tracker]` holds `tells.deployment` and `apply`
- **THEN** the policy is unreadable naming `[adapters.tracker]` and `apply`

### Requirement: An integration's definition is no target's and no host's

A definition that names `release` or `tells` in a host's bindings file SHALL
be unreadable, naming the file, the definition's table and the key, and that
the repository's policy defines an integration's adapter. An installation's
`target` that names such a definition of the policy's SHALL be unreadable
naming the definition's table and the key.

#### Scenario: In a host's file

- **WHEN** a host's bindings file defines `[adapters.tracker]` with `release = "tracker_version"`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.tracker]`, `release` and `.config/timber.toml`

#### Scenario: As an installation's target

- **WHEN** the policy defines `[adapters.tracker]` with `release`, and `[installations.cli.live]` names `target.tracker = {}`
- **THEN** an apply of `cli/live` is unreadable naming `[adapters.tracker]` and `release`, and no program is run

#### Scenario: A tell in a host's file

- **WHEN** a host's bindings file defines `[adapters.tracker.tells.deployment]`
- **THEN** every command bound by the file is unreadable naming the file, `[adapters.tracker]` and `tells`
