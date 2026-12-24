# Spec Delta

## ADDED Requirements

### Requirement: The fake policy answers the unknown keys a test sets

The fake policy SHALL hold the unknown keys that a test sets at a revision.
Asked of that revision in the plain way, each answer SHALL be unreadable
naming the first of them. Asked as of an older revision, each answer SHALL
be what the test set for the revision, and the unknown keys SHALL be those
set.

#### Scenario: A key set at one revision

- **WHEN** a test sets one unknown key at a revision and none at another
- **THEN** the channels of the first are unreadable naming the key, those of the first as of an older revision are answered, and the second is answered in both ways
