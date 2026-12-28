# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A move the policy makes is made in a run on the governed branch`
- TO: `### Requirement: A move the policy makes is signed by an executor that the channel's policy trusts`

## MODIFIED Requirements

### Requirement: S9, a stolen build credential moves no channel

A move signed by a key that the policy does not name for its kind SHALL never
count, and a workflow's move SHALL count only from a run on the governed
branch. So a host that holds only an offering credential can offer and attach
claims, and no move that it signs counts. What it offered stays unmoved and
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

### Requirement: A move the policy makes is signed by an executor that the channel's policy trusts

Each check SHALL count a `ci` move by one of the channel's promoters: by a key
that the policy lists, with no run asked, or by a workflow, only where its
signature was made in a run on the governed branch. No check SHALL ask where
an executor runs
(`a-policys-move-counts-only-for-a-version-that-landed-on-its-branch`,
`a-channels-policy-says-which-executors-it-trusts`). A refusal SHALL name the
signer, the branch and where the move was made.

#### Scenario: main's workflow moves beta

- **WHEN** the head of `beta`'s chain is a `ci` move signed by `main`, one of `beta`'s promoters, in a run on `main`, and every other check counts
- **THEN** an apply of an installation on `beta` hands the target the head's version

#### Scenario: A promoter's key moves beta

- **WHEN** the policy lists `studio` by a host key with `kinds = ["provenance", "promotion"]`, the head of `beta`'s chain is a `ci` move that `studio` signed, `studio` made the version's build record, and every other check counts
- **THEN** an apply of an installation on `beta` hands the target the head's version

#### Scenario: A key in a key service

- **WHEN** `beta`'s promoter `release` is listed by a key service's key, and `release` signed the head and made the version's build record
- **THEN** an apply of an installation on `beta` hands the target the head's version

#### Scenario: A computer that the policy does not name for promotion

- **WHEN** the policy lists `studio` with `kinds = ["provenance"]` alone, and the head of `beta`'s chain is a `ci` move that `studio` signed
- **THEN** an apply is refused naming `studio` and `beta`'s promoters, and the target is asked nothing

#### Scenario: A key taken out of the policy

- **WHEN** `studio` signed `beta`'s head, and the governed branch's landed head lists no `studio`
- **THEN** an apply is refused naming `studio` and `beta`'s promoters, and the target is asked nothing

#### Scenario: A workflow whose signature names no run

- **WHEN** the head of `beta`'s chain is a `ci` move by `main`, listed by a workflow's identity, and the signer seam tells no run of its signature
- **THEN** an apply is refused naming `main`, the branch `main` and that the move was made in no run, and the target is asked nothing

#### Scenario: The same workflow on another branch

- **WHEN** the policy lists `dev-ci` among `beta`'s promoters by the identity of `ci.yml` on `refs/heads/dev`, and the head of `beta`'s chain is a `ci` move it signed in a run on `dev`
- **THEN** an apply of an installation on `beta` is refused naming `dev-ci`, the branch `main` and the run on `dev`

### Requirement: A move the policy makes counts only on the version's build record

Each check of a `ci` move SHALL count the version only where each artifact
that its index names carries a provenance of the version's landed revision by
one of the channel's promoters: by a key that the policy lists, or by a
workflow in a run on the governed branch at that revision. It SHALL be checked
once the revision's landing is checked, before the claims the policy requires.
The first artifact wanting refuses the move, naming it and why (13, 28).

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

#### Scenario: Built and moved by one computer

- **WHEN** the policy lists `studio` by a host key among `beta`'s promoters, each artifact of `0.2.0` and its notes carry `studio`'s provenance of `0.2.0`'s revision, which landed on `main`, and `timber follow 0.2.0` runs on a host that signs as `studio`
- **THEN** `beta` moves to `0.2.0` once every claim the policy requires is found

#### Scenario: Built by a computer and moved by a workflow

- **WHEN** `studio` and `main`, a workflow, are both `beta`'s promoters, `studio` made the build record of `0.2.0`, and `main` signs the move in a run on `main`
- **THEN** the move counts

#### Scenario: A computer's provenance of another revision

- **WHEN** `studio` is one of `beta`'s promoters, and the first artifact carries `studio`'s provenance of another revision alone
- **THEN** the move is refused naming the first artifact and `0.2.0`'s revision, and saying that no promoter's provenance of it is found

#### Scenario: A revision that never landed

- **WHEN** `studio` built and signed a version of a revision that is not landed on `main`, and signed a move of `beta` to it
- **THEN** an apply is refused naming the revision and `main` as not landed there, and the target is asked nothing

### Requirement: A person's move of a channel bound to no other asks the build record

Each check of a `person` move of a channel bound to no other SHALL ask the
version's build record as a move the policy makes does, through the channel's
promoters. A bound channel's SHALL ask none, since its bound channel's move
asked it.

#### Scenario: A version built on a laptop moved by a person

- **WHEN** `edge` is bound to no other, `0.2.0`'s artifacts carry provenance from `laptop`, a host key, alone, and `chuck` signs a move of `edge` to `0.2.0`
- **THEN** the move is refused naming the first artifact, the branch `main`, `0.2.0`'s revision and that no promoter's provenance made in a run is found, and nothing is appended

#### Scenario: A bound channel's move

- **WHEN** `stable` is bound to `beta`, `beta` held `0.2.0`, and `chuck` signs a move of `stable` to `0.2.0`
- **THEN** the check asks no run of `0.2.0`'s provenance, and judges it against the claims the policy requires

#### Scenario: A version that a trusted computer built

- **WHEN** `edge` is bound to no other, `studio` is one of its promoters by a host key and made the build record of `0.2.0`, and a member that may sign it signs a move of `edge` to `0.2.0`
- **THEN** the build record counts, and the version is judged against the claims the policy requires

## ADDED Requirements

### Requirement: A file is the one that its landing's signed result names

Where the landing commit of a version's revision names a signed result, a
build record SHALL count for an output only where its provenance names the
check that made it, carries the result that the commit names for that check,
by its digest, and names as its file one that the result pushed for the
output's build. A check for which the commit names none asks none, and so do
the version's notes. The test SHALL be the same for each promoter.

#### Scenario: The file of the named result

- **WHEN** the landing commit names `sha256:4be1…` for `site:release`, and `studio`'s provenance of the site names the check `site:release`, carries the signed result at `sha256:4be1…`, and names a file of that result
- **THEN** the build record counts

#### Scenario: A result that the commit does not name

- **WHEN** the same commit's version carries a provenance by `studio` that names another signed result of `site:release`
- **THEN** the move is refused naming the artifact, the branch, the revision, `site:release` and `sha256:4be1…`, and nothing is appended

#### Scenario: A file that the result does not name

- **WHEN** the provenance carries the result at `sha256:4be1…` and names a file whose digest that result does not hold
- **THEN** the move is refused naming the artifact, `site:release` and the file's digest

#### Scenario: A provenance that names no result

- **WHEN** the landing commit names a signed result, and an output's provenance names no check that made it
- **THEN** the move is refused naming the artifact and saying that its provenance names no signed result

#### Scenario: A workflow's build under the same test

- **WHEN** `main`, a workflow, made the provenance in a run on `main` at the revision, and it names a result that the commit does not name
- **THEN** the move is refused as `studio`'s is

#### Scenario: A landing that names none

- **WHEN** the landing commit names no signed result
- **THEN** no provenance is asked for one, and the version is judged as before this requirement

### Requirement: What a key signed counts only where the check reads the landing

A key proves no branch. So a `ci` move or a provenance by a key SHALL count
only where the check reads the landing of the version's revision itself. It
SHALL be refused elsewhere, naming the signer, the branch and that the landing
cannot be read there. A person's move SHALL be asked none of this
(`a-layout-counts-a-move-on-the-branch-its-sync-runs-for`,
`a-machine-that-the-policy-names-vouches-for-the-publishers-ledger`).

#### Scenario: A check of the publisher's own repository

- **WHEN** an apply runs in the repository where `0.2.0`'s revision landed, and `studio`, a host key, built and moved it
- **THEN** the move and the build record count

#### Scenario: A check that reads no landing

- **WHEN** a check that reads no landing meets the same move
- **THEN** it is refused naming `studio`, the branch `main` and that the landing cannot be read there

### Requirement: A check with no landing to read holds a file to its provenance's own result

A check that reads no landing of the version's revision, a follower's and that
of a layout which read none, SHALL count no key's provenance, and SHALL hold a
workflow's that names a signed result to it: the
provenance carries the result at that digest, and the result pushed the file
that the provenance names. A provenance that names none SHALL be asked for
none there.

#### Scenario: A result named and not carried

- **WHEN** a layout or a follower reads the provenance of `main`, a workflow, which names a signed result that it does not carry
- **THEN** the promotion counts for nothing, and the words name the artifact and the check

#### Scenario: A provenance that names none

- **WHEN** the provenance of `main`, a workflow, names no signed result
- **THEN** the promotion counts by its signer and the build record alone

### Requirement: A policy that lists no key to promote reads as before

Where no promoter of a channel is listed by a key, each refusal of a move's
run and of a build record SHALL hold the words that it held before a key could
move a channel. Where one is, a build record that no promoter made SHALL be
told as no promoter's provenance of the revision, with no word of a run.

#### Scenario: Workflows alone

- **WHEN** `beta`'s one promoter is `main`, a workflow, and the first artifact of `0.2.0` carries `laptop`'s provenance alone
- **THEN** the refusal says that the artifact has no build record made in a run on `main` at the revision, and that no promoter's provenance made in a run is found

#### Scenario: A key among the promoters

- **WHEN** `beta`'s promoters are `main` and `studio`, a host key, and the first artifact carries `laptop`'s provenance alone
- **THEN** the refusal says that the artifact has no build record of the revision, which landed on `main`, and that no promoter's provenance of it is found

### Requirement: The record of a computer's move names its key's signer

A move that a computer's key signed SHALL be recorded and told as the
policy's move by that signer, by its name in the policy, and never as a
person's or by a member. A `person` move that a key signed SHALL count for
nothing.

#### Scenario: An apply of a computer's move

- **WHEN** an apply runs `beta`'s head, which `studio`'s key signed
- **THEN** its answer says that it is the policy's move by `studio`, and names no member

#### Scenario: A key that signs a person's move

- **WHEN** `studio`, a host key that the policy lets claim a promotion, signs a move of `stable` that names `person`
- **THEN** each check refuses it, saying that a person's move is signed by a member

### Requirement: What a claim states of its executor counts for nothing by itself

Each check SHALL tell who made a move or a provenance by its signature and the
policy alone. The executor that a body states SHALL make no claim count, and
none SHALL be refused for stating an open executor, for stating none, or for
naming its signer by another name than the reader's policy does
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A claim that names a trusted executor

- **WHEN** a `ci` move signed by `laptop`, which is no promoter of `beta`, states the executor `main`
- **THEN** it is refused naming `laptop` and `beta`'s promoters

#### Scenario: A claim that says it was confined

- **WHEN** a promoter's `ci` move or provenance states a confined executor
- **THEN** it counts just where the same claim stating an open executor counts

#### Scenario: Claims made before the statement

- **WHEN** a version and its move by a promoter state no executor
- **THEN** they count as they did
