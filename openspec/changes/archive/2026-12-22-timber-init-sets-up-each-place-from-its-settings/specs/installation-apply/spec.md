# Spec Delta

## ADDED Requirements

### Requirement: Apply refuses an address that is not the kept one

Where the policy at the landed head names a store, and the target names a
credential that is a key, the core SHALL compare the address of the
installation's place with the one kept where the apply runs, once desired
answered the head and before a credential is read or current is asked.
Where they differ, or none is kept, it SHALL refuse, with nothing applied
and no report signed
(`a-repository-names-once-where-its-deploys-keys-are@3e29bffd8c42`).

#### Scenario: The kept address

- **WHEN** the policy's store gives `site/live` the address that the setup kept
- **THEN** the apply goes on as before

#### Scenario: Another address in the file

- **WHEN** the setup kept `vault://a.acme.dev/kv` for `site/live`, and the landed policy's store is `vault://b.acme.dev/kv`
- **THEN** the apply is refused, no credential is read, the target is asked neither current, apply nor report, and no report is signed

#### Scenario: None kept

- **WHEN** no address is kept for `site/live` where the apply runs
- **THEN** the apply is refused, and no credential is read

#### Scenario: A kept address that cannot be read

- **WHEN** weir's store answers that it cannot be read
- **THEN** the apply is unreadable in its words, and no credential is read

### Requirement: The refusal of an address says what to run

The refusal SHALL name the installation, the file's address, the kept one
or that none is kept, and `timber init` as what to run, and where: at a
sign-in to GitHub for an installation that `github-actions` runs, and
otherwise on the machine that applies it.

#### Scenario: A deploy on GitHub

- **WHEN** the address of `site/live`, run by `ci = "github-actions"`, differs from the kept one
- **THEN** the refusal names `site/live`, both addresses and `timber init`

#### Scenario: A deploy on a host

- **WHEN** `docs/live` is run by a kind, and this host keeps no address for it
- **THEN** the refusal names `docs/live`, the file's address, that this machine keeps none, and `timber init` on this machine

### Requirement: An apply that reads no key needs no kept address

An apply whose target names no credential, or only the job's own token,
SHALL ask for no store and no kept address. A `github_release` target's
credential SHALL be the job's own token where `github-actions` runs the
installation, and a key elsewhere.

#### Scenario: A target of no credential

- **WHEN** the policy names a store, no address is kept, and the target names no credential
- **THEN** the apply goes on as before

#### Scenario: A GitHub release in a job

- **WHEN** `github`, run by `ci = "github-actions"`, names a `github_release` target with a credential, and no address is kept
- **THEN** the apply goes on as before

#### Scenario: A GitHub release on a host

- **WHEN** `github`, run by a kind, names a `github_release` target with a credential, the policy names a store, and no address is kept
- **THEN** the apply is refused

### Requirement: The kept address is read where the apply runs

In a GitHub Actions job the kept address SHALL be the job's variable
`SECRETSPEC_PROVIDER`, an empty one being none. On any other host it SHALL
be the one in weir's store that `timber init` kept on that host for the
installation. A job SHALL not read weir's store, and a host SHALL not read
the variable.

#### Scenario: A job

- **WHEN** a job applies `site/live` with `SECRETSPEC_PROVIDER` empty
- **THEN** no address is kept, and weir's store is not asked

#### Scenario: A host with the variable set

- **WHEN** a host applies `docs/live` with `SECRETSPEC_PROVIDER` set in its shell, and weir's store holds no address for it
- **THEN** no address is kept
