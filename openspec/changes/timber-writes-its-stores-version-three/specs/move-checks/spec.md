## MODIFIED Requirements

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for its kind, else refuse it naming the signer
and the list (9, `a-channel-move-is-signed-by-whoever-makes-it`): for
`ci`, an auto channel's promoters, its cause a publish, or reports where
an `after` makes the channel; for `person`, the members that may claim a
promotion, none where the channel names teams, and never of a channel
an `after` makes. A move naming no asker's kind counts through none.

#### Scenario: The policy's move by a signer that is no promoter

- **WHEN** the policy lets only `main` claim a promotion, and the head of `beta`'s chain is a move naming `ci` as its asker's kind and signed by `desk`
- **THEN** an apply of an installation on `beta` is refused naming `desk` and `main` as who may sign, and the target is asked to apply nothing

#### Scenario: A cause that does not fit how the channel moves

- **WHEN** `stable` is manual, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** an apply of an installation on `stable` is refused naming the cause and that `stable` is manual, and the target is asked to apply nothing

#### Scenario: The policy's move of an auto channel bound to another

- **WHEN** `stable` is auto and bound to `beta`, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** the check of the move's signer counts it, and the check goes on to where it moves from

#### Scenario: A person's move by an approver

- **WHEN** `[channels.stable]` names `approvers = ["@release"]`, `chuck`, a member under `acme` that may claim a promotion, is a member of `@release` in the account, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** the promotion is refused naming `stable` and the team `@release`, and nothing is appended

#### Scenario: A person's move by a promoter who is no approver

- **WHEN** `stable` names no approvers, `chuck` is the one member that may claim a promotion, and `timber promote --signed` is given a move of `stable` that `main`, one of `stable`'s promoters, signed
- **THEN** the promotion is refused naming `main` and `chuck`, and nothing is appended

#### Scenario: A person's move by a member who is no approver

- **WHEN** `stable` names no approvers, `chuck` is the one member that may claim a promotion, and `timber promote --signed` is given a move of `stable` that `dana`, another member under `acme` that may claim none, signed
- **THEN** the promotion is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A person's move where the channel names no approvers

- **WHEN** `stable` names no approvers, `[signers.chuck]` is a member that may claim a promotion, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** `stable` moves, its claim the one `chuck` signed, naming `person` as its asker's kind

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

- **WHEN** `stable` is manual, names no approvers, lets `desk` alone among members sign a person's move of it and `main` as its promoter, and the head of its chain names no asker's kind and is signed by `main` in a run on the governed branch
- **THEN** an apply of an installation on `stable` is refused naming the head's claim, `main` and that it names no asker's kind, and the target is asked to apply nothing

### Requirement: A move the policy makes counts only on the version's build record

Each check of a `ci` move SHALL count the version only where each
artifact its index names carries a provenance naming the version's
revision, made by one of the channel's promoters and told as made in a
run on the governed branch at that revision. It SHALL be checked once
the index is read and the revision's landing checked, before the claims
the policy requires are judged; the first artifact wanting refuses the
move naming it and why (13, 28).

#### Scenario: Built and moved by main's workflow

- **WHEN** `timber follow 0.2.0` runs in a run of main's workflow on `main`, and each artifact of `0.2.0` carries a provenance `main` made in a run on `main` at `0.2.0`'s revision
- **THEN** the version's build record counts, and `beta` moves once every claim the policy requires is found

#### Scenario: A version built on a laptop

- **WHEN** `0.2.0`'s artifacts carry provenance from `laptop`, a host key the policy lets claim provenance, and `timber follow 0.2.0` runs in a run of main's workflow
- **THEN** `beta` is refused naming the first artifact, the branch `main`, `0.2.0`'s revision and that no promoter's provenance made in a run is found, and nothing is signed or appended

#### Scenario: A build record made at another revision

- **WHEN** the first artifact's provenance was made by `main` in a run on `main` at a revision other than `0.2.0`'s
- **THEN** a check of a `ci` move to `0.2.0` is refused naming the first artifact and the revision it was made at

#### Scenario: One artifact without the build record

- **WHEN** every output of `0.2.0` carries `main`'s provenance made in a run on `main` at its revision, and its notes carry `laptop`'s alone
- **THEN** a check of a `ci` move to `0.2.0` is refused naming the notes

#### Scenario: A person's move asks no build record

- **WHEN** `stable` is bound to `beta`, and a person's move of `stable` by `chuck`, a member that may sign it, names a version `beta` has held, whose artifacts carry `main`'s provenance
- **THEN** the check asks no run of the version's provenance, and judges the version against the claims the policy requires

### Requirement: A person's move is made in no CI job's run

Each check SHALL refuse a `person` move whose signature the signer seam
tells as made in a CI job's run, naming its signer and the run, whatever
list it is on, since main's CI job never signs a move that waits on a
person (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).
A person's move is signed by a member, so one that a key or a workflow
identity signed SHALL be refused as no member's, naming its signer,
before its run is asked (`only-the-gate-accepts-or-promotes`).

#### Scenario: main's workflow signs a person's move

- **WHEN** `stable` names no approvers, `[signers.main]` lists main's workflow and `[signers.chuck]` a member under `acme`, each may claim a promotion, and the head of `stable`'s chain is a `person` move `main` signed in a run on `main`
- **THEN** an apply of an installation on `stable` is refused naming `main` and `chuck` as who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A member's signature told as made in a run

- **WHEN** the head of `stable`'s chain is a `person` move that `chuck`, a member that may sign a person's move of `stable`, signed, and the signer seam tells it as made in a run on `main`
- **THEN** an apply of an installation on `stable` is refused naming `chuck` and the run, and the target is asked nothing

#### Scenario: A person's key

- **WHEN** a policy declared by hand lets `desk`, listed by a host key, sign a person's move of `stable`, which names no approvers, and the head of `stable`'s chain is a `person` move `desk` signed
- **THEN** the check refuses it naming `desk` and `stable`, saying a person's move is signed by a member

### Requirement: A person's move counts only through a member's signature

Each check SHALL count a `person` move only where the signer seam tells
its signature as made by a member under a root the policy names, and
SHALL refuse one made by a host key, a key service's key or a workflow
identity, naming its signer and the channel, whatever list the signer
is on (`only-the-gate-accepts-or-promotes`,
`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member's move of stable

- **WHEN** the head of `stable`'s chain is a `person` move that `chuck`, a member under `acme` that may sign a person's move of `stable`, signed, and every other check counts
- **THEN** an apply of an installation on `stable` hands the target the head's version, and names `chuck` and the member `mbr_7Q2` as who asked

#### Scenario: A person's move a host key signed before

- **WHEN** the head of `stable`'s chain is a `person` move made before this change by `desk`, a signer the policy lists by a host key
- **THEN** an apply of an installation on `stable` is refused naming `desk` and `stable`, saying a person's move is signed by a member, and the target is asked nothing
