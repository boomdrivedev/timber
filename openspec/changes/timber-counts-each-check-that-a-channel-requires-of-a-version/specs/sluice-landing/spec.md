# Spec Delta

## ADDED Requirements

### Requirement: The results at a revision are the signed records under it

Checks-at SHALL read the run records under every signer's
`refs/sluice/runs/<signer>` for the revision itself, at the revision's
own path and with a signed statement that names it as its combination,
and SHALL answer one result for each result of each, as verdicts-of does
for the combination that landed a revision. A record whose signed
statement names another combination SHALL be left out.

#### Scenario: A check run after the landing

- **WHEN** `main` landed a revision on a combination whose record holds `cli:test`, and `forge` then recorded a run of the revision holding a pass of `cli:test-tools`
- **THEN** checks-at answers that pass alone, by `forge`, carrying its record's envelope, and verdicts-of answers `cli:test` alone

#### Scenario: A record under the revision that names another

- **WHEN** a record at the revision's path holds a signed statement naming another combination
- **THEN** checks-at leaves it out

#### Scenario: A revision whose merge was tested as itself

- **WHEN** the combination that landed a revision is the revision itself
- **THEN** checks-at answers the results of that record, since each was made at the revision

### Requirement: A replayed result at a revision is the pass that ran

Checks-at SHALL carry a replayed result as the signed pass that ran on
the same key and system, and SHALL answer nothing for a replay with no
such pass, as verdicts-of does.

#### Scenario: A replayed check

- **WHEN** `forge`'s record of a revision holds `cli:test-tools` replayed, and `box` recorded the pass that ran on that key and system for another combination
- **THEN** checks-at answers `box`'s pass with `box`'s envelope, and not the replay

### Requirement: The results at a revision are read as every record is

Checks-at SHALL read the remote where it answers, and otherwise the
host's copy as last fetched with the time and the remote's words; it
SHALL answer unreadable with those words where the copy holds nothing,
and an empty set where no remote is bound, as verdicts-of does.

#### Scenario: The remote gone after a read

- **WHEN** checks-at answered a result, and the remote is then removed
- **THEN** checks-at answers that result as last fetched, with git's words

#### Scenario: No remote

- **WHEN** no remote is bound and checks-at is asked of a landed revision
- **THEN** it answers an empty set
