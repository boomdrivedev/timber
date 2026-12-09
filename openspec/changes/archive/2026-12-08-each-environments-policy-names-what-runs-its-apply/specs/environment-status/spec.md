## ADDED Requirements

### Requirement: Status shows what runs each environment's apply

Status SHALL answer, with each environment it shows, what runs its
apply as the policy's environments answer it at the landed head, a CI
service, a kind or a scheduler with its name, or nothing where the
environment names none (`an-apply-runs-wherever-the-operator-binds-it`).
It SHALL read it from the policy alone and reach nothing that it names.

#### Scenario: An environment applied by the repository's CI

- **WHEN** the policy declares `srv`, on `stable`, applied by the CI service `github-actions`
- **THEN** status answers `srv` applied by the CI service `github-actions`, and no target is asked anything

#### Scenario: An environment that names nothing

- **WHEN** the policy declares `desk`, which names nothing that runs its apply
- **THEN** status answers `desk` with nothing that runs its apply, and its state as before

### Requirement: What runs each apply on the command line

`timber status` SHALL print what runs an environment's apply on the
environment's line as `applied by`, then `ci`, `kind` or `schedule`,
then the name, and nothing of it for an environment that names none;
`--json` SHALL carry it as the environment's `applied_by`, as the
policy's environments answer writes it, and no `applied_by` for one
that names none (57).

#### Scenario: Two environments, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json`, and the policy declares `srv` applied by the kind `timber/apply` and `desk` naming nothing
- **THEN** the text prints `applied by kind timber/apply` on `srv`'s line and nothing of it on `desk`'s, and the JSON carries `srv`'s `applied_by` as `{ "kind": "timber/apply" }` and no `applied_by` for `desk`
