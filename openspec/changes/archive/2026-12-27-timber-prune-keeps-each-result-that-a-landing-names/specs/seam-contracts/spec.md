# Spec Delta

## MODIFIED Requirements

### Requirement: One interface per seam
Each seam of Part B SHALL be exactly one interface holding that seam's
operations and no other: the store (66 to 72, 138, 145), the build (74,
75, 139), the landing (77, 78, 145), the signer (79, 80,
`a-listed-signer-that-cannot-be-read-is-unreadable`), the policy (82,
131, 136, 145, `the-policy-seam-answers-the-repositorys-declarations`),
a projection (84 to 86, 137, 140), a target (88 to 91) and the drive store
(120, 121). A profile implements one interface and nothing of the core
(core.2).

#### Scenario: Each seam's operations
- **WHEN** a reader lists the operations of each seam's interface
- **THEN** the store has put-bytes, put-artifact, put-copy, attach, claims-of, name, resolve, read, versions, cache-entries and remove-cache-entry; the build has ensure, report, left and restore; the landing has landed, verdicts-of, newest, naming-since, results-of, read-result, again, checks-at and ask-checks; the signer has sign, verify and reads; the policy has policy-for, channels, installations, cache-kept and declarations; a projection has pack, render, serve, pinned, requires, satisfying and fetch; a target has desired, current, apply, report, credentials, outputs, settings-handed and run-gives-credentials; the drive store has append and chain; and no interface has any other

#### Scenario: The seams name no tool
- **WHEN** the seams' code is searched for the names core.1 rules out
- **THEN** none appears, and the code imports nothing of any profile

### Requirement: The store lists and removes cache entries

The store seam SHALL list every cache entry it holds for the repository and
build profile it is bound for, each by its build identity with the digest
its name is at and its push moment where the store holds one, and an entry
it cannot read answered on its own. It SHALL remove one entry by its build
identity, only where its name is at the digest and has the push moment
given, and no other name or bytes another name reaches (145, 54, 100).

#### Scenario: An entry listed

- **WHEN** a store holds a cache entry made at some bytes
- **THEN** the listing names its build identity, the bytes' digest and its push moment

#### Scenario: A removal from where the name is not

- **WHEN** a cache entry's removal names a digest the entry's name is not at
- **THEN** it is refused naming the digest the name is at, and the entry is still listed

#### Scenario: A removal of no entry

- **WHEN** a removal names a build identity the store holds no entry for
- **THEN** it is absent naming the entry

#### Scenario: A removal of an entry pushed again

- **WHEN** an entry is listed, named again where it is at a later moment, and then removed as it was listed
- **THEN** the removal is refused naming the later moment, and the entry is still listed

## ADDED Requirements

### Requirement: A signed result is listed under its own name

The listing of the cache entries SHALL answer each signed result of the
repository beside the bound build profile's entries, as `runs/sha256-` and
the 64 hex digits of its bytes' digest, with that digest and its push
moment. The removal SHALL take it by that name as it takes any entry.

#### Scenario: A result beside an entry

- **WHEN** a store holds one build's entry and one signed result, and its cache entries are listed
- **THEN** the listing has both, the result as `runs/sha256-` and its digest's hex digits, each with its moment

#### Scenario: A result removed

- **WHEN** the result is removed as it was listed
- **THEN** its name resolves to nothing, and the build's entry still resolves

### Requirement: An entry pushed again is a refusal of its own

The refusal of a removal whose entry has another push moment than the one
given SHALL name the moment that the entry has, or that it has none, and
SHALL round-trip through the machine-readable form (57, 58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal with a moment and the one with none are each written as JSON and read back
- **THEN** each reads as the same refusal

### Requirement: The landing answers the recent landings that name results

The landing SHALL answer, for a branch and a moment, each landing commit
dated after it that a branch or a tag of the repository's remote reaches and
that names signed results, once each, the newest first, with its revision, its
date, its results and whether the branch landed it; an empty set where there
is none. It SHALL answer nothing as last fetched: where the remote does not
answer, the answer is unreadable in the remote's words (59, 77).

#### Scenario: Two landings, one after the moment

- **WHEN** one landing that names a result is dated before the moment, and another after it
- **THEN** the answer holds the second alone, with its date and its results

#### Scenario: A landing that names none

- **WHEN** a landing after the moment says that it has no result, and another says nothing of results
- **THEN** neither is answered

#### Scenario: A remote that does not answer

- **WHEN** the remote stopped answering after the landing last read it
- **THEN** the answer is unreadable in the remote's words

### Requirement: What cannot be read of a recent landing is answered with it

A recent landing SHALL carry each of its lines that is to name a signed result
and cannot be read, as written, and whether the line has a form that the
landing does not know or is plainly broken. One that has such a line and names
no result SHALL be answered too. One whose date cannot be read SHALL be
answered with none, after every other. What a revision's landing says, where a
line of it cannot be read, SHALL carry the results that its other lines name.

#### Scenario: A line beside a result

- **WHEN** a landing after the moment has a line that cannot be read and one that names a result
- **THEN** it is answered with both

#### Scenario: A landing with no date

- **WHEN** one landing that names a result has a date after the moment, and another has none that can be read
- **THEN** both are answered, the second last and with no date

### Requirement: A clone that is not whole answers no recent landings

Asked for the recent landings, the landing SHALL refuse where the clone does
not hold the whole history of every branch and tag of its remote, saying
what it lacks. No other question of the landing SHALL be refused for it.

#### Scenario: Another question in such a clone

- **WHEN** the landing is asked in a shallow clone whether its branch landed the head, and then for the recent landings
- **THEN** the first is answered as ever, and the second is refused

## REMOVED Requirements

### Requirement: A signed result is listed as no build's entry

**Reason**: Prune removes a signed result once its keeping time has passed, so the listing that prune reads has to hold it.

**Migration**: The listing answers it under `runs/`, as "A signed result is listed under its own name" says. Only prune asks for the listing.
