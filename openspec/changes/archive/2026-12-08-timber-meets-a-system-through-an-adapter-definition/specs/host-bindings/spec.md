## MODIFIED Requirements

### Requirement: The targets are not the host's file's to name

A `[targets]` table, or any table naming a target but `[adapters]`,
SHALL be unreadable naming it, since which adapter an environment
reaches is the repository's to name (92). `[adapters]` defines adapters
and names no environment's target.

#### Scenario: A table naming a target profile

- **WHEN** the bindings file holds a table naming the target profile `nix_cache`
- **THEN** every command bound by the file answers unreadable naming that table

#### Scenario: The host's adapters

- **WHEN** the bindings file holds `[adapters.fly]`, a definition that reads
- **THEN** it is bound as before, with `fly` among the adapters bound

### Requirement: Every target profile is bound by its name

Every adapter of timber's own, each target profile built and each
definition timber ships, and each adapter the file defines SHALL be
bound by its name, the file's standing over timber's own of that name,
each environment's `target` in the policy file picking among them (C.10,
C.12); a target that reads the store SHALL read it through a store
binding of its own, opened and never made.

#### Scenario: An environment picking its target

- **WHEN** the policy file's environment `fleet` names `target.clan = { machine = "m1", closure = "system" }`
- **THEN** an apply of `fleet` is handed to the target profile bound as `clan`

#### Scenario: timber's own definition bound

- **WHEN** the file defines no `[adapters.alchemy]`, and an apply binds its targets
- **THEN** `alchemy` is bound to timber's own definition, beside `clan`, `dash0`, `github_release` and `nix_cache`

#### Scenario: The host's definition over timber's own

- **WHEN** the file defines `[adapters.alchemy]`
- **THEN** `alchemy` is bound to the file's definition, and timber's own is not bound

## ADDED Requirements

### Requirement: The file defines adapters under `[adapters.<name>]`

The file SHALL define each adapter of the host's under
`[adapters.<name>]`, a definition in the form timber's own take, read by
the one reader of definitions. The bindings module SHALL read the table
and name no tool. A file with no `[adapters]` SHALL define none
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A host's adapter for a system timber does not know

- **WHEN** the file defines `[adapters.fly]` with `settings.app = {}`, `credentials = "value"` and an `apply` of one run
- **THEN** an apply binds `fly` to that definition, and an environment naming `target.fly = { app = "acme-web" }` is applied through it

#### Scenario: No adapters table

- **WHEN** the file names no `[adapters]`, and `timber apply` runs
- **THEN** it is bound as before, with timber's own adapters alone

### Requirement: A broken adapters table binds nothing

An `[adapters]` that is not a table of tables, or a definition the
reader refuses, SHALL make every command bound by the file unreadable,
naming the file, the definition's table and the key, and SHALL bind
nothing in its place (`a-bindings-table-left-out-is-bound-to-its-given`).

#### Scenario: A definition with a key it does not hold

- **WHEN** the file's `[adapters.fly]` names `command = "flyctl deploy"`
- **THEN** every command bound by the file answers unreadable naming the file, `[adapters.fly]` and `command`, and nothing is read or written
