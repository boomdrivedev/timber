# Spec Delta

## ADDED Requirements

### Requirement: A person's move counts only through a member's signature

Each check SHALL count a `person` move only where the signer seam tells
its signature as made by a member under a root the policy names, and
SHALL refuse one made by a host key, a key service's key or a workflow
identity, naming its signer and the channel, whatever list the signer
is on (`only-the-gate-accepts-or-promotes`,
`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member's move of stable

- **WHEN** the head of `stable`'s chain is a `person` move that `chuck`, `stable`'s approver listed as a member under `acme`, signed, and every other check counts
- **THEN** an apply of an environment on `stable` hands the target the head's version, and names `chuck` and the member `mbr_7Q2` as who asked

#### Scenario: A person's move a host key signed before

- **WHEN** the head of `stable`'s chain is a `person` move made before this change by `desk`, a signer the policy lists by a host key
- **THEN** an apply of an environment on `stable` is refused naming `desk` and `stable`, saying a person's move is signed by a member, and the target is asked nothing

### Requirement: A person's move of a channel bound to no other asks the build record

Each check of a `person` move of a channel bound to no other SHALL count
the version only where each artifact its index names carries a
provenance naming the version's revision, made by one of the channel's
promoters and told as made in a run on the governed branch at that
revision, as a move the policy makes does. A bound channel's SHALL ask
none, since its bound channel's move asked it.

#### Scenario: A version built on a laptop moved by a person

- **WHEN** `edge` is bound to no other, `0.2.0`'s artifacts carry provenance from `laptop`, a host key, alone, and `chuck` signs a move of `edge` to `0.2.0`
- **THEN** the move is refused naming the first artifact, the branch `main`, `0.2.0`'s revision and that no promoter's provenance made in a run is found, and nothing is appended

#### Scenario: A bound channel's move

- **WHEN** `stable` is bound to `beta`, `beta` held `0.2.0`, and `chuck` signs a move of `stable` to `0.2.0`
- **THEN** the check asks no run of `0.2.0`'s provenance, and judges it against the claims the policy requires

### Requirement: A signed move recorded is a person's

A signed move given to be recorded SHALL name `person` as its asker's
kind. One naming another kind, or none, SHALL be refused naming the kind
it names and saying a signed move recorded is a person's, and nothing
SHALL be appended.

#### Scenario: A signed move of the policy's kind

- **WHEN** `timber promote --signed` is given a move naming `ci` as its asker's kind, which `chuck` signed
- **THEN** it is refused naming `ci`, saying a signed move recorded is a person's, and nothing is appended

#### Scenario: A signed move that names no kind

- **WHEN** `timber promote --signed` is given a move naming no asker's kind, which `chuck` signed
- **THEN** it is refused saying it names no asker's kind and a signed move recorded is a person's, and nothing is appended

## MODIFIED Requirements

### Requirement: A check resolves the version's name to its index first

The check of the policy's move on a publish, and of a person's move when
it is asked, SHALL resolve the version's name in the store to its
index's digest before it reads anything of the version, and SHALL name
that digest in its answer (core.4); a name that names nothing SHALL be
answered absent, naming it. A move on reports, a signed move recorded
and an apply SHALL judge the index the reports, the move or the head
names, resolving no name (core.50).

#### Scenario: The policy's move resolves the name first

- **WHEN** `timber follow 0.2.0` runs in a repository whose store names `v0.2.0` at an index
- **THEN** its answer names that index's digest, and nothing of the version is read before the name is resolved

#### Scenario: A version never offered

- **WHEN** `timber promote 0.9.0 --to stable` runs, and the store holds no name `v0.9.0`
- **THEN** the answer is absent from the store, naming the version's tag, and nothing is asked to be signed or appended

#### Scenario: An apply judges the head's index

- **WHEN** the head of `stable`'s chain moved it to index `D`, and an environment on `stable` is applied
- **THEN** the apply judges `D`, and the store is asked to resolve no name

#### Scenario: A signed move judges the index it names

- **WHEN** `timber promote --signed` is given a move of `stable` to `0.2.0`'s index `D`, which a member signed
- **THEN** the record judges `D`, and the store is asked to resolve no name

### Requirement: A move's claim names its asker's kind

Each move's promotion claim SHALL name its asker's kind: `ci` for the
policy's move, with its cause, the publish by the version's revision and
the index its name resolved to, or the reports by their digests;
`person` for a person's move, which its ask writes and its member signs,
with no cause (`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).
A claim naming no asker's kind SHALL still be read, and SHALL count for
no move.

#### Scenario: The policy's move on a publish

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s promotion names `ci` as its asker's kind and, as its cause, the publish, naming `0.2.0`'s revision and its index

#### Scenario: The policy's move on reports

- **WHEN** `timber follow` moves `second` on `first`'s report
- **THEN** `second`'s promotion names `ci` as its asker's kind and, as its cause, the reports, naming the digest of `first`'s report

#### Scenario: A person's move

- **WHEN** `timber promote 0.2.0 --to stable` asks a move of `stable`, `chuck` signs it, and `timber promote --signed` records it
- **THEN** `stable`'s promotion names `person` as its asker's kind, no cause and no one who asked

#### Scenario: A claim from before

- **WHEN** `stable`'s chain holds a promotion the gate's signer made, which names no asker's kind
- **THEN** the channel is read at the version that promotion moved it to and is not unreadable, and a check of that move refuses it

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for the move's kind, and otherwise SHALL refuse
it naming the signer and that list (9,
`a-channel-move-is-signed-by-whoever-makes-it`): for `ci`, the
promoters, with a cause that fits how the channel moves; for `person`,
the approvers, or each member the policy lets claim a promotion where it
names none, never of a channel an `after` makes. A move that names no
asker's kind SHALL count through no list.

#### Scenario: The policy's move by a signer that is no promoter

- **WHEN** the policy lets only `main` claim a promotion, and the head of `beta`'s chain is a move naming `ci` as its asker's kind and signed by `desk`
- **THEN** an apply of an environment on `beta` is refused naming `desk` and `main` as who may sign, and the target is asked to apply nothing

#### Scenario: A cause that does not fit how the channel moves

- **WHEN** `stable` moves by a promotion alone, and the head of its chain is a move naming `ci` with a publish as its cause, signed by one of `stable`'s promoters
- **THEN** an apply of an environment on `stable` is refused naming the cause and that `stable` follows no publish, and the target is asked to apply nothing

#### Scenario: A person's move by an approver

- **WHEN** `[channels.stable]` names `approvers = ["chuck"]`, a member under `acme`, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** `stable` moves, its claim the one `chuck` signed, naming `person` as its asker's kind

#### Scenario: A person's move by a promoter who is no approver

- **WHEN** `[channels.stable]` names `approvers = ["chuck"]`, and `timber promote --signed` is given a move of `stable` that `main`, one of `stable`'s promoters, signed
- **THEN** the promotion is refused naming `main` and `chuck`, and nothing is appended

#### Scenario: A person's move by a member who is no approver

- **WHEN** `[channels.stable]` names `approvers = ["chuck"]`, and `timber promote --signed` is given a move of `stable` that `dana`, another member under `acme`, signed
- **THEN** the promotion is refused naming `dana` and `chuck`, and nothing is appended

#### Scenario: A person's move where the channel names no approvers

- **WHEN** `stable` names no approvers, `[signers.chuck]` is a member that may claim a promotion, and `timber promote --signed` is given a move of `stable` to a version `beta` has held, which `chuck` signed
- **THEN** `stable` moves, its claim the one `chuck` signed, naming `person` as its asker's kind

#### Scenario: A person's move at the head of a channel an after makes

- **WHEN** `second` is made by an environment's `after`, and the head of its chain is a move naming `person`
- **THEN** an apply of an environment on `second` is refused naming the move's signer and `second`, and the target is asked to apply nothing

#### Scenario: A host's move from before

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy still lets `gate` claim a promotion
- **THEN** an apply of an environment on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A host's move whose signer the policy no longer names

- **WHEN** the head of `stable`'s chain is a promotion `gate` signed before this change, naming no asker's kind, and the policy no longer lets `gate` claim a promotion
- **THEN** an apply of an environment on `stable` is refused naming the head's claim, `gate` and that it names no asker's kind, and the target is asked to apply nothing

#### Scenario: A promoter's move that names no kind, of a channel that waits on a person

- **WHEN** `stable` names `desk` as its one approver and `main` as its promoter, and the head of its chain names no asker's kind and is signed by `main` in a run on the governed branch
- **THEN** an apply of an environment on `stable` is refused naming the head's claim, `main` and that it names no asker's kind, and the target is asked to apply nothing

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
- **THEN** an apply of an environment on `stable` is refused naming `main` and `chuck` as who may sign a person's move of `stable`, and the target is asked nothing

#### Scenario: A member's signature told as made in a run

- **WHEN** the head of `stable`'s chain is a `person` move that `chuck`, `stable`'s approver and a member, signed, and the signer seam tells it as made in a run on `main`
- **THEN** an apply of an environment on `stable` is refused naming `chuck` and the run, and the target is asked nothing

#### Scenario: A person's key

- **WHEN** a policy declared by hand names `desk`, listed by a host key, as `stable`'s approver, and the head of `stable`'s chain is a `person` move `desk` signed
- **THEN** the check refuses it naming `desk` and `stable`, saying a person's move is signed by a member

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

- **WHEN** `stable` is bound to `beta`, and a person's move of `stable` by its approver `chuck`, a member, names a version `beta` has held, whose artifacts carry `main`'s provenance
- **THEN** the check asks no run of the version's provenance, and judges the version against the claims the policy requires

### Requirement: A move is told before it is appended

`timber follow` SHALL tell each move it signs, and `timber promote
--signed` the move a member signed that it is given, through the signer
seam, through the list its kind names, with its run where its kind is
`ci`, before the ledger is asked to append it. A move that would not
count SHALL be refused as a check of it at an apply would be, and
nothing SHALL be appended, attached or moved for it (35, core.6).

#### Scenario: A host that signs as a name it does not hold

- **WHEN** the host's `[signing]` names the signer `main` with a host key, the policy lists `main` by main's workflow, and `timber follow 0.2.0` runs for a version whose build record counts
- **THEN** `beta`'s move is signed, then refused naming `main` and `beta`'s promoters, nothing is appended or attached, and `beta`'s name does not move

#### Scenario: main's workflow runs the policy's move on another branch

- **WHEN** `timber follow` runs in a run of `ci.yml` on `dev`, and the policy lists `main` by `ci.yml@refs/heads/main`
- **THEN** each channel's move is refused once signed, naming the signer and that no listed promoter made it, and nothing is appended

#### Scenario: A member's move recorded

- **WHEN** `timber promote --signed` is given a move of `stable` that `chuck`, `stable`'s approver and a member, signed
- **THEN** the move is told through `stable`'s approvers before the ledger is asked to append it
