# Spec Delta

## MODIFIED Requirements

### Requirement: A version is counted or refused whole

A check SHALL answer one verdict for the whole version: counted, where it
meets every required check and every artifact satisfies every required
claim; or refused, naming each required check not met or, where all are
met, the first artifact found wanting in the index's order, its first
wanting claim in the policy's order, and why (28, 58). A seam that cannot
be read SHALL be answered unreadable naming what, with its own words,
never as a refusal (58, 59).

#### Scenario: One artifact wanting refuses the version

- **WHEN** a version names two artifacts and the second carries no provenance
- **THEN** the move is refused naming the second artifact and the required provenance, and nothing is signed, appended or attached

#### Scenario: A store that cannot be read

- **WHEN** the store cannot read the claims of an artifact
- **THEN** the answer is unreadable from the store naming that digest, with the store's own words, and is no refusal

#### Scenario: Two checks not met

- **WHEN** a version meets neither of the two checks `stable` requires, and its second artifact carries no provenance
- **THEN** the move is refused naming both checks and no artifact
