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
write the statement to the asker alone, keep none, and hold none in a file
of its state folder or in any debug text.
An ask SHALL wait on no store's lock
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`).

#### Scenario: A statement for an origin

- **WHEN** a client asks for a statement for `d1` and `https://app.timber.dev`, and then once more
- **THEN** each answer is a statement of its own that the host's key verifies for that origin, and no file in the process's state folder holds either

#### Scenario: A store that is busy

- **WHEN** another ask holds the lock of `d1`'s store, and a client asks for a statement for `d1`
- **THEN** the statement is answered while the lock is held

#### Scenario: A drive with no account

- **WHEN** a client asks for a statement for a drive that no `host.toml` names
- **THEN** the process answers unreadable naming the drive, and reads no key

#### Scenario: A host.toml that does not read

- **WHEN** a client asks for a statement for `d1`, and the one `host.toml` is no attachment
- **THEN** the process answers unreadable naming that file, and reads no key

### Requirement: The process signs a statement for its own cloud alone

The process SHALL sign a registry statement for one origin: that of the
cloud it serves, `TIMBER_CLOUD`'s as the process starts, else
`https://app.timber.dev`. Asked for any other origin, or for text that is
none, it SHALL read no key, and SHALL answer unreadable naming its own,
saying that another cloud is served by a `timber serve` that a person
starts with `TIMBER_CLOUD`.

#### Scenario: Another origin

- **WHEN** a client asks for a statement for `d1` and `https://tokens.example`, `http://app.timber.dev` or `https://app.timber.dev:8443`
- **THEN** the process answers unreadable naming `https://app.timber.dev` and `timber serve` with `TIMBER_CLOUD`, and the host's key is not read

#### Scenario: A process started for another cloud

- **WHEN** a person starts `timber serve` with `TIMBER_CLOUD` set to `https://timber.example`, and a client asks for a statement for `d1` and that origin, and then for `https://app.timber.dev`
- **THEN** the first answer is a statement that the host's key verifies for `https://timber.example`, and the second is unreadable naming `https://timber.example`

### Requirement: A process that a command starts takes no cloud

A command that starts the serving process SHALL start it without
`TIMBER_CLOUD`, whatever the command's own holds, since the process serves
every later command of the host.

#### Scenario: A command with another cloud

- **WHEN** a command whose `TIMBER_CLOUD` is `https://timber.example` finds no serving process and starts one
- **THEN** the process it starts has no `TIMBER_CLOUD`, and signs for `https://app.timber.dev` alone

### Requirement: The process answers its own user alone

timber's state folder SHALL have the mode 0700 and `drive-store.sock` the
mode 0600 whatever the umask of the process, a folder that others could
reach among them. The process SHALL read the user of each asker from the
system, and SHALL close the connection with no line written where it is
not the process's own user, or where the system gives none.

#### Scenario: An open umask

- **WHEN** the process starts with the umask 000 over a state folder of the mode 0755
- **THEN** the folder has the mode 0700, and the socket 0600

#### Scenario: Another user

- **WHEN** a process of another user connects to the socket
- **THEN** the connection is closed, it gets neither the `hello` nor an answer, and an ask that it wrote is not taken

### Requirement: A command speaks to its own user's process alone

A command that connects to `drive-store.sock` SHALL read from the system
the user of the process at the other end. Where that is not the command's
own user, or the system gives none, it SHALL write nothing to the process,
and SHALL answer unreadable, naming the socket and the two users that it
knows.

#### Scenario: Another user's process

- **WHEN** a process of another user listens on the socket, and a command of this user asks for a store
- **THEN** the command answers unreadable naming the socket and both users, and the process hears no line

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
