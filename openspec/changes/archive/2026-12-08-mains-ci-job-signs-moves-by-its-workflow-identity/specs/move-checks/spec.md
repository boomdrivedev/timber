# Spec Delta

## ADDED Requirements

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
- **THEN** an apply of an environment on `beta` hands the target the head's version

#### Scenario: A promoter's key moves beta

- **WHEN** the head of `beta`'s chain is a `ci` move signed by `main`, listed by a host key among `beta`'s promoters
- **THEN** an apply of an environment on `beta` is refused naming `main`, the branch `main` and that the move was made in no run, and the target is asked nothing

#### Scenario: The same workflow on another branch

- **WHEN** the policy lists `dev-ci` among `beta`'s promoters by the identity of `ci.yml` on `refs/heads/dev`, and the head of `beta`'s chain is a `ci` move it signed in a run on `dev`
- **THEN** an apply of an environment on `beta` is refused naming `dev-ci`, the branch `main` and the run on `dev`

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

- **WHEN** a person's move of `stable` by its approver `desk` names a version `beta` has held, whose artifacts carry `main`'s provenance
- **THEN** the check asks no run of the version's provenance, and judges the version against the claims the policy requires

### Requirement: A person's move is made in no CI job's run

Each check SHALL refuse a `person` move whose signature the signer seam
tells as made in a CI job's run, naming its signer and the run, whatever
list it is on, since main's CI job never signs a move that waits on a
person (`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: main's workflow signs a person's move

- **WHEN** `stable` names no approvers, `[signers.main]` lists main's workflow and may claim a promotion, and the head of `stable`'s chain is a `person` move `main` signed in a run on `main`
- **THEN** an apply of an environment on `stable` is refused naming `main` and the run, and the target is asked nothing

#### Scenario: A person's key

- **WHEN** the head of `stable`'s chain is a `person` move signed by `desk`, `stable`'s approver, listed by a host key
- **THEN** the check counts its signer

### Requirement: A move is told before it is appended

`timber follow` and `timber promote` SHALL each tell their own signed
move through the signer seam, through the list its kind names, with its
run where its kind is `ci`, after it is signed and before the ledger is
asked to append it. A move that would not count SHALL be refused as a
check of it at an apply would be, and nothing SHALL be appended,
attached or moved for it (35, core.6).

#### Scenario: A host that signs as a name it does not hold

- **WHEN** the host's `[signing]` names the signer `main` with a host key, the policy lists `main` by main's workflow, and `timber follow 0.2.0` runs for a version whose build record counts
- **THEN** `beta`'s move is signed, then refused naming `main` and `beta`'s promoters, nothing is appended or attached, and `beta`'s name does not move

#### Scenario: main's workflow runs the policy's move on another branch

- **WHEN** `timber follow` runs in a run of `ci.yml` on `dev`, and the policy lists `main` by `ci.yml@refs/heads/main`
- **THEN** each channel's move is refused once signed, naming the signer and that no listed promoter made it, and nothing is appended

## MODIFIED Requirements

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
- **THEN** an apply of an environment on `beta` is refused naming the build host's signer and `beta`'s promoters, and the target is asked to apply nothing

#### Scenario: A thief's acceptance on the index

- **WHEN** a build host's key signs an acceptance claim and attaches it to an offered index
- **THEN** no check counts it, and the index's claims name the build host as the maker of its provenance and of the forged claim

#### Scenario: A publish moves no channel

- **WHEN** a publish offers a version in a repository where `beta` follows each publish, and no `timber follow` runs
- **THEN** `beta` names nothing new, and the chain of `beta` holds no new promotion

#### Scenario: A promoter's key away from main's workflow

- **WHEN** the policy lists `main` among `beta`'s promoters by main's workflow, and a host holding a key signs a `ci` move of `beta` naming itself `main`, appended at the head of `beta`'s chain
- **THEN** an apply of an environment on `beta` is refused naming the move's signer and `beta`'s promoters, and the target is asked to apply nothing
