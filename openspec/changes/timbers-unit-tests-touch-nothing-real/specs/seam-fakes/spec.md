## MODIFIED Requirements

### Requirement: The fake keeper answers as last read

The fake keeper SHALL keep, per channel, the chain as it last answered
it, and once made unreachable SHALL answer a channel it has answered
with that chain, the time it answered by the fakes' clock and the words
it was made unreachable with, and a channel it never answered
unreadable with those words; append SHALL then be unreadable (C.13,
C.14). Every chain it answers while reachable SHALL say it was read from
the keeper itself.

#### Scenario: Unreachable after a read

- **WHEN** the fake keeper answers `stable`'s chain, is made unreachable with the words `ref unreadable`, and is asked again
- **THEN** it answers the same claims, the fakes' fixed moment as the time of the first answer, and `ref unreadable`, and an append is unreadable with those words

### Requirement: The fake landing answers as last fetched

The fake landing SHALL keep, as its copy, what it held when it last
answered, and once made unreachable SHALL answer every question from
that copy, saying so, with the time of that answer by the fakes' clock
and the words it was made unreachable with; made unreachable before it
answered anything, it SHALL answer unreadable with those words (77, C.5,
C.6). While reachable, every answer SHALL say it was read from the
landing itself.

#### Scenario: Unreachable after a read

- **WHEN** the fake landing answers a landed revision, is made unreachable with the words `remote hung up`, and is asked again
- **THEN** it answers landed from the copy, with the fakes' fixed moment as the time of the first answer, and `remote hung up`

#### Scenario: A landing after the last answer

- **WHEN** the fake landing answers of `main`, lands another revision on it, is made unreachable, and is asked of that revision
- **THEN** it answers not landed from the copy, with the time of its last answer

#### Scenario: Unreachable before any answer

- **WHEN** the fake landing is made unreachable before it answered anything, and landed and verdicts-of are asked
- **THEN** both answer unreadable with the words it was made unreachable with

### Requirement: The fake store lists and removes cache entries with when each was pushed

The fake store SHALL stamp each name it makes or moves under `cache/`
with its clock, the fakes' fixed moment unless a test sets one, and
never the host's (logic-is-tested-as-units-and-few-tests-run-the-binary),
and SHALL let a test set an entry's moment, or none. It SHALL list and
remove cache entries as the store's contract says, keep the bytes a
removed name named, and record both operations (145, 54).

#### Scenario: A removed entry's bytes

- **WHEN** a test removes a cache entry from the fake store
- **THEN** the name is gone, the bytes it named are still held, and the record names the removal

#### Scenario: A moment a test sets

- **WHEN** a test sets the fake store's clock and a cache entry is then made
- **THEN** the listing answers the entry pushed at that moment

#### Scenario: A moment no test sets

- **WHEN** a cache entry is made in a fake store whose clock no test set
- **THEN** the listing answers the entry pushed at the fakes' fixed moment, the same on every run
