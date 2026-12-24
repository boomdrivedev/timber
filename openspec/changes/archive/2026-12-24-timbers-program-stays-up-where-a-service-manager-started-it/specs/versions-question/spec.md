# Spec Delta

## MODIFIED Requirements

### Requirement: Another tool asks for a drive's versions on the serving process's socket

The serving process SHALL take, on `drive-store.sock` after its `hello`,
a line that is a JSON object with `question` `"versions"` and `drive`,
and optionally `repository`, its `owner` and `name`, and `event`, a
number, and SHALL answer it with one line
(`residents-speak-json-lines-over-a-unix-socket`,
`timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers`).
Its `hello` SHALL name protocol 8 or later.

#### Scenario: A drive asked about

- **WHEN** a tool connects to the socket, reads the `hello`, and writes `{"question":"versions","drive":"d1"}`
- **THEN** the `hello` names protocol 8 or later, and one line answers with each repository of `d1`

#### Scenario: A command's ask on the same connection

- **WHEN** a command's ask and a versions question are written in turn on one connection
- **THEN** each is answered with one line, in the order asked, the command's as before

### Requirement: The answer grows within its protocol

Each version's `breaking` SHALL come in the answer of protocol 8 or
later. It came in with protocol 8 and moved no number, and every field
that the answer had SHALL keep its name and its form. An answer from a
process that does not give `breaking` yet has no such field, which says
nothing of a break.

#### Scenario: A tool that knows only the earlier fields

- **WHEN** a tool that reads the fields it knows and passes over others asks a drive's versions
- **THEN** the `hello` names protocol 8 or later, and each earlier field reads as before beside `breaking`
