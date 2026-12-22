## MODIFIED Requirements

### Requirement: Apply checks the head's signer for its kind

Before the target is asked anything, the core SHALL check the head's
signer against those the channel's policy names for its kind of move
(`move-checks`, `a-channel-move-is-signed-by-whoever-makes-it`): the
promoters for the policy's move, whose cause fits how the channel
moves; for a person's move the members the policy lets claim a
promotion, none where the channel names teams. Any other SHALL refuse
the apply naming the signer and who may sign; a head naming no kind,
naming the head.

#### Scenario: A policy's move by no promoter

- **WHEN** `[signers]` lets `main` alone claim a promotion, and the head of `beta`'s chain is a policy's move signed by `laptop`
- **THEN** the apply is refused naming `laptop` and `main`, and the target is asked nothing

#### Scenario: A person's move by no approver

- **WHEN** `stable` names no approvers and lets `chuck` alone among members sign a person's move of it, and the head of its chain is a person's move that `dana`, another member under `acme`, signed
- **THEN** the apply is refused naming `dana` and `chuck`, and the target is asked nothing

#### Scenario: A policy's move whose cause does not fit

- **WHEN** `beta` follows each publish, and the head of its chain is a policy's move signed by one of its promoters whose cause is reports
- **THEN** the apply is refused naming the cause and how `beta` moves, and the target is asked nothing

#### Scenario: A move made before the asker's kind

- **WHEN** the head of `stable`'s chain names no asker's kind and is signed by `gate`, which `[signers]` still lets claim a promotion, and every claim the policy requires is held
- **THEN** the apply is refused naming the head's claim, `gate` and that it names no asker's kind, the target is asked nothing, and the drive store records one refusal of the act `apply` naming the installation and the version

### Requirement: Apply verifies a person's head under the root at the landed head

Where the head of the installation's channel is a person's move, the
core SHALL tell its signature through the members who may sign a
person's move of the channel as the policy at the governed branch's
landed head names them, each under the root that revision holds, before
the target is asked
anything, and SHALL refuse the apply where it is no member's, naming
the signer (143, `a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied

- **WHEN** the head of `stable`'s chain is a move `chuck` signed under `acme`, and the landed head's policy lists `chuck` under `acme` as a member that may claim a promotion, `stable` naming no approvers
- **THEN** the target is handed the head's version

#### Scenario: A root that no longer names the authority

- **WHEN** the landed head's `acme` root names none of the authorities that issued the certificate of `chuck`'s move at the head of `stable`
- **THEN** the apply is refused naming `chuck` and who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A person's move by a key at the head

- **WHEN** the head of `stable`'s chain is a person's move a host key signed before this change
- **THEN** the apply is refused naming its signer, saying a person's move is signed by a member, and the target is asked nothing
