# Spec Delta

## ADDED Requirements

### Requirement: The fake signer records what each envelope was told as

The fake signer SHALL record with each verify whether it was asked of a
claim of timber's or of a merge queue's result, and SHALL answer both by the
same signatures. It SHALL answer the listing that a test scripts for an
identity's signatures, and none otherwise.

#### Scenario: Both recorded

- **WHEN** one envelope is verified as a claim and then as a result
- **THEN** both answer the same, and the calls name the one and then the other

#### Scenario: A scripted listing

- **WHEN** a test scripts a listing for `studio`, and the listing is asked of an envelope by `studio` and of one by `box`
- **THEN** the first answers that listing and the second none
