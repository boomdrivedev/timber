# Spec Delta

## ADDED Requirements

### Requirement: A recent landing is read from every branch and tag

The landing SHALL answer the recent landings from the commits that any
branch or tag of the remote reaches, or of the repository's own where no
remote is bound, by every parent and not the first alone. A landing's date
SHALL be its commit's committer date. A tag that names no commit SHALL be
passed over. A line in no form of sluice's SHALL name no result, and each
other line of its commit SHALL count.

#### Scenario: A line in another form

- **WHEN** a landing on `bolt/x` has one line in no form of sluice's and one that names a result
- **THEN** the landing is answered with the one result

#### Scenario: A landed bolt whose branch is gone

- **WHEN** `bolt/x` landed work, then landed on `main`, and its branch was deleted
- **THEN** the landing of the work on `bolt/x` is answered beside `main`'s

#### Scenario: A landing that only a tag reaches

- **WHEN** a branch is deleted whose last landing a tag names
- **THEN** that landing is answered

#### Scenario: An older commit in between

- **WHEN** a landing after the moment lies below a commit that is dated before it
- **THEN** the landing is answered

#### Scenario: A landing that nothing reaches

- **WHEN** `bolt/y` is deleted, and no branch and no tag reaches its landing
- **THEN** it is not answered

### Requirement: A shallow or a partial clone has no answer for the recent landings

Asked for the recent landings, the landing SHALL refuse in a shallow clone
and in a partial one, saying which it is and to fetch the whole history.

#### Scenario: A shallow clone

- **WHEN** the clone was made with a depth of one
- **THEN** the answer is refused, saying that the clone is shallow

#### Scenario: A partial clone

- **WHEN** the clone was made with the filter `blob:none`
- **THEN** the answer is refused, saying that the clone is partial

### Requirement: Every branch of the remote is there before the answer

With a remote bound, the landing SHALL bring each branch and tag that the
remote lists into the clone before it answers the recent landings, and be
unreadable where one cannot be brought. With none bound, it SHALL list the
branches of each remote that the repository has, and refuse where its own
branch of that name is missing or does not hold the remote's head, naming
the branch and the remote.

#### Scenario: A clone of one branch, its remote bound

- **WHEN** the clone was made of `main` alone, the landing binds its remote, and `bolt/x` there names a result
- **THEN** the landing of `bolt/x` is answered

#### Scenario: A clone of one branch, no remote bound

- **WHEN** the clone was made of `main` alone, and the landing binds no remote
- **THEN** the answer is refused naming `bolt/x` and the remote

#### Scenario: A branch that is behind

- **WHEN** the landing binds no remote, and the remote's `bolt/x` has a commit that the repository's own `bolt/x` does not hold
- **THEN** the answer is refused naming `bolt/x` and the remote

#### Scenario: A repository with no remote

- **WHEN** the repository has no remote
- **THEN** its own branches and tags are read
