## MODIFIED Requirements

### Requirement: The file names the credentials a target's tool reads

The file SHALL name each credential a target needs in `[credentials]`
(118): each key a credential's name, as an installation's target table
gives it, and each value the path of a file holding only that
credential, absolute or beginning with `~/`, expanded as the file's
other paths are. The file SHALL never hold a credential, and the binding
SHALL open no file a path names: a target reaches it at use (45, 64,
rule core.21; record 0043). A file with no `[credentials]` SHALL name
none.

#### Scenario: A credential named by its path

- **WHEN** the file names `[credentials] dash0-dashboards = "~/.local/share/secrets/dash0-dashboards"`, and `timber apply` runs
- **THEN** the targets are handed `dash0-dashboards` with that path expanded against the home directory, and the binding does not open the file at that path

#### Scenario: No credentials table

- **WHEN** the file names no `[credentials]`, and `timber publish` runs
- **THEN** it is bound as before, and the targets are handed no credential

### Requirement: The targets are not the host's file's to name

A `[targets]` table, or any table naming a target but `[adapters]`,
SHALL be unreadable naming it, since which adapter an installation
reaches is the repository's to name (92). `[adapters]` defines adapters
and names no installation's target.

#### Scenario: A table naming a target profile

- **WHEN** the bindings file holds a table naming the target profile `nix_cache`
- **THEN** every command bound by the file answers unreadable naming that table

#### Scenario: Targets named in the host's file

- **WHEN** the bindings file holds a `[targets]` table
- **THEN** every command bound by the file answers unreadable naming `[targets]`, since the targets are the repository's to bind

#### Scenario: The host's adapters

- **WHEN** the bindings file holds `[adapters.fly]`, a definition that reads
- **THEN** it is bound as before, with `fly` among the adapters bound

### Requirement: The workflow identity signs what a CI job's commands sign

Where `[signing]` names a workflow identity, publish SHALL sign each
claim, follow each move and apply each report as its signer through the
workflow identity profile, with the job's ID token at each signature
(`timber-runs-in-a-ci-job-by-its-own-action`,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: Main's CI job publishes and follows

- **WHEN** a host whose `[signing]` names `main` and a workflow identity runs `timber publish` and then `timber follow` of the version in a stand-in job
- **THEN** each provenance and `beta`'s promotion carry a certificate for the job's identity and the log's entry, and an apply of an installation on `beta` counts the move

### Requirement: The file defines adapters under `[adapters.<name>]`

The file SHALL define each adapter of the host's under
`[adapters.<name>]`, a definition in the form timber's own take, read by
the one reader of definitions. The bindings module SHALL read the table
and name no tool. A file with no `[adapters]` SHALL define none
(`timber-meets-each-system-through-an-adapter`).

#### Scenario: A host's adapter for a system timber does not know

- **WHEN** the file defines `[adapters.fly]` with `settings.app = {}`, `credentials = "value"` and an `apply` of one run
- **THEN** an apply binds `fly` to that definition, and an installation naming `target.fly = { app = "acme-web" }` is applied through it

#### Scenario: No adapters table

- **WHEN** the file names no `[adapters]`, and `timber apply` runs
- **THEN** it is bound as before, with timber's own adapters alone

## REMOVED Requirements

### Requirement: Apply binds the host's signer to sign its report

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Apply binds the host's signer to sign an installation's report".

### Requirement: Every target profile is bound by its name

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "Every target profile is bound by the name an installation picks it by".

### Requirement: A store status cannot open answers unreadable

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A store status cannot open answers unreadable, and each installation from the copy".

## ADDED Requirements

### Requirement: Apply binds the host's signer to sign an installation's report

`timber apply` SHALL bind the host's signer to sign, the one `[signing]`
names or the given host key where the file names none, as publish and
promote bind it (118, C.8). It SHALL sign only the report of an apply
that converged, and never a move of a channel (11, 64,
an-after-channel-moves-only-to-what-every-environment-last-reported).
Every other signer profile SHALL be bound verify-only.

#### Scenario: A host with no bindings file applies

- **WHEN** a host with no bindings file applies an installation that converges
- **THEN** its report is signed by the given host key, made on first use, and named as given in the answer

#### Scenario: Nothing converged

- **WHEN** apply is refused before the target is asked
- **THEN** nothing is signed

#### Scenario: A channel that comes after the installation

- **WHEN** a host applies `first`, which converges, and `second` comes after `first`
- **THEN** the report alone is signed, and `second`'s chain holds no new promotion

### Requirement: Every target profile is bound by the name an installation picks it by

Every adapter of timber's own, each target profile built and each
definition timber ships, and each adapter the file defines SHALL be
bound by its name, the file's standing over timber's own of that name,
each installation's `target` in the policy file picking among them (C.10,
C.12); a target that reads the store SHALL read it through a store
binding of its own, opened and never made.

#### Scenario: An installation picking its target

- **WHEN** the policy file's installation `fleet` names `target.clan = { machine = "m1", closure = "system" }`
- **THEN** an apply of `fleet` is handed to the target profile bound as `clan`

#### Scenario: timber's own definition bound

- **WHEN** the file defines no `[adapters.alchemy]`, and an apply binds its targets
- **THEN** `alchemy` is bound to timber's own definition, beside `clan`, `dash0`, `github_release` and `nix_cache`

#### Scenario: The host's definition over timber's own

- **WHEN** the file defines `[adapters.alchemy]`
- **THEN** `alchemy` is bound to the file's definition, and timber's own is not bound

### Requirement: A store status cannot open answers unreadable, and each installation from the copy

A store status cannot open SHALL be bound as a store whose every
operation answers unreadable with the opening's words, so the channels
are read and each installation is answered from its copy (61).

#### Scenario: Installations answered from the copy

- **WHEN** status is bound by a file whose `[store]` names a layout that is not there, and the host's copy holds an installation's reports
- **THEN** that installation is answered from the copy, and the channels are read
