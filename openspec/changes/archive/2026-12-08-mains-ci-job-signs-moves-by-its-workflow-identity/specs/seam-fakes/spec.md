# Spec Delta

## ADDED Requirements

### Requirement: The fake signer tells the run a scripted identity signs in

A test SHALL be able to script an identity of the fake signer as a CI
job's, signing in a run on a branch it names, or on no branch. The fake
SHALL then sign each claim as that identity in such a run at the
claim's revision, carrying the run in the signature's material, and
SHALL tell the run back at verify; an identity not so scripted SHALL
sign in no run. A test SHALL be able to forge a signature's run.

#### Scenario: main's CI job scripted

- **WHEN** a test scripts `main` as signing in a run on `main`, and the fake signs a provenance about revision `4f2a9c1` as `main`
- **THEN** verify names `main` and the run on `main` at `4f2a9c1`

#### Scenario: A key's identity

- **WHEN** the fake signs a claim as `desk`, which no test scripted as a CI job's
- **THEN** verify names `desk` and no run

#### Scenario: A run forged

- **WHEN** a test forges a signature of `main` as made in a run on `dev`
- **THEN** verify names `main` and the run on `dev`
