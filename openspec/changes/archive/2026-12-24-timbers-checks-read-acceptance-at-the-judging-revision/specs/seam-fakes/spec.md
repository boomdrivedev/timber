# Spec Delta

## ADDED Requirements

### Requirement: The fake policy answers the signers a test sets

The fake policy SHALL answer the signers a test sets at a revision, else
those it sets at every revision, and else each signer that the policies
it holds for that revision name, once each with all they let it claim.
It SHALL record each call and let a test script its answer unreadable.

#### Scenario: Signers set at a revision

- **WHEN** a test sets `laptop` and `main` at every revision and `main` alone at `7b0e3d9`
- **THEN** the fake policy answers `main` alone at `7b0e3d9`, and both at any other revision

#### Scenario: No signers set

- **WHEN** a test sets no signers, and requires provenance by `host` for acceptance and names `host` a promoter of `beta`
- **THEN** the fake policy answers `host` once, as one that may claim a provenance and a promotion
