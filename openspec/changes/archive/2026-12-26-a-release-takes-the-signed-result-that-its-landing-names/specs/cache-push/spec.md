# Spec Delta

## MODIFIED Requirements

### Requirement: A push of a folder writes each file a run hands over

Asked to push a folder, the push SHALL write each file in it but the
signed result as the cache entry of the build whose identity the file's
name bears, under a name that holds the identity and the first 32
characters of the bytes' digest
(`a-run-ends-with-the-push-of-its-cache-entries@62a8b66bb680`). It SHALL choose none
of them, and SHALL ask no landing, build, policy, signer or projection. A
folder with no file SHALL write nothing and be no refusal.

#### Scenario: The same folder twice

- **WHEN** a folder with the archives of two builds is pushed, and then pushed again
- **THEN** each archive stands under its build identity and digest, and the second push answers both held already, adds no bytes, and gives each name the second push's moment

#### Scenario: Other bytes of one build

- **WHEN** a second folder holds other bytes for a build identity that the store has an entry of
- **THEN** both entries stand, each under its own digest

#### Scenario: A registry

- **WHEN** a folder is pushed to a registry
- **THEN** each file's entry is a tag of the build profile's cache repository, the signed result's is a tag of `cache/runs`, and no other repository is asked

### Requirement: A folder that holds anything else is refused whole

A push of a folder SHALL follow no link. It SHALL refuse a folder that
holds a link, a folder, or a file that is not `signed-result.json` and
whose name is no build identity, alone or followed by `.` and an ending,
naming it, before anything is written.

#### Scenario: A link, a folder and a name of no build

- **WHEN** a folder holds an archive and beside it a link, a folder or `notes.txt`
- **THEN** the push is refused naming what it held, and the store is asked nothing

### Requirement: A push of a folder answers a file once its name gives its bytes

A push of a folder SHALL answer a file as written, or held already, only
once the store gives that file's bytes by the entry's name. It SHALL stop
at the first file whose answer is another, and write nothing after it.

#### Scenario: A store that fails one entry

- **WHEN** the store takes the first of three files, fails the second, and the push is asked again once the store is well
- **THEN** the first push answers the first written and the second not, and asks the store nothing of the third, and the second push answers the first held already and the other two written

## ADDED Requirements

### Requirement: A push writes the signed result last

The file `signed-result.json` of a folder SHALL be the run's signed
result. A push SHALL write it only once each other file of the folder is
held, under a name that holds the whole SHA-256 of its bytes, and SHALL
answer it once that name gives its bytes. So a result never stands
without its files.

#### Scenario: Two files and their result

- **WHEN** a folder with two archives and `signed-result.json` is pushed
- **THEN** the store records both archives and the read of each before the result's name, and the result reads back by the SHA-256 of its bytes

#### Scenario: A file that fails before the result

- **WHEN** the store fails the second of two archives beside a signed result
- **THEN** no name of the result is made

#### Scenario: A file that gives other bytes back

- **WHEN** the store names an archive and gives other bytes by that name
- **THEN** the push answers that file refused, and no name of the result is made

### Requirement: A signed result alone is refused

A push of a folder SHALL refuse one that holds `signed-result.json` and no
other file, before anything is written: a result that names no file is not
stored, and one that names files stands only after them.

#### Scenario: No file beside the result

- **WHEN** a folder holds `signed-result.json` alone
- **THEN** the push is refused naming the file, and the store is asked nothing

### Requirement: A push of bytes that are there renews their moment

Where a file's name, or the signed result's, is at the same bytes already,
a push of a folder SHALL name it there again, so its push moment is the
new push's and its keeping time starts again.

#### Scenario: A result pushed again after ten days

- **WHEN** a folder with an archive and its signed result is pushed, and pushed again ten days later
- **THEN** the push moment of both names is the second push's, and each is answered held already
