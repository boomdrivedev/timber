# followed-moves Specification

## Purpose
The check of one channel's moves from signed records alone, which a
following drive and timber's page run with no checkout, cloud or registry
of the publisher's, and which counts a move only where the publisher's own
check would.

## Requirements

### Requirement: A channel's moves are checked from what the reader is given

The check SHALL take the reader's anchors: the repository, its governed
branch, the component, the channel, Sigstore's trusted root and the
moment. Beside them it SHALL take the records: moves, policy records,
files by digest, version indexes by digest, and claims. It SHALL read
nothing else: no git, cloud, registry, file or clock
(`a-bundle-is-verified-under-a-given-root-with-no-service`).

#### Scenario: A channel whose every move counts

- **WHEN** the check is given `beta`'s two moves by main's timber workflow, the one policy record, its policy file, and each version's index and claims as the policy requires them
- **THEN** it answers both moves counted, in the order of the chain, each with its digest, version and index and the claims that met the policy

#### Scenario: Records in any order

- **WHEN** the same records are given in another order
- **THEN** the answer is the same

### Requirement: The policy is the newest policy record's

The check SHALL judge every move under the policy that the newest policy
record names, as each check of the publisher's judges under the landed
head. The newest record is the one that no other names as its
predecessor. The answer SHALL name that record's digest and its revision.

#### Scenario: A policy landed after the move

- **WHEN** `beta` moved to `0.2.0`, and a newer policy record names a policy whose `[acceptance]` requires a review that `0.2.0` does not carry
- **THEN** the move is refused naming the review, and the answer names the newer record

#### Scenario: A newer record withheld

- **WHEN** the reader is given every policy record but the newest
- **THEN** the check answers under the newest one given, and names it

### Requirement: A policy record is signed by the repository's timber workflow

The check SHALL count a policy record only where it is a `policy_landing`
claim that the repository's workflow `timber.yml` signed in a run on the
governed branch, as its certificate names the repository, the workflow
and the branch. Any other SHALL refuse the check naming the record's
digest, who may sign it and where it was made, and no move SHALL be
counted.

#### Scenario: Another repository's workflow

- **WHEN** a policy record is signed by the timber workflow of another repository
- **THEN** the check is refused naming the record's digest and the workflow that may sign it

#### Scenario: A run on another branch

- **WHEN** a policy record is signed by the repository's timber workflow in a run on `dev`, and the governed branch is `main`
- **THEN** the check is refused naming the record's digest, `main` and the run

#### Scenario: A record changed after it was signed

- **WHEN** a policy record's payload differs from the one signed by one byte
- **THEN** the check is refused naming the record's digest as given

### Requirement: The policy records form one chain without a gap

Each policy record SHALL name the record before it by digest, and the
first SHALL name none. A predecessor that is not given SHALL refuse the
check naming the missing record's digest and the record that names it.
Two records that name one predecessor, or two that name none, SHALL
refuse it naming both. No record given SHALL be answered absent, naming
the repository's policy records.

#### Scenario: A record left out of the middle

- **WHEN** the reader is given the first and the third of three policy records
- **THEN** the check is refused naming the second record's digest and the third's

#### Scenario: Two records after one

- **WHEN** two policy records name the same predecessor
- **THEN** the check is refused naming both records' digests

#### Scenario: No policy record

- **WHEN** the reader is given moves and no policy record
- **THEN** the check answers absent, naming the policy records of the repository, and counts no move

### Requirement: Each file is held to the digest its record names

The check SHALL read the policy file and each root file only as bytes
whose digest the newest policy record names. A file not given SHALL be
answered absent, naming its path and digest. A file of other bytes SHALL
be refused naming the digest expected and the digest found. A policy file
whose `[roots]` differ from the record's SHALL be refused naming the
record and the root. A record of a revision with no policy file asks no
file.

#### Scenario: The policy file missing

- **WHEN** the policy file that the newest record names is not given
- **THEN** the check answers absent, naming `.config/timber.toml` and that digest, and counts no move

#### Scenario: A file of other bytes

- **WHEN** the bytes given for the policy file's digest have another digest
- **THEN** the check is refused naming both digests

#### Scenario: A root file missing

- **WHEN** the newest record names the root `acme` and its file is not given
- **THEN** the check answers absent, naming the root file's path and digest

#### Scenario: A root the record does not name

- **WHEN** the policy file names the root `acme`, and its record names no root
- **THEN** the check is refused naming the record's digest and `acme`

### Requirement: The policy's move counts as the publisher's check counts it

A move that names `ci` SHALL count only where the checks of a move
(`move-checks`) count it under that policy: its signer and cause fit how the
channel moves, a workflow made it in a run on the governed branch, its
version has its build record, and the version carries each claim that the
policy asks of it.

#### Scenario: A manual channel

- **WHEN** `stable` is manual, and the timber workflow signed a move of it that names `ci`
- **THEN** the move is refused naming its cause and that `stable` is manual

#### Scenario: A run on another branch

- **WHEN** a `ci` move of `beta` was signed in a run on `dev`
- **THEN** it is refused naming its signer, `main` and the run

#### Scenario: A claim missing

- **WHEN** the policy requires a verdict of `cli:test`, and the version's claims given hold none
- **THEN** the move is refused naming the artifact's digest and the verdict

#### Scenario: A person's review

- **WHEN** the policy requires a review by `chuck`, a person under a root that pins a trust domain, and the version carries the review that `chuck` signed
- **THEN** the move is refused wanting that review, since the records hold no ledger that tells whose key signed it (`who-signed-is-read-from-the-key`)

#### Scenario: A computer that the policy record does not name

- **WHEN** `studio` signed the move, and the newest policy record lists no `studio`
- **THEN** it is refused naming `studio` and `beta`'s promoters

### Requirement: A person's move is refused for want of a signed head

A move that names `person` SHALL be refused, naming the move's digest and
what it lacks: a head of the publisher's store and ledger signed by a
machine that the publisher's policy names
(`a-follower-counts-a-move-only-under-a-head-that-proves-it-holds-every-record`).
A move that names no asker's kind SHALL be refused as every check refuses
it.

#### Scenario: A member's move of stable

- **WHEN** `chuck`, an approver of `stable`, signed a move of it that the publisher's check counts
- **THEN** the move is refused naming its digest and the signed head of the publisher's store and ledger that it lacks

#### Scenario: The policy's move after a person's

- **WHEN** a `ci` move of `beta` names a person's move as its predecessor, moves from where that one moved to, and every other check counts it
- **THEN** the person's move is refused, and the `ci` move counts

### Requirement: A soak is refused for want of a signed head

Where the policy asks a soak of the version, the move SHALL be refused
naming the installation and the signed head that it lacks. A failed apply
ends a soak, and no signature covers its record, so the records given
cannot show that none was left out
(`a-follower-counts-only-what-a-signature-or-an-anchored-head-proves`).

#### Scenario: A channel that moves on a soak

- **WHEN** `stable` moves by itself once `production` ran the version for a day, and the timber workflow signed the move
- **THEN** the move is refused naming `production` and the signed head that it lacks

### Requirement: A required check is refused for want of a signed head

Where the channel's policy requires a check of the version, the move
SHALL be refused naming the check and the signed head that it lacks. A
failure at the version's revision leaves the check unmet, and the
publisher's heads do not cover check results, so the results given cannot
show that none was left out
(`a-follower-counts-only-what-a-signature-or-an-anchored-head-proves`).

#### Scenario: A channel that requires a check

- **WHEN** `stable` requires the check `cli:test-tools`, and the timber workflow signed a move of it
- **THEN** the move is refused naming `cli:test-tools` and saying that the publisher's heads do not cover its results

#### Scenario: A channel that requires none

- **WHEN** `stable` requires no check, and every other check counts its move
- **THEN** the move counts

### Requirement: Moves are ordered by the predecessor each one names

The check SHALL order the moves by the predecessor that each one's signed
claim names, never by the order given or by a time. A move whose
predecessor is not given SHALL be refused naming the missing move's
digest. Two moves that name one predecessor SHALL refuse the whole check
naming both. Each other move SHALL be answered on its own.

#### Scenario: A move left out

- **WHEN** the reader is given the first and the third of three moves of `beta`
- **THEN** the third is refused naming the second's digest, and the first is answered on its own

#### Scenario: Two moves after one

- **WHEN** two moves of `beta` name one predecessor
- **THEN** the check is refused naming both moves' digests

### Requirement: A move given that is none of the channel's is named

A move given whose envelope holds no promotion of timber's form, or a
promotion of a channel that is neither the one checked nor one that it is
bound to, SHALL be answered refused or unreadable naming its digest, and
SHALL be no part of any chain.

#### Scenario: Another channel's move

- **WHEN** a move of `edge` is given beside `beta`'s
- **THEN** it is refused naming its digest, `edge` and `beta`, and `beta`'s moves are answered as they are without it

#### Scenario: An envelope of no promotion

- **WHEN** a provenance is given among the moves
- **THEN** it is unreadable naming its digest

### Requirement: A bound channel's version was moved by a move that counts

Where the policy binds the channel to another, a move of it SHALL count
only where a move of the bound channel to the same index is given and
counts under this same check. Where one is given and does not count, the
refusal SHALL name that move's digest and why. Where none is given, the
refusal SHALL name the bound channel and the version's index.

#### Scenario: A bound channel that held the version

- **WHEN** `stable` is auto and bound to `beta`, and each channel's move to `0.2.0` is by the timber workflow and satisfies the policy
- **THEN** `stable`'s move counts

#### Scenario: The bound channel's move missing

- **WHEN** no move of `beta` to `0.2.0`'s index is given
- **THEN** `stable`'s move is refused naming `beta` and that index

#### Scenario: The bound channel's move forged

- **WHEN** the move of `beta` to `0.2.0` given is signed by a key that the policy does not name
- **THEN** `stable`'s move is refused naming the digest of `beta`'s move and its signer

### Requirement: A version's index and claims are held to what is signed

The check SHALL read a version's index only as bytes whose digest is the
one that the signed move names: absent naming the digest where it is not
given, and refused naming both digests where the bytes have another. It
SHALL count a claim only of the digest that the claim's own signed payload
names as its subject.

#### Scenario: An index missing

- **WHEN** the index that a move names is not given
- **THEN** the move is answered absent, naming the index's digest

#### Scenario: Another version's claims

- **WHEN** the only provenance given names an artifact of `0.1.0` as its subject, and the move is to `0.2.0`
- **THEN** the move is refused naming `0.2.0`'s first artifact as lacking its build record

### Requirement: A key service's claim is unreadable without the service

A claim that only a key service could tell SHALL make the move
unreadable, naming the key, since the check reaches no service
(`the-key-service-signer-takes-a-p-256-key-by-its-arn`).

#### Scenario: A workflow's claim beside a KMS key

- **WHEN** the policy requires a verdict by `gate`, listed by a KMS key's ARN, or by `forge`, a workflow, and the version carries the one that `forge` signed
- **THEN** the verdict counts, and no key is named

#### Scenario: A verdict under a KMS key

- **WHEN** the policy requires a verdict by `gate`, listed by a KMS key's ARN, and the version carries one that `gate` signed
- **THEN** the move is unreadable naming `gate` and the ARN

### Requirement: A follower counts no move that the publisher refuses

For the same moves, policy and version claims, the check SHALL count no
move that the publisher's check of it at the same head refuses. It SHALL
count each `ci` move that the publisher's check counts, unless the move
rests on a soak, a key service, or a bound channel's move that this check
refuses (`a-follower-counts-a-followed-move-only-where-the-publishers-check-would`).

#### Scenario: The same answer from both

- **WHEN** a `ci` move is checked by an apply in the publishing repository and from its records alone, once with every claim, and once with each check failing in turn
- **THEN** both count it, or both refuse it for the same reason

### Requirement: A followed channel reads in either form

The check SHALL read each move, policy record, index and claim that it is
given in the form of before and in the form that stays, and SHALL count
the two alike, but for a claim that names no repository after one that does
(`verify-answers-a-claim-signed-under-timbers-old-type`).

#### Scenario: A channel that changes form

- **WHEN** a channel's first policy record, move, index and claims are in the form of before, and its second ones in the form that stays
- **THEN** both moves count, oldest first

#### Scenario: An index with an annotation missing

- **WHEN** an index of the type `application/vnd.timber.index.v1` names no `dev.timber.component`
- **THEN** it is unreadable, naming that annotation

### Requirement: A follower refuses what a computer's key signed

A follower holds no history of the publisher's branch, and a key proves none.
So a move or a provenance by a key SHALL count for nothing there, and the
refusal SHALL name its signer, the branch and that the landing cannot be read
(`a-machine-that-the-policy-names-vouches-for-the-publishers-ledger`).

#### Scenario: A computer's move

- **WHEN** the newest policy record lists `studio` by a host key among `beta`'s promoters, and `studio` signed the `ci` move and the provenance of each artifact at the version's revision
- **THEN** the follower refuses the move naming `studio`, `main` and that the landing cannot be read there, and an apply in the publisher's own repository counts it

#### Scenario: A version that a computer built and a workflow moved

- **WHEN** the newest policy record lists `studio`, by a host key, and `main`, a workflow, among `beta`'s promoters, `main` signed the `ci` move in a run on `main`, and `studio` alone made the provenance of the first artifact
- **THEN** the follower refuses the move naming that artifact, `studio` and that the landing cannot be read there

### Requirement: A follower holds each claim to what its reader follows

The check SHALL count a move, a policy record and a version's claim only
where it names the address of the reader's own repository at the forge whose
workflow it is told by, and the component followed. An earlier address SHALL
be refused for want of a signed head, naming it, since no signature shows
that the repository had it.

#### Scenario: Another repository's move

- **WHEN** the reader follows `acme/shop`, and a move given for `beta` names `https://github.com/acme/site`
- **THEN** the move is refused, naming both repositories

#### Scenario: A move from before a rename

- **WHEN** the reader follows `acme/store`, and the chain's first move names `https://github.com/acme/shop`
- **THEN** that move is refused for want of a signed head, naming that address

### Requirement: A follower counts a move without the names by its chain

The check SHALL count a move or a policy record that names no repository only
where no record before it in its chain names one. The chain's own signed
predecessors SHALL give the order.

#### Scenario: A chain that goes on

- **WHEN** the first two moves given name no repository, and the third names the one followed
- **THEN** all three count

#### Scenario: One after the names

- **WHEN** a move that names no repository follows one that does
- **THEN** it is refused, saying that it names no repository

### Requirement: A follower counts a version's old claims by an old move

The check SHALL count a version's claim that names no repository only where a
move to that version, in the chain, comes before the first move that names
one. Otherwise it SHALL refuse the move for want of a signed head, since what
the publisher's store took first is not shown.

#### Scenario: Back to an old version

- **WHEN** a channel's first move, without the names, is to `0.1.0`, its second, with them, to `0.2.0`, and its third back to `0.1.0`, whose claims name no repository
- **THEN** all three count

#### Scenario: An old version first moved to late

- **WHEN** a move that names its repository is to a version whose claims name none, and no earlier move is to it
- **THEN** it is refused for want of a signed head
