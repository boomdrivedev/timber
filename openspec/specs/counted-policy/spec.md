# counted-policy Specification

## Purpose
Defines the counted policy of a channel: the policy whose approvers
timber counts for a person's move of that channel. A change to the
channel's approvers, or to their roots, counts only once an approver that
the counted policy lists signs it. Every other part of the policy counts as
it lands
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`).

## Requirements

### Requirement: The counted policy starts at the repository's first policy

The counted policy of each channel SHALL start at the repository's first
policy. This is the oldest revision on the landed head's first-parent line
whose policy lets a member claim a promotion, as the policy seam answers
it. That policy SHALL count as it lands. Where no revision on the line
lets a member claim a promotion, the head's policy SHALL count, since no
person's move counts under it.

#### Scenario: The first policy that lists a member

- **WHEN** the branch's first policy lists `main`, a workflow, alone, a later revision lists `casey` as a member that may claim a promotion, `stable` naming no approvers, and `casey` signs a move of `stable`
- **THEN** the later revision is the first policy, `casey`'s move counts, and no signed policy is asked for

#### Scenario: A line where no policy lists a member

- **WHEN** no revision on the head's first-parent line lets a member claim a promotion, and a person's move of `stable` is asked
- **THEN** the head's policy counts, and the ask is refused because no member may sign a person's move of `stable`

### Requirement: A later policy counts as it lands where its approvers are the counted ones

A later policy SHALL count for a channel as it lands where its approvers
of the channel are the counted approvers. Two lists are the same where
they name the same teams in any order, or, both naming none, hold the
same members in any order, each with the same principal's id, root name
and pinned domain. A list of teams and one of members are never the
same. Each part of the policy other than a channel's approvers SHALL
count as it lands.

#### Scenario: A claim required as it lands

- **WHEN** `stable`'s counted approver is `casey`, and a revision lands that adds a review to the claims `stable` requires and leaves its approvers as they were
- **THEN** each check of a move of `stable` requires the review at once, and no signed policy is asked for

#### Scenario: The approvers written in another order

- **WHEN** `stable`'s counted approvers are the teams `@release` and `@ops`, and a revision lands naming `approvers = ["@ops", "@release"]`
- **THEN** that revision's policy counts for `stable` as it lands, and no change waits

#### Scenario: The members listed in another order

- **WHEN** `stable` names no approvers, its counted approvers are the members `casey` and `dana`, and a revision lands listing `dana` before `casey`, each with its listing and root as before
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

- **WHEN** `stable`'s counted approver is `casey`, a revision lands that adds `alice` to `stable`'s approvers, and `alice` signs a move of `stable`
- **THEN** the move is refused, naming `alice`, `casey` as who may sign, and the change that waits, and nothing is appended

#### Scenario: An approver added, signed by a counted approver

- **WHEN** `stable`'s counted approver is `casey`, a revision lands that adds `alice`, the drive store holds `casey`'s signed policy over that revision, and `alice` signs a move of `stable`
- **THEN** the move counts, and no change waits for `stable`

#### Scenario: An approver removed, unsigned

- **WHEN** `stable`'s counted approvers are `casey` and `dana`, a revision lands that removes `dana`, and no signed policy over it is held
- **THEN** a move of `stable` that `dana` signs counts, and each check names the change that waits

#### Scenario: A root file replaced, unsigned

- **WHEN** `casey` is `stable`'s counted approver under `acme`, a revision lands that pins another domain under `acme`, and a move of `stable` is signed by a principal of that domain
- **THEN** the move is refused under the counted domain, and nothing is appended

#### Scenario: A signed policy by a signer who is no counted approver

- **WHEN** `stable`'s counted approver is `casey`, a revision lands that adds `alice`, and the drive store holds a signed policy over it that `alice` alone signed
- **THEN** that signed policy counts for nothing, and `casey` alone may sign a move of `stable`

#### Scenario: A change of a channel that names a team

- **WHEN** `stable`'s counted approvers are the team `@release`, a revision lands naming `@ops` in its place, and `casey`, a member, signs a policy over it
- **THEN** that signed policy counts for nothing, and the change waits with no member who may sign it

### Requirement: A channel that a policy does not declare has its members as approvers

Where the policy at a revision does not declare a channel, its approvers
of that channel SHALL be each member that the policy lets claim a
promotion, as for a channel that names no approvers. So a channel declared
later with approvers of its own is a change of them.

#### Scenario: A channel declared later

- **WHEN** the counted policy declares no `edge` and lets `casey` alone among members claim a promotion, and a revision lands declaring `edge` with `approvers = ["@release"]`
- **THEN** `edge`'s counted approver is `casey`, its change waits for `casey`'s signature, and a move of `edge` that `alice` signs is refused

#### Scenario: A channel declared later with no approvers

- **WHEN** the counted policy declares no `edge` and lets `casey` claim a promotion, and a revision lands declaring `edge` with no approvers and with the members as before
- **THEN** `edge`'s approvers are the counted ones, and its policy counts as it lands

### Requirement: Signed policies count in the order the drive store holds them

Each check SHALL take the signed policies in the order the drive store recorded
them, each as of its record. A signed policy SHALL count for a channel
only where its revision is landed, comes after the revision that the first
policy and the signed policies before it leave counted on the head's line,
and is reached from the head. Its claim must name the digests of the
policy and of its roots at that revision. A signed policy that does not
count SHALL be passed over.

#### Scenario: Two changes, each signed in turn

- **WHEN** `stable`'s first approver is `casey`, revision A adds `alice` and `casey` signs it, then revision B removes `casey` and `alice` signs it, recorded in that order
- **THEN** `stable`'s counted approver is `alice` alone, and a move that `casey` signs is refused

#### Scenario: A signed policy over a revision before the counted one

- **WHEN** `stable`'s counted policy is at revision B through `casey`'s signed policy over B, and the drive store then holds `casey`'s signed policy over revision A, which B reaches
- **THEN** the signed policy over A is passed over, and `stable`'s counted policy stays at B

### Requirement: A signed policy of a branch counts for that branch's own channel alone

A signed policy recorded for another branch than the default one SHALL count for
the branch's own channel alone, and for no installation
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

#### Scenario: A bolt's change of beta's approvers

- **WHEN** `bolt/x`'s policy changes who approves a move of `beta`, and an approver's signed policy of it is recorded for `bolt/x`
- **THEN** it is refused as one that counts for no channel

### Requirement: A held signed policy counts as of its record

A signed policy that counted as the drive store held it SHALL count still where
a revision that lands after it names again the approvers it replaced. That
revision is a change of the counted approvers, which waits.

#### Scenario: A signed policy held before a later revision names the first approvers again

- **WHEN** `stable`'s first approver is `casey`, revision A adds `alice`, `casey`'s signed policy over A is held while A is the head, and revision B then lands naming `casey` alone
- **THEN** `stable`'s counted policy stays at A with `alice` and `casey`, and B's removal of `alice` waits

### Requirement: Each check names the change that waits

Where the head's approvers of a channel differ from its counted approvers,
the change SHALL wait. Each check of a person's move of that channel SHALL
count the move through the counted approvers. Each check SHALL name the
change: the head's revision, the policy's digest, each approver it adds,
removes or changes by the name the policy gives it, a team as
`@<name>`, and the counted members who may sign it, none where the
counted approvers are teams.

#### Scenario: The ask names the change

- **WHEN** `stable`'s counted approver is `casey`, the head adds `alice` with no signed policy over it, and `timber promote 0.2.0 --to stable` runs
- **THEN** the answer is the move for a member to sign, and it names the change that waits: the head, the policy's digest, `alice` added and `casey` as who may sign it

#### Scenario: No change waits

- **WHEN** the head's approvers of `stable` are its counted approvers
- **THEN** no check of a move of `stable` names a change that waits

### Requirement: A change that waits is answered with the statement to sign

A change that waits SHALL be answered with the statement that a member
signs. It is an in-toto statement of the claim kind `policy_change`. Its
subject is the digest of the policy file at the head, its revision is the
head, and its body names each root file of that policy by its name and
path, with the file's digest. Two answers at one head SHALL hold the same
statement.

#### Scenario: Asked twice at one head

- **WHEN** a change waits at the head, and its statement is asked twice with nothing landed between
- **THEN** both answers hold the same statement, byte for byte

### Requirement: A signed policy is recorded only where it would count

A signed policy that is given to be recorded SHALL be read as a claim of
the kind `policy_change` at a landed revision. Its claim must name the
digests of that revision's policy and roots. It SHALL be held through the
drive store only where, once held, it would count for at least one channel that
is in force at the landed head, or for an installation whose change waits. Otherwise it SHALL be refused, naming why,
and nothing SHALL be recorded.

#### Scenario: A counted approver's signed policy recorded

- **WHEN** `stable`'s change adding `alice` waits, and `casey`, its counted approver, signs the statement and it is recorded
- **THEN** the drive store holds the signed policy as made, and the answer names `stable` as the channel it counts for

#### Scenario: A signed policy by a signer who is no counted approver

- **WHEN** `stable`'s change adding `alice` waits, and `alice` signs the statement and it is recorded
- **THEN** it is refused, naming `alice` and, for `stable`, `casey` as who may sign, and nothing is held

#### Scenario: A signed policy over other bytes

- **WHEN** a signed policy names the head as its revision and a digest that is not that of the policy file at the head
- **THEN** it is refused, naming the revision, the digest it names and the digest of the file, and nothing is held

#### Scenario: Nothing waits

- **WHEN** no channel's change waits at the head, and a member signs a statement over the head and it is recorded
- **THEN** it is refused, saying no change waits, and nothing is held

#### Scenario: A claim of another kind

- **WHEN** a signed move of `stable` is given to be recorded as a signed policy
- **THEN** it is refused, naming the kind `promotion` and saying a signed policy is of the kind `policy_change`, and nothing is held

### Requirement: A signed policy names each installation it moves

A signed policy SHALL move an installation that stands in the counted
policy only where its signer is a counted approver of the channel that it
follows there. It SHALL move a new one only where its signer is one of the
channel that it follows in the landed policy
(`a-changed-policy-counts-once-an-approver-signs-it`). The record SHALL
answer and hold each installation that the signed policy moves.

#### Scenario: A merge that points an installation at another channel

- **WHEN** `production` follows `stable`, which `casey` approves, in the signed policy, a merge points it at `alpha`, which `alice` approves, and changes `alpha`'s approvers too, and `alice` signs the head's statement
- **THEN** her signed policy moves `alpha` and no installation, and `production`'s change waits for `casey`
- **AND** `casey`'s signed policy over the same head moves `production`

#### Scenario: A signature that moves an installation alone

- **WHEN** a merge changes nothing but the channel that `production` follows, and an approver of the channel that it leaves signs the head's statement
- **THEN** the signed policy is held, moving `production` and no channel

#### Scenario: A signature by an approver of the channel that a merge points at

- **WHEN** a merge changes nothing but the channel that `production` follows, and `alice`, who approves only the new one, signs the head's statement
- **THEN** it is refused, naming `production` and the approvers of the channel that it leaves as who may sign, and nothing is held

#### Scenario: A new installation

- **WHEN** a merge adds `preview`, following `alpha`, and `alice`, who approves `alpha`, signs the head's statement
- **THEN** her signed policy moves `preview`

### Requirement: The first signed policy fixes each installation

Until an approver signed the policy, each installation SHALL count as it
lands, and none waits. The first signed policy that counts for a channel
SHALL fix each installation as it declares it, and a change of one waits
from then on.

#### Scenario: The first signed policy

- **WHEN** no approver signed the policy, a revision lands that adds `dana` to `stable`'s approvers, `production` follows `stable`, and `casey`, who approves `stable`, signs the head's statement
- **THEN** their signed policy moves `stable` and `production`

### Requirement: A record counts a revision that counted as it landed

A signed policy given to be recorded SHALL count for no channel where a
landed revision on the head's first-parent line after its revision, up to
the head, names the counted approvers of any channel it would move. That
revision counted for the channel as it landed. The record SHALL refuse
the signed policy whole, though it would move another channel too, since
each check counts a held signed policy for every channel.

#### Scenario: A signed policy over a revision before one that counted as it landed

- **WHEN** `stable`'s first approver is `casey`, revision A adds `alice` and `casey` signs its statement, revision B then lands removing `alice`, so B counts as it lands, and `casey`'s signed policy over A is recorded
- **THEN** it is refused, saying no change waits, nothing is held, `stable`'s counted policy stays at B, and a move of `stable` that `alice` signs is refused

#### Scenario: A signed policy over a revision before one that counted as it landed, while a later change waits

- **WHEN** `stable`'s first approver is `casey`, revision A adds `alice` and `casey` signs its statement, revision B removes `alice`, revision C adds `dana`, and `casey`'s signed policy over A is recorded with C as the head
- **THEN** it is refused, naming `stable` with `casey` as who may sign, nothing is held, and `stable`'s counted approver stays `casey`

#### Scenario: A signed policy over a revision before one that counted as it landed for one channel of two

- **WHEN** `stable`'s and `edge`'s first approver is `casey`, revision A adds `alice` to `stable` and `dana` to `edge` and `casey` signs its statement, revision B then lands removing `alice` from `stable` and keeping `dana` on `edge`, so B counts for `stable` as it lands, and `casey`'s signed policy over A is recorded with B as the head
- **THEN** it is refused, naming `edge` with `casey` as who may sign, nothing is held, `stable`'s counted policy stays at B with `casey` alone, and a move of `stable` that `alice` signs is refused; once `casey`'s signed policy over B is recorded, it is held naming `edge` alone, and `stable`'s counted policy stays at B with `casey` alone

#### Scenario: A signed policy over a revision before another change

- **WHEN** `stable`'s first approver is `casey`, revision A adds `alice`, revision B adds `dana`, and `casey`'s signed policy over A is recorded with B as the head
- **THEN** it is held, naming `stable`, the counted policy of `stable` is at A with `alice` and `casey`, and B's change waits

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

### Requirement: A signed policy whose key was revoked first counts for nothing

Each check SHALL pass over a held signed policy whose act counts for
nothing (`act-standing`), and SHALL count one that counts for good or on
its host. So a policy that a revoked key signed leaves the approvers as
the policy before it left them.

#### Scenario: Revoked before its head

- **WHEN** `casey`'s signed policy adding `alice` is held, and the ledger takes the revocation of `casey`'s key before a head that holds it
- **THEN** `alice` is no counted approver, a move `alice` signs is refused naming the change that waits, and the change waits again

#### Scenario: Revoked after its head

- **WHEN** the ledger takes a head that holds `casey`'s signed policy, and then the revocation of `casey`'s key
- **THEN** `alice` stays a counted approver

### Requirement: A signed policy by a revoked key is not recorded

A signed policy given to be recorded SHALL be refused where its key was
revoked under the ledger's last head taken, naming the signer, the key's
fingerprint and the revocation's entry, and nothing SHALL be held.

#### Scenario: A revoked key's statement

- **WHEN** `casey`'s key was revoked at entry 35, and a policy signed with it is given to `timber policy --signed`
- **THEN** it is refused naming `casey`, the fingerprint and entry 35, and nothing is held

### Requirement: A move settles the signed policies it rests on

A person's move SHALL count for good only through counted approvers whose
signed policies count for good too. A check SHALL work out both from one
read of the ledger, so no move counts for good through a policy that
waits.

#### Scenario: A policy and a move under one head

- **WHEN** `casey`'s signed policy adding `alice` is event 40, `alice`'s move is event 41, and the first head of the store in the ledger is at size 41
- **THEN** the policy and the move count for good together
