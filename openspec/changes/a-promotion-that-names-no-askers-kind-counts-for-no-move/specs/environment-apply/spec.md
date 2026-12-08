## MODIFIED Requirements

### Requirement: Apply checks the head's signer for its kind

Before the target is asked anything, the core SHALL check the head's
signer against those the channel's policy names for its kind of move
(`move-checks`, `a-channel-move-is-signed-by-whoever-makes-it`): the
promoters for the policy's move, whose cause fits how the channel
moves; for a person's move the approvers, or with none named the
signers `[signers]` lets claim a promotion. Any other SHALL refuse the
apply naming the signer and who may sign; a head naming no kind, naming
the head.

#### Scenario: A policy's move by no promoter

- **WHEN** `[signers]` lets `main` alone claim a promotion, and the head of `beta`'s chain is a policy's move signed by `laptop`
- **THEN** the apply is refused naming `laptop` and `main`, and the target is asked nothing

#### Scenario: A person's move by no approver

- **WHEN** `stable` names `ops` as its one approver, and the head of its chain is a person's move signed by `main`, one of its promoters
- **THEN** the apply is refused naming `main` and `ops`, and the target is asked nothing

#### Scenario: A policy's move whose cause does not fit

- **WHEN** `beta` follows each publish, and the head of its chain is a policy's move signed by one of its promoters whose cause is reports
- **THEN** the apply is refused naming the cause and how `beta` moves, and the target is asked nothing

#### Scenario: A move made before the asker's kind

- **WHEN** the head of `stable`'s chain names no asker's kind and is signed by `gate`, which `[signers]` still lets claim a promotion, and every claim the policy requires is held
- **THEN** the apply is refused naming the head's claim, `gate` and that it names no asker's kind, the target is asked nothing, and the keeper records one refusal of the act `apply` naming the environment and the version
