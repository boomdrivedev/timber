# Spec Delta

## MODIFIED Requirements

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
- **THEN** `alchemy` is bound to timber's own definition, beside `clan`, `cloudflare_workers`, `dash0`, `github_release`, `jira_version` and `nix_cache`

#### Scenario: The host's definition over timber's own

- **WHEN** the file defines `[adapters.alchemy]`
- **THEN** `alchemy` is bound to the file's definition, and timber's own is not bound
