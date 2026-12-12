## ADDED Requirements

### Requirement: The keeper's group holds signed policies

The keeper's group SHALL hold a keeper to its signed policies. A signed
policy recorded SHALL be answered held and read back with its envelope
byte for byte. One given twice SHALL be held once. Two SHALL be answered
in the order recorded. Once the keeper cannot reach its source, they SHALL
be answered as last read. Each scenario SHALL cite the clauses it
exercises (60, 61, 63).

#### Scenario: A signed policy recorded twice

- **WHEN** a signed policy is recorded, then recorded again, and the signed policies are asked
- **THEN** one signed policy is answered, with its revision, its policy digest and its envelope byte for byte

#### Scenario: Two signed policies in order

- **WHEN** signed policies over revisions A and B are recorded in that order
- **THEN** the signed policies answer A, then B

#### Scenario: Signed policies as last read

- **WHEN** a signed policy is recorded and read back, and the keeper is made unreachable
- **THEN** the signed policies answer it as last read, saying when

### Requirement: The counted policy over the fakes

The ledger's and apply's groups SHALL hold over the fakes a change of
`stable`'s approvers that waits. A move that `chuck`, its counted
approver, signs SHALL count, and the answer SHALL name the change. A move
that `alice`, an approver at the head alone, signs SHALL be refused. Once
`chuck`'s signed policy is recorded, `alice`'s move SHALL count. Each
scenario SHALL cite the clauses it exercises (9, 143,
`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

#### Scenario: A change that waits at an apply

- **WHEN** the fake policy sets `chuck` as `stable`'s approver at the first policy and adds `alice` at the head, the fake keeper holds no signed policy, and an installation on `stable` whose head `alice` signed is applied
- **THEN** the apply is refused naming `alice`, `chuck` and the head's revision, and the fake target is asked nothing

#### Scenario: A counted approver's move while a change waits

- **WHEN** the same change waits, and a move of `stable` that `chuck` signed is asked and recorded
- **THEN** `stable` moves, and both the ask's answer and the record's answer name the change that waits

#### Scenario: The change signed, then the move recorded

- **WHEN** `chuck` signs the statement of the change that waits, the signed policy is recorded, and a move of `stable` that `alice` signed is recorded
- **THEN** the keeper holds the signed policy, `stable` moves to the move `alice` signed, and no change waits

#### Scenario: A signed policy by an approver of the head alone

- **WHEN** `alice` signs the statement of the change that waits, and the signed policy is recorded
- **THEN** it is refused naming `alice` and `chuck`, the fake keeper holds no signed policy, and it holds a refusal of the act `policy`

### Requirement: The policy group holds the digests and the first policy

The policy group SHALL hold a policy profile to what a signature of the
policy is over at a revision: the policy's digest, each root with its path
and digest, and the members that may claim a promotion. It SHALL also hold
the profile to the first policy reached from a revision. The group SHALL
run over the fake policy and over the policy file. Each scenario SHALL
cite the clauses it exercises (65, 143).

#### Scenario: What a signature is over

- **WHEN** a rig's policy at a revision names the root `acme` and lists `desk` as a member that may claim a promotion
- **THEN** the profile answers the digest of the policy, `acme` with its path and the digest of its file, and `desk` among the members

#### Scenario: The first policy

- **WHEN** a rig's line holds a first revision that lists no member and a second that lists `desk` as a member that may claim a promotion
- **THEN** the profile answers the second revision as the first policy reached from the head
