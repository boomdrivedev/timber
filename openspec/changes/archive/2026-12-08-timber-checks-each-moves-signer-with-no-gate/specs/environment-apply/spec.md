## ADDED Requirements

### Requirement: Apply checks the head's signer for its kind

Before the target is asked anything, the core SHALL check the head's
signer against those the channel's policy names for its kind of move
(`move-checks`, `a-channel-move-is-signed-by-whoever-makes-it`): the
promoters for the policy's move, whose cause fits how the channel
moves, or for a claim that names no asker's kind; for a person's move
the approvers, or with none named the signers `[signers]` lets claim a
promotion. Any other SHALL refuse the apply naming the signer and who
may sign.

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
- **THEN** the target is handed the head's version

### Requirement: Apply checks the head moves from where its predecessor moved to

Before the target is asked anything, the core SHALL check that the head
promotion moves from the index the claim before it in the chain moved
to, or from nothing where it is the chain's first (35, 105,
`move-checks`). A head that names another SHALL refuse the apply naming
the index it should move from and the one it names, the target asked
to apply nothing. Apply SHALL check the head alone, and no bound
channel's history.

#### Scenario: A head that moves from elsewhere

- **WHEN** `beta`'s chain holds a move to `i1` and then a head that names `i0` as the index it moved from
- **THEN** the apply is refused naming `i1` and `i0`, and the target is asked nothing

#### Scenario: A first move that names where it moved from

- **WHEN** `beta`'s chain holds one claim, which names `i0` as the index it moved from
- **THEN** the apply is refused naming nothing as where it should move from, and `i0`, and the target is asked nothing

#### Scenario: A first move from nothing

- **WHEN** `beta`'s chain holds one claim, moving it from nothing to `i1`, its signer counts and every claim the policy requires is held
- **THEN** the target is handed `i1`

### Requirement: Apply moves no channel and tells nothing after its report

Apply SHALL move no channel, and SHALL tell nothing and start nothing
after it signs its report: a channel an `after` makes SHALL move only
at the policy's move, `timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`,
`the-core-starts-nothing-after-an-offer-or-a-landing`). Apply's answer
SHALL carry no `after` member.

#### Scenario: A report that a channel comes after

- **WHEN** `second` comes after `first`, and apply converges `first` and signs its report
- **THEN** the keeper holds no new promotion of any channel, `second` stays where it was, and apply's answer carries no `after` member

## MODIFIED Requirements

### Requirement: Apply judges the head's claims before it hands over the version

The core SHALL judge (`move-checks`) the claims each version requires
and then those the policy for the environment's channel requires, at
the landed head, of the head's index, once its signer and where it
moves from are checked and before the target is handed anything; a
claim found wanting SHALL refuse the apply naming that claim, the
target asked to apply nothing (42, 58, rule core.29,
`a-reconciler-verifies-before-every-apply`). No apply path SHALL skip
the judgment.

#### Scenario: A head whose claim is wanting

- **WHEN** the policy for `stable` requires a rebuild by `box`, and the index `stable`'s head names carries none
- **THEN** the apply is refused naming the rebuild and `box`, and the target was asked to apply nothing

#### Scenario: A head wanting a claim each version requires

- **WHEN** `[acceptance]` requires provenance by `laptop` of each version, and the index `stable`'s head names carries an acceptance the gate signed before and no provenance by `laptop`
- **THEN** the apply is refused naming the provenance and `laptop`, and the target was asked to apply nothing

### Requirement: A refused apply is recorded

An apply the core answers refused SHALL be recorded through the keeper
as a refusal of the act `apply`, naming the environment, its component,
the channel it follows, the version and index it was to apply, the
refusing source and its words verbatim. An apply answered unreadable
SHALL record none. A keeper that cannot record it SHALL leave apply's
answer as it is, with the keeper's words beside it.

#### Scenario: A head whose claims are wanting

- **WHEN** apply judges the head of `srv`'s channel and a claim its policy requires is wanting
- **THEN** apply answers refused naming the claim, nothing is handed to the target, and the fake keeper records one refusal of the act `apply` naming `srv`, the version and the claim's words

#### Scenario: A head whose signer may not sign its kind

- **WHEN** apply checks the head of `srv`'s channel and its signer is not one the channel's policy names for its kind of move
- **THEN** apply answers refused naming the signer and who may sign, nothing is handed to the target, and the fake keeper records one refusal of the act `apply` naming `srv`, the version and the signer

#### Scenario: A head that moves from elsewhere, recorded

- **WHEN** the head of `srv`'s channel names an index it moved from other than the one the claim before it moved to
- **THEN** apply answers refused naming both indexes, nothing is handed to the target, and the fake keeper records one refusal of the act `apply` naming `srv`, the version and both indexes
