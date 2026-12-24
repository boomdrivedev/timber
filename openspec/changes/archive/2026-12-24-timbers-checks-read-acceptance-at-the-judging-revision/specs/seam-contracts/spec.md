# Spec Delta

## ADDED Requirements

### Requirement: The policy answers the signers it names

The policy SHALL answer, for a revision, each signer its policy names,
with its verifier and what it may claim, once each, in the order the
policy names them, as every other answer of that revision carries the
signer. A revision that holds no policy, or whose policy names no
signer, SHALL answer an empty list, never absent
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: The signers at two revisions

- **WHEN** one revision's policy names `laptop` and `main`, and a later one's names `main` alone under another key
- **THEN** the first answers `laptop` and `main`, and the later answers `main` with its new key

#### Scenario: A revision with no policy

- **WHEN** the signers are asked at a revision that holds no policy
- **THEN** the answer is an empty list
