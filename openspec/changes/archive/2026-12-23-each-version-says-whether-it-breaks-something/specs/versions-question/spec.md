# Spec Delta

## ADDED Requirements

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

Each version's `breaking` SHALL come in the answer of protocol 8, whose
`hello` keeps its number, and every field that the answer had SHALL keep
its name and its form. An answer from a process that does not give
`breaking` yet has no such field, which says nothing of a break.

#### Scenario: A tool that knows only the earlier fields

- **WHEN** a tool that reads the fields it knows and passes over others asks a drive's versions
- **THEN** the `hello` names protocol 8, and each earlier field reads as before beside `breaking`

## MODIFIED Requirements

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
