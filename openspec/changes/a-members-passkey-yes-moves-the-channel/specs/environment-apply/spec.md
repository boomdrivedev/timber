# Spec Delta

## ADDED Requirements

### Requirement: Apply verifies a person's head under the root at the landed head

Where the head of the environment's channel is a person's move, the
core SHALL tell its signature through the channel's approvers as the
policy at the governed branch's landed head names them, each member
under the root that revision holds, before the target is asked
anything, and SHALL refuse the apply where it is no member's, naming
the signer (143, `a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied

- **WHEN** the head of `stable`'s chain is a move `chuck` signed under `acme`, and the landed head's policy lists `chuck` under `acme` as `stable`'s approver
- **THEN** the target is handed the head's version

#### Scenario: A root that no longer names the authority

- **WHEN** the landed head's `acme` root names none of the authorities that issued the certificate of `chuck`'s move at the head of `stable`
- **THEN** the apply is refused naming `chuck` and `stable`'s approvers, and the target is asked nothing

#### Scenario: A person's move by a key at the head

- **WHEN** the head of `stable`'s chain is a person's move a host key signed before this change
- **THEN** the apply is refused naming its signer, saying a person's move is signed by a member, and the target is asked nothing

### Requirement: Apply's answer names who moved the channel

Apply's answer SHALL name the head's asker's kind, the signer the signer
seam told its signature by and, for a person's move, the member that
signer is, in the one form every surface renders
(`a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied names who asked

- **WHEN** the head of `stable`'s chain is a person's move that `chuck`, listed as the member `mbr_7Q2` under `acme`, signed, and the apply hands the target its version
- **THEN** the answer names `person` as the head's asker's kind, `chuck` as its signer and `mbr_7Q2` as its member, in its text and its JSON

#### Scenario: The policy's move applied names its signer

- **WHEN** the head of `beta`'s chain is the policy's move `main` signed, and the apply hands the target its version
- **THEN** the answer names `ci` as the head's asker's kind and `main` as its signer, and no member

## MODIFIED Requirements

### Requirement: Apply checks the head's signer for its kind

Before the target is asked anything, the core SHALL check the head's
signer against those the channel's policy names for its kind of move
(`move-checks`, `a-channel-move-is-signed-by-whoever-makes-it`): the
promoters for the policy's move, whose cause fits how the channel
moves; for a person's move the approvers, or with none named the
members the policy lets claim a promotion. Any other SHALL refuse the
apply naming the signer and who may sign; a head naming no kind, naming
the head.

#### Scenario: A policy's move by no promoter

- **WHEN** `[signers]` lets `main` alone claim a promotion, and the head of `beta`'s chain is a policy's move signed by `laptop`
- **THEN** the apply is refused naming `laptop` and `main`, and the target is asked nothing

#### Scenario: A person's move by no approver

- **WHEN** `stable` names `chuck` as its one approver, and the head of its chain is a person's move that `dana`, another member under `acme`, signed
- **THEN** the apply is refused naming `dana` and `chuck`, and the target is asked nothing

#### Scenario: A policy's move whose cause does not fit

- **WHEN** `beta` follows each publish, and the head of its chain is a policy's move signed by one of its promoters whose cause is reports
- **THEN** the apply is refused naming the cause and how `beta` moves, and the target is asked nothing

#### Scenario: A move made before the asker's kind

- **WHEN** the head of `stable`'s chain names no asker's kind and is signed by `gate`, which `[signers]` still lets claim a promotion, and every claim the policy requires is held
- **THEN** the apply is refused naming the head's claim, `gate` and that it names no asker's kind, the target is asked nothing, and the keeper records one refusal of the act `apply` naming the environment and the version

### Requirement: Apply refuses a person's move made in a CI job's run

Where the head of the environment's channel is a `person` move whose
signature was made in a CI job's run, the core SHALL refuse the apply
naming its signer and the run, before the target is asked anything,
whatever list the signer is on
(`a-channels-line-narrows-who-asks-and-never-widens-who-signs`). One a
workflow identity signed is no member's, and SHALL be refused naming its
signer before its run is asked (`move-checks`).

#### Scenario: main's workflow signed stable's person's move

- **WHEN** `stable` names no approvers, `main` may claim a promotion and is listed by main's workflow, `chuck`, a member, may claim one, and `stable`'s head is a `person` move `main` signed in a run on `main`
- **THEN** the apply is refused naming `main` and `chuck` as who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A member's person's move told as made in a run

- **WHEN** `stable`'s head is a `person` move that `chuck`, its approver and a member, signed, and the signer seam tells it as made in a run on `main`
- **THEN** the apply is refused naming `chuck` and the run, and the target is asked nothing
