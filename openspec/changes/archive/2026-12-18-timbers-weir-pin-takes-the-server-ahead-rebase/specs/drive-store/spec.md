## MODIFIED Requirements

### Requirement: A drive's store syncs while an account's host.toml names it

Outside a GitHub Actions job, a drive's store SHALL sync with its
object while an account's `host.toml` in flume's configuration folder
names the drive and lists the store `timber`, the first account in id
order whose file reads and does, and SHALL have no backend otherwise
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`). In a
job, it SHALL sync as the capability `ci-job-sync` says, and read no
`host.toml`. The drive `local` SHALL never sync.

#### Scenario: A host with no host.toml

- **WHEN** a host holds no account's `host.toml` and a publish is recorded for the drive `d1`
- **THEN** the store `timber_d1` opens with no backend and opens no connection

#### Scenario: A host.toml that names the drive

- **WHEN** an account's `host.toml` names the drive `d1` and lists the store `timber` among its stores, and the serving process leads `timber_d1`
- **THEN** the store's backend is the cloud at that file's `cloud_origin`

#### Scenario: A host.toml that names the drive and not the store

- **WHEN** an account's `host.toml` names the drive `d1` and lists no store `timber` among its stores, and `timber_d1` is opened
- **THEN** the store opens with no backend and opens no connection

#### Scenario: A host.toml in a job

- **WHEN** in a GitHub Actions job, an account's `host.toml` names the drive `d1`, and `timber_d1` is opened
- **THEN** the store's backend is not the cloud at that file's `cloud_origin`, and the file is not read

### Requirement: A command that opens the store alone waits its turn

A command that opens a store alone SHALL wait up to 30 seconds for the
store that another command holds, and then answer unreadable naming the
store. Only a write to a drive that a `host.toml` names, with the store
`timber` among the drive's stores, SHALL start the serving process,
which then leads the store; a read SHALL start none.

#### Scenario: A store held past the wait

- **WHEN** one command holds `timber_local` alone for longer than 30 seconds and a second command asks it
- **THEN** the second answers unreadable naming `timber_local`

#### Scenario: A write to a synced drive

- **WHEN** no serving process answers, an account's `host.toml` names `d1` and lists the store `timber` among its stores, and a publish is recorded for `d1`
- **THEN** the serving process is started, and it records the publish and syncs `timber_d1`
