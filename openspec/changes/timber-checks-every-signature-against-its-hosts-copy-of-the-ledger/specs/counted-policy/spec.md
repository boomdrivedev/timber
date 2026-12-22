# Spec Delta

## ADDED Requirements

### Requirement: A signed policy whose key was revoked first counts for nothing

Each check SHALL pass over a held signed policy whose act counts for
nothing (`act-standing`), and SHALL count one that counts for good or on
its host. So a policy that a revoked key signed leaves the approvers as
the policy before it left them.

#### Scenario: Revoked before its head

- **WHEN** `chuck`'s signed policy adding `alice` is held, and the ledger takes the revocation of `chuck`'s key before a head that holds it
- **THEN** `alice` is no counted approver, a move `alice` signs is refused naming the change that waits, and the change waits again

#### Scenario: Revoked after its head

- **WHEN** the ledger takes a head that holds `chuck`'s signed policy, and then the revocation of `chuck`'s key
- **THEN** `alice` stays a counted approver

### Requirement: A signed policy by a revoked key is not recorded

A signed policy given to be recorded SHALL be refused where its key was
revoked under the ledger's last head taken, naming the signer, the key's
fingerprint and the revocation's entry, and nothing SHALL be held.

#### Scenario: A revoked key's statement

- **WHEN** `chuck`'s key was revoked at entry 35, and a policy signed with it is given to `timber policy --signed`
- **THEN** it is refused naming `chuck`, the fingerprint and entry 35, and nothing is held

### Requirement: A move settles the signed policies it rests on

A person's move SHALL count for good only through counted approvers whose
signed policies count for good too. A check SHALL work out both from one
read of the ledger, so no move counts for good through a policy that
waits.

#### Scenario: A policy and a move under one head

- **WHEN** `chuck`'s signed policy adding `alice` is event 40, `alice`'s move is event 41, and the first head of the store in the ledger is at size 41
- **THEN** the policy and the move count for good together

## MODIFIED Requirements

### Requirement: A later policy counts as it lands where its approvers are the counted ones

A later policy SHALL count for a channel as it lands where its approvers
of the channel are the counted approvers. Two lists are the same where
they name the same teams in any order, or, both naming none, hold the
same members in any order, each with the same principal's id, root name
and pinned domain. A list of teams and one of members are never the
same. Each part of the policy other than a channel's approvers SHALL
count as it lands.

#### Scenario: A claim required as it lands

- **WHEN** `stable`'s counted approver is `chuck`, and a revision lands that adds a review to the claims `stable` requires and leaves its approvers as they were
- **THEN** each check of a move of `stable` requires the review at once, and no signed policy is asked for

#### Scenario: The approvers written in another order

- **WHEN** `stable`'s counted approvers are the teams `@release` and `@ops`, and a revision lands naming `approvers = ["@ops", "@release"]`
- **THEN** that revision's policy counts for `stable` as it lands, and no change waits

#### Scenario: The members listed in another order

- **WHEN** `stable` names no approvers, its counted approvers are the members `chuck` and `dana`, and a revision lands listing `dana` before `chuck`, each with its listing and root as before
- **THEN** that revision's policy counts for `stable` as it lands, and no change waits

### Requirement: A change of a channel's approvers counts once a counted approver signs it

A later policy whose approvers of a channel differ from the counted
approvers SHALL count for that channel only once the drive store holds a
signed policy over it, signed by a counted approver under the domain that
the counted policy pins. Such a change is an approver added, removed or
listed by another principal, or a root that pins another domain. No
signed policy counts for counted teams
(`a-gate-counts-an-approval-only-from-its-teams`).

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

- **WHEN** `chuck` is `stable`'s counted approver under `acme`, a revision lands that pins another domain under `acme`, and a move of `stable` is signed by a principal of that domain
- **THEN** the move is refused under the counted domain, and nothing is appended

#### Scenario: A signed policy by a signer who is no counted approver

- **WHEN** `stable`'s counted approver is `chuck`, a revision lands that adds `alice`, and the drive store holds a signed policy over it that `alice` alone signed
- **THEN** that signed policy counts for nothing, and `chuck` alone may sign a move of `stable`

#### Scenario: A change of a channel that names a team

- **WHEN** `stable`'s counted approvers are the team `@release`, a revision lands naming `@ops` in its place, and `chuck`, a member, signs a policy over it
- **THEN** that signed policy counts for nothing, and the change waits with no member who may sign it
