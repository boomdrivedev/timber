# Spec Delta

## ADDED Requirements

### Requirement: Apply runs a person's move only once it counts for good

Where the head of the installation's channel is a person's move, apply
SHALL hand its target the version only once the move counts for good, and
SHALL otherwise refuse naming the move and why, before the target is
asked anything, and record the refusal
(`a-release-moves-only-on-a-yes-that-counts-for-good`).

#### Scenario: Applied once the head is in the ledger

- **WHEN** `stable`'s head is `chuck`'s move, an apply was refused while it waited, a head that holds it then enters the ledger, and the installation is applied again
- **THEN** the target is handed the head's version, and the answer names the ledger's entry

#### Scenario: Refused while it waits

- **WHEN** the same apply runs before that head is in the ledger
- **THEN** it is refused naming the move and the store's head it waits for, the target is asked nothing, and the drive store holds the refusal

## MODIFIED Requirements

### Requirement: Apply verifies a person's head under the root at the landed head

Where the head of the installation's channel is a person's move, the core
SHALL tell its signature through the members who may sign a person's move
of the channel, each under the domain that their root pins, before the
target is asked anything, and SHALL refuse the apply where it is no
member's, naming the signer (143,
`a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied

- **WHEN** the head of `stable`'s chain is a move `chuck` signed with a key of `acme`'s domain, which counts for good, and the landed head's policy lists `chuck` under `acme` as a member that may claim a promotion, `stable` naming no approvers
- **THEN** the target is handed the head's version

#### Scenario: A root that no longer names the authority

- **WHEN** the ledger of the domain that `acme` pins never held the key of `chuck`'s move at the head of `stable`
- **THEN** the apply is refused naming the key's fingerprint and who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A person's move by a key at the head

- **WHEN** the head of `stable`'s chain is a person's move a host key signed before this change
- **THEN** the apply is refused naming its signer, saying a person's move is signed by a member, and the target is asked nothing

### Requirement: Apply's answer names who moved the channel

Apply's answer SHALL name the head's asker's kind, the signer the signer
seam told its signature by and, for a person's move, the member that
signer is, in the one form every surface renders
(`a-reconciler-verifies-before-every-apply`).

#### Scenario: A member's move applied names who asked

- **WHEN** the head of `stable`'s chain is a person's move that `chuck`, listed as the member `sha256:7c2f…` under `acme`, signed and which counts for good, and the apply hands the target its version
- **THEN** the answer names `person` as the head's asker's kind, `chuck` as its signer and `sha256:7c2f…` as its member, in its text and its JSON

#### Scenario: The policy's move applied names its signer

- **WHEN** the head of `beta`'s chain is the policy's move `main` signed, and the apply hands the target its version
- **THEN** the answer names `ci` as the head's asker's kind and `main` as its signer, and no member
