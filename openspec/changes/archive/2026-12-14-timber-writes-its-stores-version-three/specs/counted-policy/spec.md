## MODIFIED Requirements

### Requirement: The counted policy starts at the repository's first policy

The counted policy of each channel SHALL start at the repository's first
policy. This is the oldest revision on the landed head's first-parent line
whose policy lets a member claim a promotion, as the policy seam answers
it. That policy SHALL count as it lands. Where no revision on the line
lets a member claim a promotion, the head's policy SHALL count, since no
person's move counts under it.

#### Scenario: The first policy that lists a member

- **WHEN** the branch's first policy lists `main`, a workflow, alone, a later revision lists `chuck` as a member that may claim a promotion, `stable` naming no approvers, and `chuck` signs a move of `stable`
- **THEN** the later revision is the first policy, `chuck`'s move counts, and no signed policy is asked for

#### Scenario: A line where no policy lists a member

- **WHEN** no revision on the head's first-parent line lets a member claim a promotion, and a person's move of `stable` is asked
- **THEN** the head's policy counts, and the ask is refused because no member may sign a person's move of `stable`

### Requirement: A later policy counts as it lands where its approvers are the counted ones

A later policy SHALL count for a channel as it lands where its approvers
of the channel are the counted approvers. Two lists are the same where
they name the same teams in any order, or, both naming none, hold the
same members in any order, each with the same listing, root name and
digest of its root's file. A list of teams and one of members are never
the same. Each part of the policy other than a channel's approvers SHALL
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
signed policy over it, signed by a member among the counted approvers
and told under the counted policy's roots. Such a change is an approver
added or removed, one listed by another member, or an approver's root
file changed. Counted teams count no member, so no signed policy counts
for them (`a-gate-counts-an-approval-only-from-its-teams`).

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

#### Scenario: A change of a channel that names a team

- **WHEN** `stable`'s counted approvers are the team `@release`, a revision lands naming `@ops` in its place, and `chuck`, a member, signs a policy over it
- **THEN** that signed policy counts for nothing, and the change waits with no member who may sign it

### Requirement: A channel that a policy does not declare has its members as approvers

Where the policy at a revision does not declare a channel, its approvers
of that channel SHALL be each member that the policy lets claim a
promotion, as for a channel that names no approvers. So a channel declared
later with approvers of its own is a change of them.

#### Scenario: A channel declared later

- **WHEN** the counted policy declares no `edge` and lets `chuck` alone among members claim a promotion, and a revision lands declaring `edge` with `approvers = ["@release"]`
- **THEN** `edge`'s counted approver is `chuck`, its change waits for `chuck`'s signature, and a move of `edge` that `alice` signs is refused

#### Scenario: A channel declared later with no approvers

- **WHEN** the counted policy declares no `edge` and lets `chuck` claim a promotion, and a revision lands declaring `edge` with no approvers and with the members as before
- **THEN** `edge`'s approvers are the counted ones, and its policy counts as it lands

### Requirement: Each check names the change that waits

Where the head's approvers of a channel differ from its counted approvers,
the change SHALL wait. Each check of a person's move of that channel SHALL
count the move through the counted approvers. Each check SHALL name the
change: the head's revision, the policy's digest, each approver it adds,
removes or changes by the name the policy gives it, a team as
`@<name>`, and the counted members who may sign it, none where the
counted approvers are teams.

#### Scenario: The ask names the change

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and `timber promote 0.2.0 --to stable` runs
- **THEN** the answer is the move for a member to sign, and it names the change that waits: the head, the policy's digest, `alice` added and `chuck` as who may sign it

#### Scenario: No change waits

- **WHEN** the head's approvers of `stable` are its counted approvers
- **THEN** no check of a move of `stable` names a change that waits
