# Spec Delta

## MODIFIED Requirements

### Requirement: Push takes the folder of a run's files

`timber push <folder>` SHALL take an argument that is an absolute path as
a folder, never a revision, and `--json`; it SHALL ask no landing, and
SHALL exit 0 only when every file of the folder is held, the signed result
among them. The first file not held SHALL give the exit code of its
answer. Without `--json`, why it is not held SHALL be printed on standard
error, which the merge queue gives as the run's outcome
(`a-run-ends-with-the-push-of-its-cache-entries@62a8b66bb680`).

#### Scenario: One file of two refused

- **WHEN** `timber push /srv/run/files` runs over two archives and a signed result, and the store refuses the second archive
- **THEN** standard error names that archive with the store's words, the exit is 1 and no result is written, and a second run writes the archive and the result and exits 0

#### Scenario: An empty folder

- **WHEN** the folder holds no file
- **THEN** the command says so, writes nothing and exits 0

## ADDED Requirements

### Requirement: Push says the hash of the signed result

`timber push <folder>` SHALL answer, where it wrote or found the signed
result, the SHA-256 of its bytes, in a line of its own and as `result` in
the JSON: the hash that a landing commit names it by.

#### Scenario: The result in the answer

- **WHEN** `timber push /srv/run/files --json` pushes one archive and a signed result
- **THEN** `entries` has the archive alone, and `result` has the SHA-256 of `signed-result.json` and whether the store held it already

#### Scenario: A folder with no result

- **WHEN** the folder holds archives and no `signed-result.json`
- **THEN** each is written, the JSON has no `result`, and the exit is 0
