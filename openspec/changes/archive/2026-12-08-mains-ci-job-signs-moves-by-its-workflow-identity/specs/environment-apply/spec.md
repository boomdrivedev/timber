# Spec Delta

## ADDED Requirements

### Requirement: Apply checks a policy's move's run and the version's build record

Where the head of the environment's channel is a `ci` move, the core
SHALL check, before the target is asked anything and after its signer
counts for its kind, that it was made in a run on the governed branch,
and that the version's build record counts (`move-checks`). The first
that fails SHALL refuse the apply naming why, recorded as a refusal of
the act `apply`.

#### Scenario: A head main's workflow signed for a version it built

- **WHEN** `beta`'s head is a `ci` move `main` signed in a run on `main`, each artifact of its version carries `main`'s provenance made in a run on `main` at the version's revision, and every claim the policy requires is held
- **THEN** the target is handed the head's version

#### Scenario: A head signed with a promoter's key

- **WHEN** `beta`'s head is a `ci` move signed by a promoter listed by a host key
- **THEN** the apply is refused naming the signer and that the move was made in no run, the target is asked nothing, and the keeper records a refusal of the act `apply`

#### Scenario: A head whose version was built elsewhere

- **WHEN** `beta`'s head is a `ci` move `main` signed in a run on `main`, and its version's notes carry provenance from `laptop` alone
- **THEN** the apply is refused naming the notes and the build record, and the target is asked nothing

### Requirement: Apply refuses a person's move made in a CI job's run

Where the head of the environment's channel is a `person` move whose
signature was made in a CI job's run, the core SHALL refuse the apply
naming its signer and the run, before the target is asked anything,
whatever list the signer is on
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: main's workflow signed stable's person's move

- **WHEN** `stable` names no approvers, `main` may claim a promotion and is listed by main's workflow, and `stable`'s head is a `person` move `main` signed in a run on `main`
- **THEN** the apply is refused naming `main` and the run, and the target is asked nothing
