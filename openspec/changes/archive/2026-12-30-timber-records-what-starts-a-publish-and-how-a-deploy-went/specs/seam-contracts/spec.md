# Spec Delta

## ADDED Requirements

### Requirement: The drive store records each start and run of an apply

The drive store SHALL record a start, a run's begin, its end, a lapse and an ask,
each answering where it stands: held in the store's order, or waiting for the
cloud. A report and a refusal SHALL each be recorded with the end of the run that
made it. Where the store can't take one, it SHALL answer unreadable with the
store's words.

#### Scenario: A begin that waits

- **WHEN** a begin is recorded while the store's sync is not connected
- **THEN** the drive store answers that it waits for the cloud, and not that it is held

### Requirement: The drive store answers one installation's events in order

The drive store SHALL answer each event that the rule of when reads of one
installation of a component, or of every one, in the store's one order, with the
repository that it is bound to, the names that it had before and how the events
were read. The policies and the moves that the rule reads SHALL be among them, and
so SHALL the events under each earlier name that the drive store was handed.

#### Scenario: Two installations of one name

- **WHEN** starts of `live` of `site` and of `live` of `web` are held, and the events of `live` of `site` are asked
- **THEN** the answer holds none of `web`'s

#### Scenario: A renamed repository

- **WHEN** a begin of `live` was recorded under `acme/old` and one under `acme/app`, and the drive store of `acme/app` was handed the name `acme/old`
- **THEN** the answer holds both begins in the store's order and names `acme/old`

#### Scenario: Events as last read

- **WHEN** the store's sync is not connected
- **THEN** the events are answered as last read, with the sync's words

### Requirement: The drive store answers each event as the store holds it

The drive store SHALL answer each event by its name and its fields as the store
holds them, so the core hands it to the rule unchanged. It SHALL leave out no event
whose name this timber doesn't know, and SHALL say of it whether its schema lets a
reader pass over it (`each-event-is-critical-unless-its-schema-marks-it-skippable`).

#### Scenario: An event of a later timber

- **WHEN** the store holds an event whose name this timber doesn't know
- **THEN** the answer holds it at its place in the order, and says whether it may be passed over
