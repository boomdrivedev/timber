# Spec Delta

## MODIFIED Requirements

### Requirement: The process's hello gives its version and who keeps it

The first line of the process on `drive-store.sock` SHALL name timber,
the number of the socket's protocol, 10 or later, the version of timber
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
