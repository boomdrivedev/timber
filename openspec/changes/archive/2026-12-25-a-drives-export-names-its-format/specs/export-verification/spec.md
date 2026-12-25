# Spec Delta

## ADDED Requirements

### Requirement: A document's format is read before its other members

`verify` SHALL read a document's `format` before it judges any other
member, wherever in the document the member stands. It SHALL read a
document whose `format` is `boomdrive-export/1`, and no other. A document
of another format, or of none, SHALL be answered unreadable for its
format alone, naming its file, and each other store SHALL be answered.

#### Scenario: A format that verify reads

- **WHEN** a document's `format` is `boomdrive-export/1` and its other members are of that form
- **THEN** `verify` reads it and answers its store

#### Scenario: A later format with members of its own

- **WHEN** a document's `format` is `boomdrive-export/2`, and it holds a member that `boomdrive-export/1` does not name and lacks `heads`
- **THEN** its answer names `boomdrive-export/2`, and neither the member nor `heads`

#### Scenario: The format as the last member

- **WHEN** a document of `boomdrive-export/2` holds `format` after every other member
- **THEN** its answer is the one it has with `format` first

#### Scenario: A later format beside one that reads

- **WHEN** an export holds `timber_d1.json` of `boomdrive-export/2` and `boom_d1.json` of `boomdrive-export/1`
- **THEN** `verify` answers `timber_d1.json` unreadable and answers `boom_d1`, and the export does not hold

### Requirement: A later format is answered as needing a newer timber

Where a document's `format` is `boomdrive-export/` and a whole number
above the one that `verify` reads, the answer SHALL name that format and
the one that this timber reads, and SHALL say that a newer timber is
needed to read the export.

#### Scenario: The next format

- **WHEN** a document's `format` is `boomdrive-export/2`
- **THEN** the answer names `boomdrive-export/2` and `boomdrive-export/1`, and says to check the export with a newer timber

#### Scenario: A number of many digits

- **WHEN** a document's `format` is `boomdrive-export/100000000000000000000`
- **THEN** the answer names it whole, and says to check the export with a newer timber

### Requirement: A format of no export is answered with what to write

Where a document has no `format`, or one that is not `boomdrive-export/`
and a whole number above 0 with no leading zero, the answer SHALL say so,
naming the value where there is one, and SHALL give the member that a
document holds, `"format": "boomdrive-export/1"`. It SHALL NOT say that a
newer timber is needed.

#### Scenario: No format

- **WHEN** a document holds every member of its form but `format`
- **THEN** the answer says that the document names no format, and gives `"format": "boomdrive-export/1"`

#### Scenario: A format of something else

- **WHEN** a document's `format` is `acme/1`, `boomdrive-export/0`, `boomdrive-export/01` or the number 1
- **THEN** the answer names that value and gives `"format": "boomdrive-export/1"`, and does not name a newer timber

## MODIFIED Requirements

### Requirement: An export holds one document for each store

A drive's export SHALL be a folder of JSON documents, one for each store
of the drive. Each document SHALL name its format, the store's id and its
object's class, and hold the store's events in their order, its signed
heads, and the proofs that tie them. `verify` SHALL read each `.json`
document of the folder, and nothing else of it.

#### Scenario: Two stores

- **WHEN** an export holds `timber_d1.json` and `flume_d1.json`, each a document of its store
- **THEN** `verify` answers for the two stores, `timber_d1` and `flume_d1`, and for no other

#### Scenario: A folder with no document

- **WHEN** `verify` is given a folder that holds no `.json` document
- **THEN** it answers absent, naming the folder, and checks nothing

#### Scenario: A document that does not read

- **WHEN** a document of the export is not JSON, or lacks its format, the store's id, its class, its events or its heads
- **THEN** `verify` answers that document unreadable, naming its file, and answers each other store

### Requirement: A document's members are named

A store's document SHALL be one JSON object with the members `format`,
the form it is in; `store`, the store's id; `class`, its object's class;
`events`, its run of events in their order; `heads`, the text of each
signed head; and, where it holds them, `before`, the subtrees before its
first event; `consistency`, each consistency proof with its two sizes;
and `included`, each event held alone with its size and inclusion proof.

#### Scenario: A whole log

- **WHEN** a document holds `format`, `store`, `class`, `events` from event 1 and `heads`, and no other member
- **THEN** `verify` reads it, and needs no `before`, `consistency` or `included`

#### Scenario: A member of no form

- **WHEN** a document of the format that `verify` reads holds a member that the form does not name
- **THEN** `verify` answers that document unreadable, naming the member
