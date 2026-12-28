## RENAMED Requirements

- FROM: `### Requirement: Signed policies count in the order the keeper holds them`
- TO: `### Requirement: Signed policies count in the order the drive store holds them`

- FROM: `### Requirement: A check reads the signed policies from the keeper's source`
- TO: `### Requirement: A check reads the signed policies from the drive store's source`

## MODIFIED Requirements

### Requirement: A change of a channel's approvers counts once a counted approver signs it

A later policy whose approvers of a channel differ from the counted
approvers SHALL count for that channel only once the drive store holds a signed
policy over it. A member among the counted approvers must have signed it,
and the signer seam must tell it under the counted policy's roots. Each of
these is such a change: an approver added, an approver removed, an
approver listed by another member, and a root file of an approver changed.

#### Scenario: An approver added, unsigned

- **WHEN** `stable`'s counted approver is `chuck`, a revision lands that adds `alice` to `stable`'s approvers, and `alice` signs a move of `stable`
- **THEN** the move is refused, naming `alice`, `chuck` as who may sign, and the change that waits, and nothing is appended

#### Scenario: An approver added, signed by a counted approver

- **WHEN** `stable`'s counted approver is `chuck`, a revision lands that adds `alice`, the drive store holds `chuck`'s signed policy over that revision, and `alice` signs a move of `stable`
- **THEN** the move counts, and no change waits for `stable`

#### Scenario: An approver removed, unsigned

- **WHEN** `stable`'s counted approvers are `chuck` and `dana`, a revision lands that removes `dana`, and no signed policy over it is held
- **THEN** a move of `stable` that `dana` signs counts, and each check names the change that waits

#### Scenario: A root file replaced, unsigned

- **WHEN** `chuck` is `stable`'s counted approver under `acme`, a revision lands that replaces the file of `acme` with one that names another authority, and a move of `stable` is signed under that authority
- **THEN** the move is refused under the counted root, and nothing is appended

#### Scenario: A signed policy by a signer who is no counted approver

- **WHEN** `stable`'s counted approver is `chuck`, a revision lands that adds `alice`, and the drive store holds a signed policy over it that `alice` alone signed
- **THEN** that signed policy counts for nothing, and `chuck` alone may sign a move of `stable`

### Requirement: Signed policies count in the order the drive store holds them

Each check SHALL take the signed policies in the order the drive store recorded
them, each as of its record. A signed policy SHALL count for a channel
only where its revision is landed, comes after the revision that the first
policy and the signed policies before it leave counted on the head's line,
and is reached from the head. Its claim must name the digests of the
policy and of its roots at that revision. A signed policy that does not
count SHALL be passed over.

#### Scenario: Two changes, each signed in turn

- **WHEN** `stable`'s first approver is `chuck`, revision A adds `alice` and `chuck` signs it, then revision B removes `chuck` and `alice` signs it, recorded in that order
- **THEN** `stable`'s counted approver is `alice` alone, and a move that `chuck` signs is refused

#### Scenario: A signed policy over a revision before the counted one

- **WHEN** `stable`'s counted policy is at revision B through `chuck`'s signed policy over B, and the drive store then holds `chuck`'s signed policy over revision A, which B reaches
- **THEN** the signed policy over A is passed over, and `stable`'s counted policy stays at B

### Requirement: A held signed policy counts as of its record

A signed policy that counted as the drive store held it SHALL count still where
a revision that lands after it names again the approvers it replaced. That
revision is a change of the counted approvers, which waits.

#### Scenario: A signed policy held before a later revision names the first approvers again

- **WHEN** `stable`'s first approver is `chuck`, revision A adds `alice`, `chuck`'s signed policy over A is held while A is the head, and revision B then lands naming `chuck` alone
- **THEN** `stable`'s counted policy stays at A with `alice` and `chuck`, and B's removal of `alice` waits

### Requirement: A signed policy is recorded only where it would count

A signed policy that is given to be recorded SHALL be read as a claim of
the kind `policy_change` at a landed revision. Its claim must name the
digests of that revision's policy and roots. It SHALL be held through the
drive store only where, once held, it would count for at least one channel that
is in force at the landed head. Otherwise it SHALL be refused, naming why,
and nothing SHALL be recorded.

#### Scenario: A counted approver's signed policy recorded

- **WHEN** `stable`'s change adding `alice` waits, and `chuck`, its counted approver, signs the statement and it is recorded
- **THEN** the drive store holds the signed policy as made, and the answer names `stable` as the channel it counts for

#### Scenario: A signed policy by a signer who is no counted approver

- **WHEN** `stable`'s change adding `alice` waits, and `alice` signs the statement and it is recorded
- **THEN** it is refused, naming `alice` and, for `stable`, `chuck` as who may sign, and nothing is held

#### Scenario: A signed policy over other bytes

- **WHEN** a signed policy names the head as its revision and a digest that is not that of the policy file at the head
- **THEN** it is refused, naming the revision, the digest it names and the digest of the file, and nothing is held

#### Scenario: Nothing waits

- **WHEN** no channel's change waits at the head, and a member signs a statement over the head and it is recorded
- **THEN** it is refused, saying no change waits, and nothing is held

#### Scenario: A claim of another kind

- **WHEN** a signed move of `stable` is given to be recorded as a signed policy
- **THEN** it is refused, naming the kind `promotion` and saying a signed policy is of the kind `policy_change`, and nothing is held

### Requirement: A check reads the signed policies from the drive store's source

Each act that counts a person's move SHALL read the signed policies from
the drive store. Where the drive store answers them as last read, the act SHALL be
unreadable, naming the signed policies and the drive store's words, as it is
for a chain read as last read. No act SHALL call a service to read them.

#### Scenario: Signed policies read as last read at an apply

- **WHEN** the drive store's source cannot be reached and it answers the signed policies as last read, and an installation on `stable` is applied
- **THEN** the apply is unreadable, naming the signed policies and the drive store's words, and the target is asked nothing

### Requirement: A refused record of a signed policy is recorded

A refused record of a signed policy SHALL be recorded through the drive store
as a refusal of the act `policy`, naming the branch, and the revision that
the signed policy names where it was read.

#### Scenario: A refusal recorded

- **WHEN** a signed policy by a signer who is no counted approver is refused
- **THEN** the drive store holds a refusal of the act `policy` naming the branch and the revision, with the refusal's words
