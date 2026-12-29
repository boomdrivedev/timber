# Spec Delta

## ADDED Requirements

### Requirement: Newest is each branch's last landing done in its log

The sluice landing SHALL answer newest with each branch whose log it
holds and whose head the remote holds, or the repository where no
remote is bound, at the revision the last landing done in the log moved
the branch to (77, C.5, sluice 23). A log that records no landing done
SHALL answer nothing of its branch. Read from the copy, it SHALL answer
each branch whose log the copy holds, as last fetched.

#### Scenario: A branch landed twice

- **WHEN** sluice lands two revisions on `main` one after the other, and newest is asked
- **THEN** it answers `main` at the revision the second landing moved it to

#### Scenario: A landing begun on a bolt

- **WHEN** sluice's log for `bolt/x` holds one landing done and a later landing begun and not done
- **THEN** newest answers `bolt/x` at the revision the landing done moved it to

#### Scenario: A bolt deleted with its log left

- **WHEN** the remote holds sluice's log of `bolt/x` and no branch `bolt/x`
- **THEN** newest does not answer `bolt/x`

#### Scenario: Newest as last fetched

- **WHEN** newest was answered from the remote, the remote then does not answer, and newest is asked again
- **THEN** it answers each branch whose log the copy holds, saying it was read from the copy with the time it was fetched and git's words
