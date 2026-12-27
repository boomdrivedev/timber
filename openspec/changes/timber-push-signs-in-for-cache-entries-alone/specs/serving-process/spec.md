## ADDED Requirements

### Requirement: The process names a drive's registry

Asked on `drive-store.sock` for a drive's registry, the process SHALL
answer the registry that the cloud names with the sync token of that
drive's store, its `name`, its `path` and whether it is `hosted`, or none
where the cloud names none. Where the store has no sync or the cloud gives
no token, it SHALL answer unreadable in the sync's words.

#### Scenario: A drive with a registry

- **WHEN** a client asks for the registry of `d1`, and the cloud's sync token names `registry.timber.dev/acme`, `shop` and `hosted`
- **THEN** the process answers those three

#### Scenario: A drive with no sync

- **WHEN** a client asks for the registry of a drive that no `host.toml` names
- **THEN** the process answers unreadable, naming the drive's store

### Requirement: The process gives a registry statement to its asker alone

Asked for a registry statement for a drive and an origin, the process SHALL
answer the statement that weir signs with the key of the host that the
drive's `host.toml` attaches, for that origin and that moment. It SHALL
write the statement to the asker alone, keep none, and hold none in a log.
An ask SHALL wait on no store's lock
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`).

#### Scenario: A statement for an origin

- **WHEN** a client asks for a statement for `d1` and `https://app.timber.dev`, and then once more
- **THEN** each answer is a statement of its own that the host's key verifies for that origin, and neither is in the process's log

#### Scenario: A store that is busy

- **WHEN** another ask holds the lock of `d1`'s store, and a client asks for a statement for `d1`
- **THEN** the statement is answered while the lock is held

#### Scenario: A drive with no account

- **WHEN** a client asks for a statement for a drive that no `host.toml` names
- **THEN** the process answers unreadable naming the drive, and reads no key

## MODIFIED Requirements

### Requirement: The process's hello gives its version and who keeps it

The first line of the process on `drive-store.sock` SHALL name timber,
the number of the socket's protocol, 9 or later, the version of timber
that runs, empty where its installer wrote none, and whether a service
manager started it. The form of these four, of the ask to take over and
of the line that says that the process ends SHALL stay in each later
protocol, so a timber of any later protocol reads them.

#### Scenario: A service manager's process

- **WHEN** a client connects to a process of 0.51.0 started with `--managed`
- **THEN** the first line names `timber`, protocol 10, `0.51.0`, and that a service manager started it

#### Scenario: A build with no version

- **WHEN** a client connects to a process whose binary has no `timber.version` beside it, started without `--managed`
- **THEN** the first line names protocol 10 and an empty version, and that no service manager started it
