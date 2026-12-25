# versions-question Specification

## Purpose
The question that another tool on the host asks timber's serving process
about a drive: each channel's newest version and when it moved there, and
the versions with their notes, once the host's copy of the drive's store
holds the event that the asker heard of.

## Requirements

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

### Requirement: The answer holds each repository that the drive's store names

An answer SHALL hold one entry for each repository that a publish or a
promotion in the drive's store names, in the order of their names, or
the one entry of the repository that the question names. A named
repository that the store holds nothing of SHALL be absent, naming it and
the drive.

#### Scenario: Two repositories

- **WHEN** `timber_d1` holds publishes of `acme/app` and `acme/site`, and a question names `d1` alone
- **THEN** the answer holds an entry for `acme/app` and then one for `acme/site`

#### Scenario: One repository named

- **WHEN** a question names `d1` and the repository `Acme/App`
- **THEN** the answer holds the entry of `acme/app` alone

#### Scenario: A repository the drive has nothing of

- **WHEN** a question names `d1` and `acme/other`, which no event of `timber_d1` names
- **THEN** the answer is absent, naming `acme/other` and `d1`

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

### Requirement: Each channel's head is its own answer

A head SHALL be given in the one answer form, so a chain that the drive
store refuses or cannot read leaves every other channel and repository
answered (`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A forked chain

- **WHEN** the chain of `next` of `lib` holds a fork, and `slow` of `lib` holds none
- **THEN** the head of `next` is refused naming the claims of the fork, and the head of `slow` is answered

### Requirement: An entry gives the versions with their notes

An entry SHALL give each version that the drive's store holds the publish
of, ordered by component and then by the version rules, with its index,
its tag and its notes, the version's notes as `timber status` gives them.

#### Scenario: Two versions with notes

- **WHEN** 0.1.0 and 0.2.0 of `lib` were published with notes, and a checkout of `acme/app` on the host holds their commits
- **THEN** the entry gives both, 0.1.0 first, each with its index, its tag and the notes that `timber status` gives it

#### Scenario: No checkout on the host

- **WHEN** no command run in a checkout of `acme/app` on this host has named it, and the entry is asked
- **THEN** its channels and versions are answered, and the notes of each version that has notes are unreadable, saying that no checkout on this host has named `acme/app`

### Requirement: A version's notes are text, absent or unreadable

Notes SHALL be in the one answer form, one of three: the text, also where
it names no step; absent, where the version has none; unreadable with the
reason, where they cannot be had. Notes that are not answered SHALL take
nothing else from the answer. While no publish record carries the text,
this departs from
`a-versions-notes-are-rendered-by-the-version-rules-tool@990a3f831b04`,
as each surface does: the notes are rendered at each read.

#### Scenario: A version offered before records carried notes

- **WHEN** the publish of 0.1.0 of `lib` says nothing of notes
- **THEN** 0.1.0's notes are absent, naming `lib` and 0.1.0

#### Scenario: Notes that cannot be had

- **WHEN** the notes of 0.2.0 cannot be had, and those of 0.1.0 can
- **THEN** 0.2.0's notes are unreadable with the reason, and 0.1.0's notes and each channel's head are answered

### Requirement: Each version says which channels moved to it

Each version of an entry SHALL carry its `moves`: each move that brought
a channel of the repository to it, by the channel and the moment, oldest
first, from each chain that is answered. A version that a chain moved a
channel to, and that no publish in the store names, SHALL be given too,
with no tag, and with its notes unreadable saying so.

#### Scenario: A version that a channel has left

- **WHEN** `next` moved to 0.1.0 and then to 0.2.0
- **THEN** 0.1.0 carries the move of `next` to it, and so says that the channel once held it

#### Scenario: A version that no channel took

- **WHEN** 0.3.0 was published and no channel moved to it
- **THEN** 0.3.0 is given with an empty list of moves

#### Scenario: A version whose publish is not recorded

- **WHEN** `next` moved to 0.1.0, and the store holds no publish of 0.1.0
- **THEN** 0.1.0 is given with that move and no tag, and its notes are unreadable saying that the store holds no publish of it

### Requirement: Each version says where it runs

Each version of an entry SHALL carry `runs` in the one answer form: each
installation that runs it, with when it converged, as `timber status`
answers it in the repository's checkout. Where that is not answered,
`runs` SHALL be its answer, and the rest of the entry SHALL stand.

#### Scenario: An installation that runs a version

- **WHEN** the newest counted report of the installation `site` says that it runs 0.2.0's index
- **THEN** 0.2.0's `runs` names `site` and when it converged, and 0.1.0's is an empty list

#### Scenario: The landing cannot be read

- **WHEN** the landing answers unreadable in the checkout of `acme/app`
- **THEN** each version's `runs` is unreadable with the landing's words, and each channel's head and each version's notes are answered

### Requirement: A question that names an event waits until the copy holds it

A question that names `event` SHALL be answered only once the host's copy
of the drive's store holds the event of that number and can be read, for
up to 30 seconds from when it was asked. A question that names none SHALL
not wait for one. The wait SHALL hold back no other ask of the store.

#### Scenario: The event is held already

- **WHEN** the copy of `timber_d1` holds its events up to 42, and a question names event 42
- **THEN** it is answered at once

#### Scenario: The event comes during the wait

- **WHEN** a question names event 42 while the copy holds events up to 41, and event 42, a move of `next` to 0.2.0, then reaches the copy
- **THEN** the question is answered once it does, with `next` at 0.2.0

#### Scenario: Another ask during the wait

- **WHEN** a question waits for an event of `timber_d1`, and a command records a publish in `timber_d1`
- **THEN** the command is answered while the question still waits

### Requirement: Only an event that the store has numbered counts as held

In a synced store, an event SHALL count as held only where it is one of
the object's events, so an event of this host that the object has not
taken yet, whose number can still change, SHALL never stand for the event
of that number. In a store with no backend, each event that it holds
counts.

#### Scenario: An event of this host that still waits to go

- **WHEN** the copy holds the object's events up to 41 and one event of this host that waits to go, and a question names event 42
- **THEN** the question waits for the object's event 42

### Requirement: An event that does not come is said to be missing

Where the copy does not hold the named event when the wait ends, the
answer SHALL be unreadable, naming the store and the event. Its words
SHALL say the last event that the copy holds, the sync's trouble where it
has one, and to ask again later. They SHALL hold nothing of any
repository.

#### Scenario: The copy stays behind

- **WHEN** a question names event 42 of `timber_d1`, and the copy still holds events up to 41 when the wait ends
- **THEN** the answer is unreadable, says that this computer does not hold event 42 of `timber_d1` yet, that it holds events up to 41, and to ask again later

#### Scenario: Asked again

- **WHEN** event 42 reaches the copy after that answer, and the same question is asked again
- **THEN** it is answered

### Requirement: An answer holds nothing of another drive

Everything in an answer SHALL come from the store of the drive that the
question names, from the checkout of a repository that this store
records, and from the index of each version, read by the digest that this
store names. That SHALL hold also where the host serves other drives, and
where that checkout last named another drive.

#### Scenario: One repository in two drives

- **WHEN** `d1` records 0.1.0 of `acme/app`, `d2` records 0.2.0 of it, its checkout on the host last named `d2`, and a question names `d1`
- **THEN** the answer gives 0.1.0 with its notes, and nothing of it names 0.2.0

#### Scenario: Another drive's repository

- **WHEN** `acme/secret` has records in `d2` alone, and a question names `d1`, with or without `acme/secret`
- **THEN** no answer gives a channel, a version or notes of `acme/secret`, and none says that another drive has it

#### Scenario: Any two drives

- **WHEN** any records are held in two drives, and each drive is asked about
- **THEN** each answer is the same as the answer of a host that holds that drive's records alone

### Requirement: An answer says how it was read

Each entry SHALL say how the drive's store was read: from its source, or
as last read at a moment with the sync's words
(`a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up`). A
store that was never read from its source SHALL make the answer
unreadable with those words, never an empty list.

#### Scenario: A drive with no cloud

- **WHEN** a question names `local`
- **THEN** each entry says that it was read from its source

#### Scenario: A copy cut off from the cloud

- **WHEN** `timber_d1` was read from its source at a moment, and its sync then lost its connection
- **THEN** each entry says that moment and the sync's words, beside its channels and versions

### Requirement: The question writes nothing and starts nothing

Answering SHALL record no event, change no channel and ask no target. A
drive that this host keeps no store of, and that no account's `host.toml`
names, SHALL be absent, and no store SHALL be made for it. Where no
serving process answers on the socket, nothing SHALL start one for the
question (`the-service-manager-starts-each-resident`).

#### Scenario: Asked twice

- **WHEN** a drive is asked about twice with nothing recorded between
- **THEN** both answers give the same channels and versions, and the store holds the events it held before

#### Scenario: A drive this host does not know

- **WHEN** a question names `d9`, for which there is no store and no `host.toml`
- **THEN** the answer is absent naming `d9`, and no folder `stores/timber_d9` is made

### Requirement: Each version says whether it breaks something

Each version of an entry SHALL carry `breaking` in the one answer form:
`ok` with `true` or `false`, as the version's index says, or `absent`,
naming the component and the version, where the index says nothing of it.
An index that says nothing SHALL never be answered as `false`
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: Yes, no and not said

- **WHEN** `lib` has 0.1.0, published before indexes said it, 0.2.0, whose index says no, and 0.3.0, whose index says yes, and the drive is asked about
- **THEN** 0.1.0's `breaking` is `absent` naming `lib` and 0.1.0, 0.2.0's is `ok` with `false`, and 0.3.0's is `ok` with `true`

#### Scenario: A version that no channel took

- **WHEN** 0.3.0's index says yes and no channel moved to it
- **THEN** 0.3.0 is given with an empty list of moves, and its `breaking` is `ok` with `true`

### Requirement: The word of a break comes from the version's index alone

`breaking` SHALL be what the index holds whose digest the drive's store
names for the version, read in the store that the version was published to
(`a-published-version-stays-where-it-was-published`). It SHALL never be
made from the number, the notes or the commits. It is the one part of an
answer that is read outside the drive's store and the checkout.

#### Scenario: A break that only the history shows

- **WHEN** 0.1.0's index says nothing of a breaking change, and a commit of 0.1.0 is `feat!: drop the old flag`
- **THEN** its `breaking` is `absent`

#### Scenario: Two stores

- **WHEN** 0.1.0 was published to one store and 0.2.0 to another, and each index says yes
- **THEN** each version's index is read in its own store, and each `breaking` is `ok` with `true`

### Requirement: An index that cannot be read is said to be unread

Where a version's index cannot be read, for whatever reason, its
`breaking` SHALL be `unreadable` with the reason, and never `absent`. It
SHALL take nothing else from the answer
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A store that does not answer

- **WHEN** the store of 0.2.0 does not answer, and the one of 0.1.0 does
- **THEN** 0.2.0's `breaking` is `unreadable` with the store's words, and 0.1.0's `breaking`, each version's notes and each channel's head are answered

#### Scenario: An index that the store no longer holds

- **WHEN** the store that 0.2.0 was published to answers that it does not hold its index
- **THEN** 0.2.0's `breaking` is `unreadable` naming the index

#### Scenario: No checkout on the host

- **WHEN** no command run in a checkout of `acme/app` on this host has named it, and the entry is asked
- **THEN** each version's `breaking` is `unreadable`, saying that no checkout on this host has named `acme/app`

### Requirement: Reading the indexes holds an answer back only so long

An answer SHALL start no read of an index later than 20 seconds after its
first, and SHALL read the newest version of each component first. Each
version whose index it did not come to SHALL have `breaking`
`unreadable`, saying so and to ask again. An index read once SHALL not be
read again for the same repository and drive while the process runs.

#### Scenario: More versions than the time allows

- **WHEN** `lib` has 0.1.0, 0.2.0 and 0.3.0, and the time ends after one read
- **THEN** 0.3.0's `breaking` is answered, those of 0.2.0 and 0.1.0 are `unreadable` and say to ask again, and the rest of the entry is answered

#### Scenario: Asked again

- **WHEN** the same question is asked after that answer, with time for two reads
- **THEN** all three are answered, and the index of 0.3.0 was read once

#### Scenario: A read that failed

- **WHEN** a store did not answer for 0.2.0's index, answers now, and the question is asked again
- **THEN** the index is read again, and 0.2.0's `breaking` is answered

### Requirement: The answer grows within its protocol

Each version's `breaking` SHALL come in the answer, and an answer SHALL gain
a field with no change of the `hello`'s number, every field that it had
keeping its name and its form. A change of a field's form SHALL take the
next number, as the form of an error and of a time took 10. An answer from a process that does
not give `breaking` yet has no such field, which says nothing of a break.

#### Scenario: A tool that knows only the earlier fields

- **WHEN** a tool that reads the fields it knows and passes over others asks a drive's versions
- **THEN** the `hello` names protocol 10, and each earlier field reads as before beside `breaking`
