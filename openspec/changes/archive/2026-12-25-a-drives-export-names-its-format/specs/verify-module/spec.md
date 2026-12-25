# Spec Delta

## MODIFIED Requirements

### Requirement: The module answers as verify of an export does

The module SHALL export `verify(export, trust, at)` for a JavaScript
host. `export` is the JSON text of an object that maps each document's
file name to its text, `trust` the trusted root's text, and `at` the
moment of the check in RFC 3339. Where the trusted root reads and its
`[sigstore]` names no files, it SHALL give the text that
`timber verify --export --json` prints for the same documents, trusted
root and moment (142).

#### Scenario: An export that holds

- **WHEN** the module is given the documents of an export whose every check holds, its trusted root and a moment
- **THEN** it gives the text that `timber verify --export --json` prints for them, whose answer is ok and whose export holds

#### Scenario: A head of another key

- **WHEN** one head of the store `timber_d1` is signed by a key that the trusted root does not give
- **THEN** the module's answer names `timber_d1` and that head's size, as the binary's does

#### Scenario: Boom's store

- **WHEN** the export holds the document of a boom store
- **THEN** the module answers its chain and its heads, and says that its steps are not checked here, as the binary does

#### Scenario: A document of a later format

- **WHEN** the document `timber_d1.json` of an export names the format `boomdrive-export/2`
- **THEN** the module's answer names that file and that format and says that a newer timber is needed, as the binary's does
