## ADDED Requirements

### Requirement: The policy's environments carry what runs each apply

The policy's environments answer SHALL carry, for each environment, what
runs its apply as the policy writes it: a CI service, a kind or a
scheduler, each with its one name as written, or nothing where the
environment names none (`an-apply-runs-wherever-the-operator-binds-it`).
The policy SHALL carry it and act on none of it.

#### Scenario: An environment applied by a kind

- **WHEN** the policy at a revision declares `cache` of `web`, following `beta`, applied by the kind `timber/apply`
- **THEN** environments answers `cache` of `web` following `beta`, applied by the kind `timber/apply`

#### Scenario: An environment that names nothing

- **WHEN** the policy at a revision declares `prod`, which names nothing that runs its apply
- **THEN** environments answers `prod` with nothing that runs its apply

### Requirement: What runs an environment's apply, written and read back

The environments answer's machine-readable form SHALL write what runs
an environment's apply under `applied_by`, as one key, `ci`, `kind` or
`schedule`, whose value is the name, as the policy file writes `runs`,
and SHALL write no `applied_by` for an environment that names none. It
SHALL read an environment written with no `applied_by` as naming none
(57).

#### Scenario: Written and read back

- **WHEN** an environments answer holding `production`, applied by the CI service `github-actions`, is written in its machine-readable form and read back
- **THEN** `production` is written with `applied_by` `{ "ci": "github-actions" }`, and reads back the same

#### Scenario: An answer written before

- **WHEN** an environments answer whose environments carry no `applied_by` is read
- **THEN** each environment reads as naming nothing that runs its apply, and writes back with no `applied_by`
