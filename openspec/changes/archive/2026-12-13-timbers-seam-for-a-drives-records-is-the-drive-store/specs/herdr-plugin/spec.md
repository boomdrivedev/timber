## MODIFIED Requirements

### Requirement: The four answers are never confused

The pane SHALL render a value, an absence, a refusal and an unreadable
answer each in its own words, wherever one stands. That includes the
whole document, a row, a channel's head or chain, the installations, and
what was published. Each SHALL carry the source's own words verbatim
(58, 59).

#### Scenario: One channel's chain refused

- **WHEN** a repository's answer holds `beta` at a version and `stable`'s chain refused with the drive store's words
- **THEN** the pane shows `beta` and its chain, and `stable` as refused with the drive store's words verbatim, and neither as empty or absent

#### Scenario: Nothing published on this host

- **WHEN** what this host published is answered absent
- **THEN** the pane shows it as absent with the process's words, never as an empty list

### Requirement: The plugin computes no answer of its own

The plugin SHALL render the documents the process answers and nothing
else. It SHALL NOT count installations, read a channel's head from its
chain, compare versions, or turn one answer into another. It SHALL NOT
read a store, a drive store, a policy or git, or run any timber command but
`timber serve` (56, core.31, core.32).

#### Scenario: Counts come from the answer

- **WHEN** a row's installation counts in the process's answer disagree with the repository's own installations' part
- **THEN** the row shows the row's counts as answered, and the opened repository shows its own part as answered

#### Scenario: Nothing but the process is asked

- **WHEN** the pane draws every repository and one repository with the process answering
- **THEN** it has run no `git`, no timber command and no store client, and has asked only the core's address

### Requirement: The pane shows the drive, its store and the store's sync

A repository's view SHALL show, between its channels and its
installations, the drive its answer was read from, the drive's store, and
the store's sync in the words `timber status` prints: no backend; or
whether the store is connected and how many events wait to go, with its
last failure, the cloud's refusal of its token and of a push, each with
when and its own words; or the sync's own answer, leading with its own
word (`a-refused-push-waits-on-its-copy-and-is-shown`).

#### Scenario: A push the cloud refuses

- **WHEN** a repository's answer names the drive `local`, the store `timber_local`, and a sync connected with 2 events waiting and the cloud's refusal of a push of `v1.Refused`
- **THEN** the view shows `drive local, store timber_local: connected, 2 events waiting to go`, then the refusal naming `v1.Refused` and when, then the cloud's words on lines of their own

#### Scenario: A sync that cannot be read

- **WHEN** a repository's answer holds a sync answered unreadable
- **THEN** the view shows the drive and its store, then `unreadable` and the drive store's words, and every other part as answered
