# Spec Delta

## ADDED Requirements

### Requirement: A policy's landing is a kind of claim

`policy_landing` SHALL be a kind of claim, written under timber's
predicate type for it. Its subject SHALL be the digest of the policy
file, or of no bytes where the revision holds no file. It SHALL name the
landed revision and no build. Its body SHALL name each root file by name,
path and digest, in order by name, and the digest of the envelope of the
record before it, or none for the repository's first
(`a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it`).

#### Scenario: A record written and read back

- **WHEN** a `policy_landing` claim about a policy file's digest at revision `4f2a9c1`, naming the root `acme` with its path and digest and a predecessor, is written in its machine-readable form and read back
- **THEN** it is the same claim, its predicate type timber's for `policy_landing`

#### Scenario: The first record

- **WHEN** a `policy_landing` claim names no predecessor
- **THEN** its body holds no predecessor, and it reads back naming none

#### Scenario: Read as no member's signature

- **WHEN** a `policy_landing` claim is read as a `policy_change`, or a `policy_change` as a `policy_landing`
- **THEN** it is none
