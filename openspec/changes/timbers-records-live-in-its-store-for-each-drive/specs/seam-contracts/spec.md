## MODIFIED Requirements

### Requirement: The keeper's contract

The keeper SHALL answer append, given a channel with its component, a
promotion claim and the digest of the promotion it names as its
predecessor, with the claim held at the head of that channel's chain,
or refused naming the claim at the head (120); and chain, given a
channel with its component, with every promotion claim of it in order
from the first, or absent when none is held (121). Two components'
channels of one name SHALL be two chains (125).

#### Scenario: An append whose predecessor is not the head

- **WHEN** append is given a predecessor that is not the head of the channel's chain
- **THEN** it is refused naming the claim at the head, and the chain is unchanged

#### Scenario: A chain read as last read

- **WHEN** the source holding a chain the host has read cannot be reached, and the chain is asked
- **THEN** the answer is the claims as last read, the time of that read and the source's words, and an append is unreadable

#### Scenario: An empty chain read as last read

- **WHEN** the host last read a channel's chain holding no claim, and the source holding it then cannot be reached
- **THEN** the answer is a chain of no claims, the time of that read and the source's words, and not absent

#### Scenario: Two components' chains of one name

- **WHEN** a promotion is appended to `beta` of `lib` and the chain of `beta` of `web` is asked
- **THEN** the chain of `beta` of `web` is absent

#### Scenario: The keeper's one profile

- **WHEN** a host is bound with no bindings file and with one that names every table
- **THEN** the keeper is timber's store for the command's drive in both, and no git ref or store attachment holds a chain

## ADDED Requirements

### Requirement: The keeper records a publish, a report and a refusal

The keeper SHALL record a publish, a report or a refusal it is given,
answering it held. A record whose like the keeper holds already SHALL be
answered held and written once: a publish by its component and version,
a report by its envelope's digest. Where the store cannot take it, the
record SHALL be unreadable with the store's words.

#### Scenario: A publish recorded twice

- **WHEN** the same publish of `0.2.0` of `lib` is recorded twice
- **THEN** both answer held, and the keeper answers one publish of `0.2.0`

### Requirement: The keeper answers the publishes it holds

The keeper SHALL answer the publishes of the repository it holds, of
one component or of every one, in the order they were recorded, each as
it was recorded, absent where it holds none, and unreadable naming a
record that cannot be read, never as absent.

#### Scenario: Two components' publishes

- **WHEN** `0.1.0` of `lib` and `1.0.0` of `web` are recorded, and the publishes of `lib` are asked
- **THEN** the keeper answers `0.1.0` of `lib` alone

### Requirement: The keeper answers an environment's reports

The keeper SHALL answer every report it holds of one environment and
its component, each with the index it is about and its envelope as
signed, uncounted, in the order they were recorded, and say how they
were read as a chain does.

#### Scenario: Two reports of one environment

- **WHEN** reports of `srv` on `0.3.0` and on `0.4.0` are recorded
- **THEN** the reports of `srv` answer both, each with its index and envelope

### Requirement: The keeper answers the refusals it holds

The keeper SHALL answer every refusal it holds of the repository, in the
order they were recorded, each as it was recorded, absent where it holds
none, and unreadable naming a record that cannot be read, never as
absent.

#### Scenario: A refusal read back

- **WHEN** a refusal of the act `promote` naming `stable`, the branch `main` and an index is recorded, and the refusals are asked
- **THEN** the keeper answers that refusal as it was recorded

### Requirement: The keeper says how it reads its store

The keeper SHALL answer how it reads its store now, reaching no remote:
from the source; or as last read, with the moment it last read from the
source and the source's words; and unreadable with those words where it
never read from the source.

#### Scenario: A keeper whose source cannot be reached

- **WHEN** the keeper read its store from the source at a moment, and the source then cannot be reached
- **THEN** its read answers as last read at that moment with the source's words

#### Scenario: A keeper never read from its source

- **WHEN** the keeper never read its store from the source, and the source cannot be reached
- **THEN** its read, its publishes and its refusals answer unreadable with the source's words

### Requirement: The keeper answers its sync

The keeper SHALL answer the sync of the store it keeps: none where the
store has no backend, else whether it is connected, how many events
wait to go, its last error with its time, and the cloud's refusal of a
push naming the event and the reason. Answering it SHALL reach no
remote.

#### Scenario: A store with no backend

- **WHEN** the sync of the store of `local` is asked
- **THEN** the keeper answers that it has no backend
