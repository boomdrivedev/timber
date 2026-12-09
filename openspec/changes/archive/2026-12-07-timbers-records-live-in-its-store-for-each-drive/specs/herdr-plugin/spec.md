## MODIFIED Requirements

### Requirement: The pane shows what status prints on a machine that never published

On a machine that never published, a repository's view SHALL show every
part of the answer the process gives at its path. That answer is what
`timber status --json` prints in its checkout. The root answer the
pane renders SHALL be the one the process makes for the same host (57,
132).

#### Scenario: The binary's own documents

- **WHEN** the root and a repository's answers are made for a scratch host whose repository declares two channels with promotions in the drive's store and has no record of a publish
- **THEN** they equal the documents the plugin's tests render, apart from times, revisions and digests, and the pane's frames of them show every channel, version, promotion, the environments' answer and the absent record

## ADDED Requirements

### Requirement: The pane shows the drive, its store and the store's sync

A repository's view SHALL show, between its channels and its
environments, the drive its answer was read from, the drive's store, and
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
- **THEN** the view shows the drive and its store, then `unreadable` and the keeper's words, and every other part as answered
