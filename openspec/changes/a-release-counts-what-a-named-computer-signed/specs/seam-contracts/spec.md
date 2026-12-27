# Spec Delta

## ADDED Requirements

### Requirement: verify is asked of a claim of timber's or of a merge queue's result

The core SHALL say with each verify whether the envelope is told as a
claim of timber's or as a merge queue's result, by where it holds the
envelope and never by what the envelope says of itself. A verdict told for
its check, from a landing or carried in a provenance, SHALL be told as a
result, and every other envelope as a claim.

#### Scenario: A landing's result

- **WHEN** a result that the landing answered is told for its check
- **THEN** the signer seam is asked of a merge queue's result

#### Scenario: A provenance and what it carries

- **WHEN** a version's provenance and the verdict it carries are told
- **THEN** the signer seam is asked of a claim for the provenance and of a result for the verdict

#### Scenario: A move carried as a verdict

- **WHEN** a provenance carries, as a verdict of `test`, a promotion that a key listed for verdicts of `test` signed in timber's name
- **THEN** it is asked as a result, and does not count

### Requirement: A signer may give the listing that would name a maker

The signer SHALL answer, for an envelope and what it is told as, the text
by which a policy would list the maker of a good signature on it, or none
where the profile gives no such text. The answer SHALL count for nothing: it
is given to a person in a refusal alone.

#### Scenario: A pool's workflow

- **WHEN** the listing is asked of the workflow identity's profile for a record that a workflow on a branch signed
- **THEN** it is the workflow's identity, as a policy's `workflow` line lists it

#### Scenario: A signature that is not good

- **WHEN** the record's payload was changed after it was signed
- **THEN** the answer is none

### Requirement: A signer may give the fingerprint of a listing

The signer SHALL answer, for the text of a listing, the fingerprint by which
a person compares its key on the computer that holds it, or none where the
profile gives none. The answer SHALL count for nothing.

#### Scenario: A profile that gives no fingerprint

- **WHEN** the fingerprint is asked of the workflow identity's profile
- **THEN** the answer is none

### Requirement: A verdict carries the replays that answer with it

A verdict that the landing answers for a pass of another commit SHALL carry
each replay by which it is the revision's: the signer it was recorded under,
its envelope as made and where it was found. A verdict of the revision's own
SHALL carry none. The landing SHALL not judge who signed a replay.

#### Scenario: A pass of the revision's own

- **WHEN** a verdict is of a check that ran for the revision
- **THEN** it carries no replay, and is written in the form it had before
