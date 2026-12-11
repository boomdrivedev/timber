## MODIFIED Requirements

### Requirement: A check resolves the version's name to its index first

The check of the policy's move on a publish, and of a person's move,
SHALL resolve the version's name in the store to its index's digest
before it reads anything of the version, and SHALL name that digest in
its answer (core.4). A name that names nothing SHALL be answered absent,
naming it. The check of a move on reports SHALL judge the index the
reports name, and each apply the index its channel's head moved to, read
from the chain; neither resolves a name (core.50).

#### Scenario: The policy's move resolves the name first

- **WHEN** `timber follow 0.2.0` runs in a repository whose store names `v0.2.0` at an index
- **THEN** its answer names that index's digest, and nothing of the version is read before the name is resolved

#### Scenario: A version never offered

- **WHEN** `timber promote 0.9.0 --to stable` runs, and the store holds no name `v0.9.0`
- **THEN** the answer is absent from the store, naming the version's tag, and nothing is signed or appended

#### Scenario: An apply judges the head's index

- **WHEN** the head of `stable`'s chain moved it to index `D`, and an installation on `stable` is applied
- **THEN** the apply judges `D`, and the store is asked to resolve no name

### Requirement: A check reads the policy at the governed branch's landed head

Each check SHALL read the claims each version requires, and the
channel's policy, at the head of the governed branch as the landing
seam lands it at the moment of the check, never at the version's own
revision and never from a checkout (65, core.22,
`the-policy-is-read-from-a-landed-revision`). It SHALL name that
revision in its answer. A branch head the landing has not landed SHALL
refuse the check naming the branch and the revision, before anything of
the policy is read.

#### Scenario: A policy landed after the publish binds the policy's move

- **WHEN** `0.2.0` is published at one revision, the branch then lands a revision whose `[acceptance]` requires a verdict `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` is refused naming the required verdict, and the answer names the later revision as the one read

#### Scenario: A policy landed after the move binds each apply

- **WHEN** `stable` moved to `0.2.0`, and the branch then lands a revision whose policy for `stable` requires a review `0.2.0` does not carry
- **THEN** an apply of an installation on `stable` is refused naming the review, and the target is asked to apply nothing

#### Scenario: A branch head the landing has not landed

- **WHEN** the branch's head is a revision the landing seam says the branch has not landed
- **THEN** the check is refused naming the branch and the revision, nothing is read of the policy, and nothing is signed or appended

### Requirement: An expired signer's claim does not count

A claim whose maker's identity the signer seam reports expired SHALL be
reported as such and SHALL NOT count at the check of the move it would
make; the refusal names the claim and that its signer expired (81). A
claim that counted when a channel moved to the version SHALL keep
counting after (`a-lapsed-signers-signature-is-made-and-expired`): an
apply SHALL count an expired signer's claim that the head's promotion
names among the claims that satisfied its policy.

#### Scenario: Provenance from an expired signer

- **WHEN** `timber follow 0.2.0` runs, and the only provenance an artifact carries was made by a signer the signer seam reports expired
- **THEN** `beta` is refused naming the required provenance, the artifact and that its signer expired

#### Scenario: A claim that counted at the move

- **WHEN** `stable` moved to `0.2.0` counting `host`'s provenance, and the signer seam now reports `host`'s identity expired
- **THEN** an apply of an installation on `stable` counts that provenance, and the target is handed `0.2.0`

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for the move's kind, and otherwise SHALL refuse
it naming the signer and that list (9,
`a-channel-move-is-signed-by-whoever-makes-it`): for `ci`, the
promoters, with a cause that fits how the channel moves; for `person`,
the approvers, or each signer `[signers]` lets claim a promotion where
it names none, never of a channel an `after` makes. A move that names
no asker's kind SHALL count through no list.

#### Scenario: The policy's move by a signer that is no promoter

- **WHEN** the policy lets only `main` claim a promotion, and the head of `beta`'s chain is a move naming `ci` as its asker's kind and signed by `desk`
- **THEN** an apply of an installation on `beta` is refused naming `desk` and `main` as who may sign, and the target is asked to apply nothing

#### Scenario: A cause that does not fit how the channel moves

- **WHEN** `stable` moves by a promotion alone, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** an apply of an installation on `stable` is refused naming the cause and that `stable` follows no publish, and the target is asked to apply nothing

#### Scenario: A person's move by an approver

- **WHEN** `[channels.stable]` names `approvers = ["desk"]`, and the host signing as `desk` runs `timber promote 0.2.0 --to stable` for a version `beta` has held
- **THEN** `stable` moves, its claim made by `desk` and naming `person` as its asker's kind

#### Scenario: A person's move by a promoter who is no approver

- **WHEN** `[channels.stable]` names `approvers = ["desk"]`, and the host signing as `main`, one of `stable`'s promoters, runs `timber promote 0.2.0 --to stable`
- **THEN** the promotion is refused naming `main` and `desk`, and nothing is signed or appended

#### Scenario: A person's move where the channel names no approvers

- **WHEN** `stable` names no approvers, `[signers.desk]` may claim a promotion, and the host signing as `desk` promotes to `stable` a version `beta` has held
- **THEN** `stable` moves, its claim made by `desk` and naming `person` as its asker's kind

#### Scenario: A person's move at the head of a channel an after makes

- **WHEN** `second` is made by an installation's `after`, and the head of its chain is a move naming `person`
- **THEN** an apply of an installation on `second` is refused naming the move's signer and `second`, and the target is asked to apply nothing

#### Scenario: A host's move from before

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy still lets `gate` claim a promotion
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A host's move whose signer the policy no longer names

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy no longer lets `gate` claim a promotion
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A promoter's move that names no kind, of a channel that waits on a person

- **WHEN** `stable` names `desk` as its one approver and `main` as its promoter, and the head of its chain names no asker's kind and is signed by `main` in a run on the governed branch
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `main` and that it names no asker's kind, and the target is asked to apply nothing

### Requirement: A move moves from where its predecessor moved to

Each check SHALL take a move's predecessor as the claim before it in
the chain, or none where it is the channel's first, and SHALL count the
move only where it moves from the index that claim moved to, or from
nothing where it is the first (35, 105,
`a-channel-moves-only-from-the-version-it-is-at`). Otherwise it SHALL
refuse the move naming the index it should move from and the one it
names.

#### Scenario: A head that moves from where the channel was not

- **WHEN** `stable`'s chain holds a move to `0.1.0`, then a head naming that move as its predecessor and `0.3.0` as the version it moves from
- **THEN** an apply of an installation on `stable` is refused naming `0.1.0`'s index as the one the head should move from and `0.3.0`'s as the one it names, and the target is asked to apply nothing

#### Scenario: A first move from nothing

- **WHEN** `stable`'s chain holds one move, which names no predecessor and moves from nothing
- **THEN** the check counts where it moves from

#### Scenario: A first move from a version

- **WHEN** `stable`'s chain holds one move, which names no predecessor and names `0.1.0` as the version it moves from
- **THEN** an apply of an installation on `stable` is refused naming nothing as where the move should move from and `0.1.0`'s index as the one it names

### Requirement: S9, a stolen build credential moves no channel

A move signed by a key the policy does not name for its kind, or a
policy's move made outside a run of a workflow on the governed branch,
SHALL never count, so a host holding only an offering credential, or a
promoter's key away from main's workflow, can offer and attach claims,
and no move it signs counts; what it offered stays unmoved and
attributable to the signer that made its provenance (9, S9,
`offering-is-never-trusting`).

#### Scenario: A thief's promotion at the head

- **WHEN** a build host's key, which the policy lets claim provenance alone, signs a promotion of `beta` naming `ci`, and that promotion is the head of `beta`'s chain
- **THEN** an apply of an installation on `beta` is refused naming the build host's signer and `beta`'s promoters, and the target is asked to apply nothing

#### Scenario: A thief's acceptance on the index

- **WHEN** a build host's key signs an acceptance claim and attaches it to an offered index
- **THEN** no check counts it, and the index's claims name the build host as the maker of its provenance and of the forged claim

#### Scenario: A publish moves no channel

- **WHEN** a publish offers a version in a repository where `beta` follows each publish, and no `timber follow` runs
- **THEN** `beta` names nothing new, and the chain of `beta` holds no new promotion

#### Scenario: A promoter's key away from main's workflow

- **WHEN** the policy lists `main` among `beta`'s promoters by main's workflow, and a host holding a key signs a `ci` move of `beta` naming itself `main`, appended at the head of `beta`'s chain
- **THEN** an apply of an installation on `beta` is refused naming the move's signer and `beta`'s promoters, and the target is asked to apply nothing

### Requirement: A move the policy makes is made in a run on the governed branch

Each check SHALL count a `ci` move only where the signer seam tells its
signature as made in a CI job's run on the branch whose landed head
holds the policy. A `ci` move made in no run, as a key's is, or in a
run on another branch or on no branch, SHALL be refused naming its
signer, the branch and where it was made
(`a-channel-move-is-signed-by-whoever-makes-it`,
`offering-is-never-trusting`).

#### Scenario: main's workflow moves beta

- **WHEN** the head of `beta`'s chain is a `ci` move signed by `main`, one of `beta`'s promoters, in a run on `main`, and every other check counts
- **THEN** an apply of an installation on `beta` hands the target the head's version

#### Scenario: A promoter's key moves beta

- **WHEN** the head of `beta`'s chain is a `ci` move signed by `main`, listed by a host key among `beta`'s promoters
- **THEN** an apply of an installation on `beta` is refused naming `main`, the branch `main` and that the move was made in no run, and the target is asked nothing

#### Scenario: The same workflow on another branch

- **WHEN** the policy lists `dev-ci` among `beta`'s promoters by the identity of `ci.yml` on `refs/heads/dev`, and the head of `beta`'s chain is a `ci` move it signed in a run on `dev`
- **THEN** an apply of an installation on `beta` is refused naming `dev-ci`, the branch `main` and the run on `dev`

### Requirement: A person's move is made in no CI job's run

Each check SHALL refuse a `person` move whose signature the signer seam
tells as made in a CI job's run, naming its signer and the run, whatever
list it is on, since main's CI job never signs a move that waits on a
person (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: main's workflow signs a person's move

- **WHEN** `stable` names no approvers, `[signers.main]` lists main's workflow and may claim a promotion, and the head of `stable`'s chain is a `person` move `main` signed in a run on `main`
- **THEN** an apply of an installation on `stable` is refused naming `main` and the run, and the target is asked nothing

#### Scenario: A person's key

- **WHEN** the head of `stable`'s chain is a `person` move signed by `desk`, `stable`'s approver, listed by a host key
- **THEN** the check counts its signer

### Requirement: A bound channel's move is to a version its bound channel held

Where the channel's policy binds it to another channel, each check SHALL
count a move of it only where the bound channel's chain holds a
promotion to the index the move moves to, whether or not the bound
channel is still at it, and otherwise SHALL refuse the move naming the
channel and the channel it is bound to (37, 83,
`a-channel-is-its-component-and-its-name`). A bound channel's chain read
as last read SHALL serve, since a chain only grows.

#### Scenario: A head to a version the bound channel never held

- **WHEN** `stable` is bound to `beta`, and the head of `stable`'s chain, signed by one of `stable`'s approvers and moving from where its predecessor moved to, moves it to `0.3.0`, which no promotion in `beta`'s chain moved to
- **THEN** an apply of an installation on `stable` is refused naming `stable` and `beta`, and the target is asked to apply nothing

#### Scenario: A head to a version the bound channel has since left

- **WHEN** `stable` is bound to `beta`, `beta`'s chain moved to `0.2.0` and then to `0.3.0`, and the head of `stable`'s chain moves it to `0.2.0`
- **THEN** the check counts `0.2.0` as held by `beta`

#### Scenario: The head of a channel an after makes

- **WHEN** `second` names `after = ["first"]`, so its channel `second` is bound to `first`'s channel, and the head of `second`'s chain is a policy's move to an index no promotion in `first`'s chain moved to
- **THEN** an apply of `second` is refused naming `second` and `first`, and the target is asked to apply nothing

#### Scenario: A person's move to a version the bound channel never held

- **WHEN** `stable` is bound to `beta`, and the host signing as one of `stable`'s approvers runs `timber promote 0.3.0 --to stable` for a version `beta` was never promoted to
- **THEN** the move is refused naming `stable` and `beta`, before it is signed, and nothing is appended

### Requirement: Every check refuses a move that names no asker's kind

Each check of a move SHALL refuse a promotion whose body names no
asker's kind, naming the claim, the signer its envelope names and that
it names no kind, before it tells the signature: an apply of a
channel's head, the walk of a chain the keeper lacks by `timber follow`
or `timber promote`, and a layout's admission of a version by a
promotion (`offering-is-never-trusting`,
`a-channel-move-is-signed-by-whoever-makes-it`). No check SHALL read it
as a host's move.

#### Scenario: One refusal for every check

- **WHEN** a promotion of `stable` names no asker's kind, signed by `gate`, which the policy lets claim a promotion, and it is met in turn as the head of the keeper's chain of `stable` that an apply checks, as the claim attached in the store that `timber promote` walks where the keeper holds none of `stable`, and as the one promotion on the index by which a layout admits its version
- **THEN** the apply and the move are each refused naming that claim, `gate` and that it names no asker's kind, the layout refuses the version naming the promotion as the claim found wanting with words naming that claim, and nothing is signed, appended, applied or held

#### Scenario: A kindless move refused before its signature is told

- **WHEN** the head of `stable`'s chain names no asker's kind
- **THEN** an apply of an installation on `stable` is refused naming that it names no asker's kind, and the signer seam was asked to verify nothing of it
