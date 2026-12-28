# Spec Delta

## MODIFIED Requirements

### Requirement: The policy's move counts as the publisher's check counts it

A move that names `ci` SHALL count only where the checks of a move
(`move-checks`) count it under that policy: its signer and cause fit how the
channel moves, a workflow made it in a run on the governed branch, its
version has its build record, and the version carries each claim that the
policy asks of it.

#### Scenario: A manual channel

- **WHEN** `stable` is manual, and the timber workflow signed a move of it that names `ci`
- **THEN** the move is refused naming its cause and that `stable` is manual

#### Scenario: A run on another branch

- **WHEN** a `ci` move of `beta` was signed in a run on `dev`
- **THEN** it is refused naming its signer, `main` and the run

#### Scenario: A claim missing

- **WHEN** the policy requires a verdict of `cli:test`, and the version's claims given hold none
- **THEN** the move is refused naming the artifact's digest and the verdict

#### Scenario: A member's review

- **WHEN** the policy requires a review by `chuck`, a member under the root `acme`, and the version carries the review that `chuck` signed
- **THEN** the review counts, told under the root file that the policy record names

#### Scenario: A computer that the policy record does not name

- **WHEN** `studio` signed the move, and the newest policy record lists no `studio`
- **THEN** it is refused naming `studio` and `beta`'s promoters

## ADDED Requirements

### Requirement: A follower refuses what a computer's key signed

A follower holds no history of the publisher's branch, and a key proves none.
So a move or a provenance by a key SHALL count for nothing there, and the
refusal SHALL name its signer, the branch and that the landing cannot be read
(`a-machine-that-the-policy-names-vouches-for-the-publishers-ledger`).

#### Scenario: A computer's move

- **WHEN** the newest policy record lists `studio` by a host key among `beta`'s promoters, and `studio` signed the `ci` move and the provenance of each artifact at the version's revision
- **THEN** the follower refuses the move naming `studio`, `main` and that the landing cannot be read there, and an apply in the publisher's own repository counts it

#### Scenario: A version that a computer built and a workflow moved

- **WHEN** the newest policy record lists `studio`, by a host key, and `main`, a workflow, among `beta`'s promoters, `main` signed the `ci` move in a run on `main`, and `studio` alone made the provenance of the first artifact
- **THEN** the follower refuses the move naming that artifact, `studio` and that the landing cannot be read there
