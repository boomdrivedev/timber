# Spec Delta

## MODIFIED Requirements

### Requirement: Another tool asks for a drive's versions on the serving process's socket

The serving process SHALL take, on `drive-store.sock` after its `hello`,
a line that is a JSON object with `question` `"versions"` and `drive`,
and optionally `repository`, its `owner` and `name`, and `event`, a
number, and SHALL answer it with one line
(`residents-speak-json-lines-over-a-unix-socket`,
`timbers-serving-process-leads-its-stores-and-a-command-opens-one-alone-where-none-answers`).
Its `hello` SHALL name protocol 10 or later.

#### Scenario: A drive asked about

- **WHEN** a tool connects to the socket, reads the `hello`, and writes `{"question":"versions","drive":"d1"}`
- **THEN** the `hello` names protocol 10, and one line answers with each repository of `d1`

#### Scenario: A command's ask on the same connection

- **WHEN** a command's ask and a versions question are written in turn on one connection
- **THEN** each is answered with one line, in the order asked, the command's as before

### Requirement: The answer's line is in the one answer form

The line that answers a versions question SHALL be in the form that
`--json` gives each answer: `answer` `"ok"` with its `value`, or `error`
with its `kind`, its `message` and its `next`
(`every-tool-prints-an-error-in-one-json-form`,
`absent-refused-and-unreadable-are-three-answers`). A question that does
not read SHALL be unreadable with the parser's words, and SHALL leave the
connection open.

#### Scenario: A question with no drive

- **WHEN** `{"question":"versions"}` is written, and then `{"question":"versions","drive":"local"}`
- **THEN** the first line holds an `error` of the `kind` `unreadable` whose `message` names `drive`, and the second answers `"ok"`

#### Scenario: A drive of no drive's form

- **WHEN** a question names the drive `a b`
- **THEN** it is refused naming the drive, and no store is opened

### Requirement: An entry gives each channel's newest version and when it moved there

An entry SHALL give each channel that a promotion of the repository
names, by its component and its name, with its head: the version, its
index and `moved_at`, the moment of the move as text in UTC, as
the channel's chain holds them (`a-channels-head-is-read-from-its-chain`,
`a-recorded-time-is-rfc-3339-in-a-field-named-at`).
A channel that nothing has moved yet SHALL have no place in the entry.

#### Scenario: A channel moved twice

- **WHEN** the channel `next` of `lib` moved to 0.1.0 and later to 0.2.0, at 2026-01-01T00:00:02Z
- **THEN** the entry gives `next` of `lib` at 0.2.0, its index, and the `moved_at` `2026-01-01T00:00:02Z`

#### Scenario: A channel moved back

- **WHEN** `next` moved to 0.1.0, to 0.2.0, and back to 0.1.0
- **THEN** the entry gives `next` at 0.1.0 and the moment of the third move

#### Scenario: A repository with no move

- **WHEN** `acme/app` has a publish and no promotion
- **THEN** its entry has an empty list of channels, and its versions

### Requirement: The answer grows within its protocol

Each version's `breaking` SHALL come in the answer, and an answer SHALL gain
a field with no change of the `hello`'s number, every field that it had
keeping its name and its form. A change of a field's form SHALL take the
next number, as the form of an error and of a time took 10. An answer from a process that does
not give `breaking` yet has no such field, which says nothing of a break.

#### Scenario: A tool that knows only the earlier fields

- **WHEN** a tool that reads the fields it knows and passes over others asks a drive's versions
- **THEN** the `hello` names protocol 10, and each earlier field reads as before beside `breaking`
