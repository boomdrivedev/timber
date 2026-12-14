## MODIFIED Requirements

### Requirement: A refused apply is recorded

An apply the core answers refused SHALL be recorded through the drive store
as a refusal of the act `apply`, naming the installation, its component,
the channel it follows, the version and index it was to apply, the
refusing source and its words verbatim. An apply answered unreadable
SHALL record none. A drive store that cannot record it SHALL leave apply's
answer as it is, with the drive store's words beside it.

#### Scenario: A head whose claims are wanting

- **WHEN** apply judges the head of `srv`'s channel and a claim its policy requires is wanting
- **THEN** apply answers refused naming the claim, nothing is handed to the target, and the fake drive store records one refusal of the act `apply` naming `srv`, the version and the claim's words

#### Scenario: A head whose signer may not sign its kind

- **WHEN** apply checks the head of `srv`'s channel and its signer is not one the channel's policy names for its kind of move
- **THEN** apply answers refused naming the signer and who may sign, nothing is handed to the target, and the fake drive store records one refusal of the act `apply` naming `srv`, the version and the signer

#### Scenario: A head that moves from elsewhere, recorded

- **WHEN** the head of `srv`'s channel names an index it moved from other than the one the claim before it moved to
- **THEN** apply answers refused naming both indexes, nothing is handed to the target, and the fake drive store records one refusal of the act `apply` naming `srv`, the version and both indexes

### Requirement: Apply checks the head's signer for its kind

Before the target is asked anything, the core SHALL check the head's
signer against those the channel's policy names for its kind of move
(`move-checks`, `a-channel-move-is-signed-by-whoever-makes-it`): the
promoters for the policy's move, whose cause fits how the channel
moves; for a person's move the approvers, or with none named the
members the policy lets claim a promotion. Any other SHALL refuse the
apply naming the signer and who may sign; a head naming no kind, naming
the head.

#### Scenario: A policy's move by no promoter

- **WHEN** `[signers]` lets `main` alone claim a promotion, and the head of `beta`'s chain is a policy's move signed by `laptop`
- **THEN** the apply is refused naming `laptop` and `main`, and the target is asked nothing

#### Scenario: A person's move by no approver

- **WHEN** `stable` names `chuck` as its one approver, and the head of its chain is a person's move that `dana`, another member under `acme`, signed
- **THEN** the apply is refused naming `dana` and `chuck`, and the target is asked nothing

#### Scenario: A policy's move whose cause does not fit

- **WHEN** `beta` follows each publish, and the head of its chain is a policy's move signed by one of its promoters whose cause is reports
- **THEN** the apply is refused naming the cause and how `beta` moves, and the target is asked nothing

#### Scenario: A move made before the asker's kind

- **WHEN** the head of `stable`'s chain names no asker's kind and is signed by `gate`, which `[signers]` still lets claim a promotion, and every claim the policy requires is held
- **THEN** the apply is refused naming the head's claim, `gate` and that it names no asker's kind, the target is asked nothing, and the drive store records one refusal of the act `apply` naming the installation and the version

### Requirement: Apply moves no channel and tells nothing after its report

Apply SHALL move no channel, and SHALL tell nothing and start nothing
after it signs its report: a channel an `after` makes SHALL move only
at the policy's move, `timber follow`
(`an-after-channel-moves-only-to-what-every-environment-last-reported`,
`the-core-starts-nothing-after-an-offer-or-a-landing`). Apply's answer
SHALL carry no `after` member.

#### Scenario: A report that a channel comes after

- **WHEN** `second` comes after `first`, and apply converges `first` and signs its report
- **THEN** the drive store holds no new promotion of any channel, `second` stays where it was, and apply's answer carries no `after` member

### Requirement: Apply checks a policy's move's run and the version's build record

Where the head of the installation's channel is a `ci` move, the core
SHALL check, before the target is asked anything and after its signer
counts for its kind, that it was made in a run on the governed branch,
and that the version's build record counts (`move-checks`). The first
that fails SHALL refuse the apply naming why, recorded as a refusal of
the act `apply`.

#### Scenario: A head main's workflow signed for a version it built

- **WHEN** `beta`'s head is a `ci` move `main` signed in a run on `main`, each artifact of its version carries `main`'s provenance made in a run on `main` at the version's revision, and every claim the policy requires is held
- **THEN** the target is handed the head's version

#### Scenario: A head signed with a promoter's key

- **WHEN** `beta`'s head is a `ci` move signed by a promoter listed by a host key
- **THEN** the apply is refused naming the signer and that the move was made in no run, the target is asked nothing, and the drive store records a refusal of the act `apply`

#### Scenario: A head whose version was built elsewhere

- **WHEN** `beta`'s head is a `ci` move `main` signed in a run on `main`, and its version's notes carry provenance from `laptop` alone
- **THEN** the apply is refused naming the notes and the build record, and the target is asked nothing

### Requirement: Apply checks that a bound channel held the head's version

Where the installation's channel is bound to another, the core SHALL
check, before the target is asked anything, once the head's signer and
where it moves from are checked and before its version is judged, that
the bound channel's chain holds a promotion to the index the head moved
to (37, `move-checks`, `a-reconciler-verifies-before-every-apply`). A
head it never held SHALL refuse the apply naming the channel and the
channel it is bound to, recorded as a refusal of the act `apply`.

#### Scenario: A head stable's bound channel never held

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain, signed by a signer the policy names for its kind and moving from where its predecessor moved to, moves it to an index no promotion in `beta`'s chain moved to
- **THEN** the apply is refused naming `stable` and `beta`, the target is asked nothing, and the fake drive store records one refusal of the act `apply` naming the installation, the version and the refusal's words

#### Scenario: A head beta held and has since left

- **WHEN** `stable` is bound to `beta`, `beta`'s chain moved to `i1` and then to `i2`, the head of `stable`'s chain moves it to `i1` and counts for its kind, and every claim the policy requires is held
- **THEN** the target is handed `i1`

#### Scenario: The head of a channel an after makes

- **WHEN** `second` comes after `first`, and the head of `second`'s chain is a policy's move to an index no promotion in `first`'s chain moved to
- **THEN** the apply of `second` is refused naming `second` and `first`, and the target is asked nothing

#### Scenario: Where the head moves from is checked first

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain both names an index it moved from other than the one its predecessor moved to and moves to an index `beta`'s chain never held
- **THEN** the apply is refused naming the index the head should move from and the one it names, and `beta`'s chain is not read

#### Scenario: A channel bound to none reads no other chain

- **WHEN** the installation follows `beta`, which moves on each publish, and its head counts
- **THEN** the apply reads no chain but `beta`'s

### Requirement: Apply counts a person's head through the counted approvers

Apply SHALL count the person's move at its channel's head through the
counted approvers, read from the policy seam and the drive store with no
service. Its answer SHALL name a change that waits, in its text beneath
its first line and in its JSON
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-reconciler-verifies-before-every-apply`).

#### Scenario: A counted approver's head applied while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `chuck` signed
- **THEN** the apply hands the target the head's version, and its answer names the head's revision, `alice` added and `chuck` as who may sign the change that waits

#### Scenario: A head an approver of the head alone signed

- **WHEN** the same change waits, and the head of `stable`'s chain is a move `alice` signed
- **THEN** the apply is refused naming `alice`, `chuck` and the change that waits, and the target is asked nothing
