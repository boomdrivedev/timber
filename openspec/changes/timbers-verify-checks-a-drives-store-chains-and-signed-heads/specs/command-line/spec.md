## ADDED Requirements

### Requirement: Verify checks an export with what it is given alone

`timber verify --export <folder> --trust <file>` SHALL take the export's
folder, the trusted root's file and `--json`, and no version,
`--component`, `--branch`, `--policy` or `--drive`. It SHALL read no
bindings file and no policy file, ask the core's one check of an export,
and render its answer (142).

#### Scenario: No bindings file

- **WHEN** `timber verify --export <folder> --trust <file>` runs on a host with no bindings file
- **THEN** it answers the export, and does not answer absent naming the bindings file

#### Scenario: A version beside the export

- **WHEN** `timber verify 1.2.0 --export <folder> --trust <file>` is run
- **THEN** it exits 2, naming the argument it cannot take, and the core is not asked

#### Scenario: No trusted root

- **WHEN** `timber verify --export <folder>` is run with no `--trust`
- **THEN** it exits 2, naming `--trust`, and the core is not asked

### Requirement: Verify of an export exits by the worst of its stores

`timber verify --export` SHALL exit 0 where the export holds, 1 where a
check of a store fails or a head is unproved, 3 where a document or the
trusted root cannot be read, and 4 where the folder is absent or holds
no document (58). Its text SHALL name each store and each check that
does not hold, and its JSON SHALL carry the core's answer whole (57).

#### Scenario: A failed head

- **WHEN** one head of one store of an export fails and every other check holds
- **THEN** `timber verify --export` exits 1, and its text names the store and the head's size

#### Scenario: An unreadable document

- **WHEN** one document of an export cannot be read and every other store holds
- **THEN** `timber verify --export` exits 3, naming the document's file

#### Scenario: An export that holds

- **WHEN** every check of every store of an export holds
- **THEN** `timber verify --export` exits 0, and `--json` prints the answer with each store as holding
