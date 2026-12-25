# Spec Delta

## ADDED Requirements

### Requirement: An index's causes read under either set of names

read SHALL answer an index's mark, its previous index, its causes and its
private marks from the annotations `dev.timber.mark`,
`dev.timber.previous`, `dev.timber.causes` and `dev.timber.private` where
the index has the type `application/vnd.timber.index.v1`, as it answers
them under the names of before.

#### Scenario: Causes under each set of names

- **WHEN** the same index naming a mark, a previous index, two causes and a private mark is held under each set of names
- **THEN** a read of each answers the same four
