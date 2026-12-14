## REMOVED Requirements

### Requirement: A refused policy's move is recorded

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

## MODIFIED Requirements

### Requirement: A following channel moves through the promotion chain first

The policy's move SHALL sign a promotion claim about the index naming
the channel, the versions it moves from and to, its asker's kind and
cause, the policy and claims that satisfied it, when, and its
predecessor; append it after the chain's head through the drive store;
attach it to the index; and only then move the channel's name in the
store (33, 39, 105, core.6, core.15). A refused append or a fork SHALL
be reported, and nothing retried (35, core.34).

#### Scenario: The ledger holds the move before the name

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** the promotion is held at the head of `beta`'s chain, naming the previous head as its predecessor, before the store is asked to move the name `beta`, and the promotion is attached to the index

#### Scenario: A predecessor that is no longer the head

- **WHEN** another promotion of `beta` is appended between the policy's move's read of the chain and its append
- **THEN** the answer for `beta` is refused naming the claim at the head, the store's name `beta` is not moved, and nothing is retried

### Requirement: A refusal of the policy's whole move is recorded

A refusal that `timber follow` answers for its whole act, the branch's
head or the version's tag revision not landed, or several components
and none named, SHALL be recorded through the drive store as one refusal of
the act `promote`, naming the branch, its head and the version where
the act names one, and no channel. A name that names nothing SHALL
record none.

#### Scenario: A version whose revision did not land

- **WHEN** `timber follow 0.2.0` is run where the revision `0.2.0`'s tag names did not land on the branch
- **THEN** the answer is refused naming the branch and the revision, nothing is signed or appended, and the drive store records one refusal of the act `promote` naming `0.2.0` and no channel

#### Scenario: Several components and none named

- **WHEN** `timber follow 0.2.0` is run with no `--component` in a repository that declares `lib` and `web`
- **THEN** the answer is refused naming both, and the drive store records one refusal of the act `promote` naming `0.2.0` and no component or channel

## ADDED Requirements

### Requirement: A policy's move that is refused is recorded

A channel's move that `timber follow` answers refused SHALL be recorded
through the drive store as a refusal of the act `promote`, naming the
channel, its component, the version, the revision of the policy, the
refusing source and its words verbatim. A channel held, already there,
or answered unreadable SHALL record none. A drive store that cannot record a
refusal SHALL leave the answer as it is, with the drive store's words beside
it.

#### Scenario: beta refused for a review

- **WHEN** `timber follow 0.2.0` is refused for `beta` naming a review `0.2.0` lacks
- **THEN** the drive store records one refusal of the act `promote` naming `beta`, its component, `0.2.0` and the review's words, and records no refusal of the act `accept`

#### Scenario: A refusal the drive store cannot record

- **WHEN** `timber follow 0.2.0` is refused for `beta` naming a review, and the drive store's record is faulted unreadable with the words `disk full`
- **THEN** the answer for `beta` is its refusal naming the review, with `disk full` beside it
