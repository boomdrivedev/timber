# Spec Delta

## ADDED Requirements

### Requirement: A person's move asked and recorded over the fakes

The ledger's group SHALL hold over the fakes a person's move asked,
which signs, appends and attaches nothing, then signed by a member the
fake signer scripts and recorded, the envelope appended as made before
the store is written (33, 39, 101); and a signed move whose predecessor
is no longer the head, refused naming the head with nothing appended
(35, 105). Each scenario SHALL cite the clauses it exercises.

#### Scenario: Asked, signed and recorded

- **WHEN** a move of `stable` is asked over the fakes, the fake signer signs the answered move as `chuck`, scripted as a member, and the signed move is recorded
- **THEN** the ask asked the ledger and the store to write nothing; the record's append comes before every store write, and the chain's head is the envelope `chuck` signed, unchanged

#### Scenario: Recorded after another move

- **WHEN** two moves of `stable` are asked from one head, each signed by a member, and both are recorded in turn
- **THEN** the first moves `stable`, and the second is refused naming the first as the head, with nothing appended

### Requirement: A person's move signed by no member over the fakes

The ledger's and apply's groups SHALL hold over the fakes a person's
move signed by an identity the fake signer tells as no member, refused
at its record and at an apply of an environment on its channel, naming
the signer, with nothing appended and the target asked nothing (9, 32,
`only-the-gate-accepts-or-promotes`).

#### Scenario: A key's person's move recorded

- **WHEN** a move of `stable` is asked over the fakes, signed by `desk`, an approver the fake signer tells as no member, and recorded
- **THEN** the record is refused naming `desk`, saying a person's move is signed by a member, and the ledger is asked to append nothing

#### Scenario: A key's person's move at an apply

- **WHEN** the fake ledger answers `stable`'s chain with a person's move `desk` signed at its head, and an environment on `stable` is applied
- **THEN** the apply is refused naming `desk`, and the fake target is asked nothing

### Requirement: The signer group tells a signature under a root as it stood

The signer group SHALL hold a scenario of a signature told under a root
after the root's authority that issued its certificate has ended, beside
a newer one, which counts as made, not expired, since it was made while
that authority stood (143). A rig whose profile verifies under no root
SHALL report it not applicable, with its reason.

#### Scenario: A root that rotated

- **WHEN** the passkey profile's rig signs a claim as a member, its root then ends the issuing authority and names a newer one, and the claim is verified
- **THEN** verify names the member's signer, not expired

#### Scenario: A host key's rig

- **WHEN** the host key's rig runs the signer group
- **THEN** the scenario of a root that rotated is reported not applicable, saying a host key verifies under no root

## MODIFIED Requirements

### Requirement: Promotion over the fakes

The ledger's group SHALL hold the core's promotion over the fakes: S6 as
far as the ledger goes, a person's move of `stable` signed by a member
the policy names as its approver to a version carrying the claims each
version requires and a rebuild by a second signer the policy for
`stable` requires, the move in the ledger before the store, the claim
attached to the index and `stable`'s name at it (33, 39, 101); S7 (35,
105); and S8 (34, 38). Each scenario SHALL cite the clauses it exercises.

#### Scenario: S6 over the fakes

- **WHEN** `chuck`, a member and the one approver the policy for `stable` names, signs a move of `stable` to a version whose index carries every claim each version requires and a second signer's rebuild claim the policy for `stable` requires, and the move is recorded
- **THEN** the ledger's append comes before every store write, the promotion claim is the one `chuck` signed, names its asker's kind `person`, no cause and no one who asked, and is attached to the index, and `stable`'s name resolves to it

#### Scenario: S7 over the fakes

- **WHEN** a promotion names `stable` at a version it has left
- **THEN** it is refused naming the version `stable` is at, and the ledger and the store are asked to write nothing

#### Scenario: S8 over the fakes

- **WHEN** `stable` is moved back to the version before
- **THEN** the ledger holds both moves, and the newer version's index and claims are still read by digest

#### Scenario: The register after this unit

- **WHEN** the coverage check runs
- **THEN** 32, 33, 37, 38, 39, 101 and 106 are cited and in no register entry, 41 and 97 are pending with the first target, and 125 is pending with `the-policy-seam-lists-the-channels`

### Requirement: Who may promote a given channel, over the fakes

The ledger's group SHALL hold a person's move of a given channel that
names no approvers counted only where its signer is a member the policy
lets claim a promotion, refusing any other signer (32, 9), and a
person's move signed by a member the channel's approvers do not name
refused (32, 33). Each scenario SHALL cite the clauses it exercises.

#### Scenario: A host that is not the promoter

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, and `ci` claim its promotion, and a move of `stable` the host's key signed as `desk`, which the fake signer tells as no member, is recorded
- **THEN** the record is refused naming `desk`, with nothing appended

#### Scenario: A member that may not claim a promotion

- **WHEN** the policy for `stable` names no approvers and lets `chuck`, a member, alone claim its promotion, and `dana`, a member the fake signer tells, signs a move of `stable` to a version `beta` held, which is recorded
- **THEN** the record is refused naming `dana` and `chuck`, with nothing appended

### Requirement: A move's run and the version's build record over the fakes

The checks' group SHALL hold over the fakes, below its marker, a `ci`
move counted only where it was made in a run on the governed branch and
each artifact carries a promoter's provenance made in such a run at the
version's revision, a `person` move made in a run refused, and a move
told before it is appended, nothing appended for one refused (9, 13,
32, `a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A policy's move by a key, or on another branch

- **WHEN** the fake signer scripts `ci` as signing in no run, and a `ci` head of `beta` it signed is checked, then scripts it as signing in a run on `dev` and a second head is checked
- **THEN** each is refused naming `ci`, the governed branch and where the move was made, and nothing is applied

#### Scenario: A version built elsewhere

- **WHEN** `ci` signs in a run on the governed branch, and a version whose notes carry provenance from `box`, a key, is moved by `timber follow`, then a version whose provenance `ci` made at another revision
- **THEN** each move is refused naming the first artifact wanting and why, and nothing is signed or appended

#### Scenario: A person's move by main's CI job

- **WHEN** `stable` names no approvers, `ci` and `chuck`, a member, may claim a promotion, `ci` signs in a run on the governed branch, and a `person` head of `stable` signed by `ci` is checked
- **THEN** it is refused naming `ci` and `chuck` as who may sign a person's move of `stable`

#### Scenario: A member's person's move made in a run

- **WHEN** the fake signer scripts `chuck`, `stable`'s approver, as a member signing in a run on the governed branch, and a `person` head of `stable` signed by `chuck` is checked
- **THEN** it is refused naming `chuck` and the run

#### Scenario: Told before it is appended

- **WHEN** a host signing as `ci` runs `timber follow`, and the fake signer tells the move's own signature as made in a run on `dev`
- **THEN** `beta` is refused once the move is signed, the fake keeper records no append and a refusal of the act `promote`, and the store's name `beta` is not moved

### Requirement: The register after the workflow identity

142 SHALL be cited by the signer's group and SHALL leave the register in
the commit that adds its scenario. 143 SHALL be cited by the signer
group's scenario of a root that rotated, which the passkey profile's rig
plays, and SHALL leave the register in the commit that adds it (rule
core.33).

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 142 and 143 are cited by the signer's group and neither is in the register, and the check passes
