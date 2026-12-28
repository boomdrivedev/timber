# Spec Delta

## ADDED Requirements

### Requirement: The fake store lists signed results as the stores do

The fake store SHALL list each name under `cache/runs/` among its cache
entries, as `runs/` and the rest of the name, SHALL remove an entry only at
the digest and the moment given, and SHALL let a test read the moment that
each name under `cache/` was made at.

#### Scenario: A result beside an entry

- **WHEN** a signed result and a build's entry are named in the fake store
- **THEN** the listing has both, and the result's moment is the fake's clock

#### Scenario: An entry pushed again

- **WHEN** an entry is listed, named again after the clock moved, and removed as it was listed
- **THEN** the removal is refused naming the later moment

### Requirement: The fake landing answers the recent landings that a test dates

The fake landing SHALL let a test give a landing a date, or none that can be
read, and lines that cannot be read, and say that a branch or a tag still
reaches it after its branch is deleted, and SHALL answer the recent landings
by that. It SHALL let a test make the clone one
that is not whole, and refuse the question then.

#### Scenario: A dated landing of a deleted branch

- **WHEN** a test dates a landing of `bolt/x` that names a result, deletes `bolt/x`, and says that the landing is still reached
- **THEN** the landing is answered for a moment before its date, and not for one after it

#### Scenario: A landing with no date and one with a line

- **WHEN** a test gives one landing no date that can be read, and another, of the branch asked about, a line that cannot be read
- **THEN** both are answered, the first last and with no date, the second with its line and as the branch's

#### Scenario: A clone that is not whole

- **WHEN** a test says that the clone is shallow
- **THEN** the recent landings are refused, and the newest landings are answered as before

## REMOVED Requirements

### Requirement: The fake store leaves signed results out of its listing

**Reason**: The store seam lists signed results now.

**Migration**: "The fake store lists signed results as the stores do" takes its place, and keeps the moment that a test reads.
