# Spec Delta

## MODIFIED Requirements

### Requirement: A command that opens the store alone waits its turn

A command that opens a store alone SHALL wait up to 30 seconds for the
store that another command holds, and then answer unreadable naming the
store. Only a write to a drive that a `host.toml` names, with the store
`timber` among the drive's stores, SHALL start the serving process,
which then leads the store; a read SHALL start none, but one that had an
older process end, as `serving-process` says.

#### Scenario: A store held past the wait

- **WHEN** one command holds `timber_local` alone for longer than 30 seconds and a second command asks it
- **THEN** the second answers unreadable naming `timber_local`

#### Scenario: A write to a synced drive

- **WHEN** no serving process answers, an account's `host.toml` names `d1` and lists the store `timber` among its stores, and a publish is recorded for `d1`
- **THEN** the serving process is started, and it records the publish and syncs `timber_d1`

## ADDED Requirements

### Requirement: A command too old to start the serving process holds the store alone

A write to a synced drive where no serving process answers, by a timber
older than the newest that has run as that process, SHALL start none. It
SHALL say why on standard error, naming the newer version, and SHALL
open the store alone, so its events wait on the host for the next
serving process.

#### Scenario: A build with no version writes

- **WHEN** a serving process of 0.51.0 has run and ended, and a timber with no version records a publish for the synced drive `d1`
- **THEN** the publish is recorded in `timber_d1`, no process is started, and standard error names 0.51.0

#### Scenario: A build with no version reads

- **WHEN** in the same place, that timber reads the chain of `beta`
- **THEN** it opens the store alone and says nothing of the process

### Requirement: A command whose connection closed takes a way again

A command whose serving process has ended SHALL take a way to the store
again, as its first act did, and SHALL send again an ask that the
process did not take: one whose line it could not write, or that the
process answered by saying that it ends. Where a service manager started
that process, the command SHALL wait up to 30 seconds for the next one
and SHALL start none. Any other ask with no answer SHALL be unreadable,
and SHALL NOT be sent again.

#### Scenario: A hand-over between two acts

- **WHEN** a command has recorded a publish, a newer command then has the process end and another answers, and the first command records a promotion
- **THEN** the promotion is recorded through the new process

#### Scenario: A service manager's process between two acts

- **WHEN** in the same case the process was started with `--managed`, and the next answers three seconds after the command's ask
- **THEN** the command waits, is answered by it, and started none

#### Scenario: An ask that crosses with the end

- **WHEN** a command writes the record of a publish as the process ends, and the process says that it ends in place of an answer
- **THEN** the command sends the record to the next process, and the store holds the publish one time

#### Scenario: A killed process

- **WHEN** the process is killed after a command has written the record of a publish and before the answer
- **THEN** the command is unreadable naming the process, and sends the record to no other
