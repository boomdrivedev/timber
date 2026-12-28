## MODIFIED Requirements

### Requirement: A drive's store syncs while an account's host.toml names it

Outside a GitHub Actions job, the store of a drive SHALL sync with its
object while the `host.toml` of an account in flume's configuration
folder names the drive, the first account in id order whose file reads
and names it, and SHALL have no backend otherwise
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`). In a
job, the store SHALL sync as the capability `ci-job-sync` says, and no
`host.toml` SHALL be read. The drive `local` SHALL never sync.

#### Scenario: A host with no host.toml

- **WHEN** a host holds no account's `host.toml` and a publish is recorded for the drive `d1`
- **THEN** the store `timber_d1` opens with no backend and opens no connection

#### Scenario: A host.toml that names the drive

- **WHEN** an account's `host.toml` names the drive `d1` and the serving process leads `timber_d1`
- **THEN** the store's backend is the cloud at that file's `cloud_origin`

#### Scenario: A host.toml in a job

- **WHEN** in a GitHub Actions job, an account's `host.toml` names the drive `d1`, and `timber_d1` is opened
- **THEN** the store's backend is not the cloud at that file's `cloud_origin`, and the file is not read

### Requirement: The serving process leads timber's stores

The host's one serving process SHALL lead timber's store for each drive
that a command asks of it, and sync it. Outside a GitHub Actions job, a
command SHALL ask the serving process for each act on a store, and SHALL
open the store alone, with no backend, for its own length, only where no
serving process answers
(`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
In a job, a command SHALL hold the store as `ci-job-sync` says.

#### Scenario: Two commands and the serving process

- **WHEN** the serving process runs, and two commands record a publish each in `timber_local` at once
- **THEN** both are recorded through the serving process, and neither command opens the store

#### Scenario: No serving process

- **WHEN** no serving process answers and `timber status` runs
- **THEN** status opens the store alone with no backend, and starts no serving process

#### Scenario: A serving process in a job

- **WHEN** in a GitHub Actions job a serving process answers, and `timber status --drive d1` reads the chain of `beta`
- **THEN** status does not ask the serving process, and opens `timber_d1` alone with the job's sync
