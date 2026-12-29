# Serving process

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
- **THEN** the first line names `timber`, the number of its protocol, `0.51.0`, and that a service manager started it

#### Scenario: A build with no version

- **WHEN** a client connects to a process whose binary has no `timber.version` beside it, started without `--managed`
- **THEN** the first line names the number of its protocol and an empty version, and that no service manager started it

## ADDED Requirements

### Requirement: An envelope crosses the socket as its bytes

The serving process and its client SHALL give each other an envelope as
the base64 of its own bytes, under a protocol number of its own, so the
envelope that the store holds is the one that the command signed or read.

#### Scenario: An envelope with another tool's spacing

- **WHEN** a client asks the process to record a move whose envelope's JSON has spaces and a member that timber does not know
- **THEN** the store holds those bytes, at their digest
