# move-checks Specification

## Purpose
The one judgment each check of a move makes, for the policy's move
(`timber follow`), a person's move (`timber promote`) and each apply:
the version resolved and judged, artifact by artifact, against the
claims each version requires and then the channel's own; the move's
signer for its kind of move; and the index it moves from
(`a-channel-move-is-signed-by-whoever-makes-it`).

## Requirements

### Requirement: A check finds the version's index by its record first

The check of the policy's move on a publish, and of a person's move when
it is asked, SHALL take the version's index and store from its record
(`version-stores`) before it reads anything of the version, and SHALL
name that index in its answer (core.4). A move on reports, a signed move
recorded and an apply SHALL judge the index that the reports, the move
or the head names, in the store its record names, resolving no name
(core.50).

#### Scenario: The policy's move resolves the name first

- **WHEN** `timber follow 0.2.0` runs in a repository whose drive store records `0.2.0` at index `D` in the store `first`
- **THEN** its answer names `D`, `D` is read in `first`, and nothing of the version is read before its record

#### Scenario: A version never offered

- **WHEN** `timber promote 0.9.0 --to stable` runs for the drive `local`, its drive store holds no record of `0.9.0`, and the bound store holds no name `v0.9.0`
- **THEN** the answer is absent from the store, naming the version's tag, and nothing is asked to be signed or appended

#### Scenario: An apply judges the head's index

- **WHEN** the head of `stable`'s chain moved it to index `D`, whose record names the store `first`, and an installation on `stable` is applied
- **THEN** the apply judges `D` in `first`, and no store is asked to resolve a name

#### Scenario: A signed move judges the index it names

- **WHEN** `timber promote --signed` is given a move of `stable` to `0.2.0`'s index `D`, which a member signed, and `D`'s record names the store `first`
- **THEN** the record judges `D` in `first`, and no store is asked to resolve a name

### Requirement: A check reads the channel's policy at the governed branch's landed head

Each check SHALL read the channel's policy, its own claims among it, at
the head of the governed branch as the landing seam lands it at the
moment of the check, never from a checkout (65, core.22,
`the-policy-is-read-from-a-landed-revision`). It SHALL name that
revision in its answer. A branch head the landing has not landed SHALL
refuse the check naming the branch and the revision, before anything of
the policy is read.

#### Scenario: A policy landed after the publish binds the policy's move

- **WHEN** `0.2.0` is published at one revision, the branch then lands a revision whose policy for `beta` requires a review `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` is refused naming the review, and the answer names the later revision as the one the channel's policy was read at

#### Scenario: A policy landed after the move binds each apply

- **WHEN** `stable` moved to `0.2.0`, and the branch then lands a revision whose policy for `stable` requires a review `0.2.0` does not carry
- **THEN** an apply of an installation on `stable` is refused naming the review, and the target is asked to apply nothing

#### Scenario: A branch head the landing has not landed

- **WHEN** the branch's head is a revision the landing seam says the branch has not landed
- **THEN** the check is refused naming the branch and the revision, nothing is read of the policy, and nothing is signed or appended

### Requirement: A check judges a landed revision's version by its claims alone

A check SHALL check that the landing landed, on the governed branch,
the revision the version's tag names, and SHALL judge the version by
the claims attached, the landing and the policy alone: it never
rebuilds, never reads an artifact's bytes, and asks nothing else whether
the version counts (29).

#### Scenario: A version whose revision did not land

- **WHEN** the version's tag names a revision the branch has not landed
- **THEN** the move is refused naming the branch and that revision, and nothing is signed, appended or attached

#### Scenario: No bytes are read

- **WHEN** a check judges a version
- **THEN** the store is asked to read the index and the claims attached to each digest, and never the bytes of an artifact

### Requirement: Each artifact is judged against the claims each version requires, then the channel's

For each artifact the index names, in order, a check SHALL take first
the claims each version requires, `[acceptance]`'s `require`, then the
channel's own required claims, each in the policy's order, those the
policy asks of artifacts made the artifact's way (134). Each is
satisfied only by a claim on the artifact or the index naming the
version's revision, whose maker the signer seam tells is a signer the
required claim names, within its reach (9, 13, 80, 116, core.7).

#### Scenario: Every required claim found

- **WHEN** the claims each version requires are provenance from `host` and a verdict of `test` from `landing`, `beta` requires nothing more, and each artifact carries provenance from `host` holding a passing `test` verdict from `landing` for its build
- **THEN** the check of `beta`'s move counts the version, and the move names the claims that satisfied the policy

#### Scenario: The claims each version requires come first

- **WHEN** the claims each version requires are provenance from `host`, `stable` requires a rebuild by `box`, and the version's first artifact carries neither
- **THEN** the move is refused naming the first artifact and the required provenance, never the rebuild

#### Scenario: A hand-declared channel asks the claims each version requires

- **WHEN** `[channels.edge]` requires only a review, which the version carries, the claims each version requires are provenance from `host`, and the version's notes carry no provenance
- **THEN** a promotion of `edge` is refused naming the notes and the required provenance

#### Scenario: A claim from a signer the policy does not name

- **WHEN** the claims each version requires are a verdict of `test` from `landing`, and the verdict each artifact carries was signed by a signer the policy does not name
- **THEN** the move is refused naming the required verdict and the first artifact, and the unnamed signer's claim stays attached

#### Scenario: A claim beyond its signer's reach

- **WHEN** a signer the policy lets claim only provenance made a verdict of `test`
- **THEN** that verdict does not count, and the move is refused naming the required verdict

#### Scenario: A claim about another revision

- **WHEN** an artifact carries a provenance from the named signer that names a revision other than the version's
- **THEN** it does not count, and the move is refused naming the required provenance

#### Scenario: A claim asked of built artifacts alone

- **WHEN** the claims each version requires are provenance from `host` of every artifact and a verdict of `test` from `landing` of built artifacts alone, and the version's index names two outputs, each with `host`'s provenance holding a passing `test` verdict for its build, and its notes, with `host`'s provenance naming no build and carrying no verdict
- **THEN** the version is counted, and the move names the notes' provenance among the claims that satisfied the policy and no verdict of the notes

#### Scenario: beta moves with notes that carry no rebuild

- **WHEN** `timber follow` judges a version whose notes are rendered, and `beta` requires a rebuild of built artifacts alone, which each output carries
- **THEN** `beta` moves to the version's index

#### Scenario: beta held for an output's rebuild

- **WHEN** the same version's first output carries no rebuild
- **THEN** `beta` does not move, and the answer for `beta` is refused naming the first output and the required rebuild

### Requirement: An artifact's making is told by its publisher's provenance

A check SHALL judge an artifact as rendered when provenance attached to
it, naming the version's revision, counts through a signer the claims
each version requires name for a provenance (core.7), and each that so
counts is of timber's build type for notes (13, 134). Every other artifact SHALL be judged
as built. A check SHALL tell each artifact's making once, before any
claim is counted, from the claims attached and the policy alone (29).

#### Scenario: The notes judged as rendered

- **WHEN** a version's notes carry `host`'s provenance of the build type `https://timber.dev/build/notes/v1`, and the claims each version requires are provenance from `host`
- **THEN** the notes are judged against the claims asked of every artifact alone

#### Scenario: A notes' provenance from a signer the policy does not name

- **WHEN** the only provenance of the notes' build type that an artifact carries was made by a signer the claims each version requires name for no provenance
- **THEN** the artifact is judged as built, and the move is refused naming the artifact and the first required claim it lacks

#### Scenario: An output's provenance names its build

- **WHEN** an output's artifact carries `host`'s provenance naming its build identity
- **THEN** it is judged as built, and a verdict asked of built artifacts is asked of it

#### Scenario: A policy that asks no provenance

- **WHEN** the claims each version requires are only a verdict of `test`, and the version's notes carry no verdict
- **THEN** the notes are judged as built, and the move is refused naming the notes and the required verdict

### Requirement: A rendered artifact still needs the claims asked of every artifact

A rendered artifact SHALL be refused, and with it the whole version
(28), where a claim the policy asks of every artifact, among the claims
each version requires or the channel's own, is wanting for it, the
refusal naming the rendered artifact, the claim found wanting and why,
in the form any artifact's refusal takes (58).

#### Scenario: The outputs' claims count and the notes' provenance does not

- **WHEN** the claims each version requires are provenance from `host` of every artifact, each output carries it, and the store answers no claim of the notes
- **THEN** the move is refused naming the notes, the required provenance and that it is missing, and nothing is signed or appended

#### Scenario: The outputs' verdict wanting

- **WHEN** the claims each version requires are a verdict of `test` of built artifacts alone, the notes carry `host`'s provenance of the notes' build type, and the second output carries no `test` verdict
- **THEN** the move is refused naming the second output and the required verdict, never the notes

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

### Requirement: A version is counted or refused whole

A check SHALL answer one verdict for the whole version: counted, where it
meets every required check and every artifact satisfies every required
claim; or refused, naming each required check not met or, where all are
met, the first artifact found wanting in the index's order, its first
wanting claim in the policy's order, and why (28, 58). A seam that cannot
be read SHALL be answered unreadable naming what, with its own words,
never as a refusal (58, 59).

#### Scenario: One artifact wanting refuses the version

- **WHEN** a version names two artifacts and the second carries no provenance
- **THEN** the move is refused naming the second artifact and the required provenance, and nothing is signed, appended or attached

#### Scenario: A store that cannot be read

- **WHEN** the store cannot read the claims of an artifact
- **THEN** the answer is unreadable from the store naming that digest, with the store's own words, and is no refusal

#### Scenario: Two checks not met

- **WHEN** a version meets neither of the two checks `stable` requires, and its second artifact carries no provenance
- **THEN** the move is refused naming both checks and no artifact

### Requirement: An independent rebuild is counted, never made

A required rebuild claim SHALL count only where its maker is a signer
other than the one whose provenance the artifact carries and the claim
says the digests matched; no check SHALL make a rebuild
(30).

#### Scenario: A rebuild by the offering host

- **WHEN** the policy requires a rebuild, and the only rebuild claim on an artifact was made by the signer that made its provenance
- **THEN** it does not count, and the move is refused naming the required rebuild

#### Scenario: A rebuild that did not match

- **WHEN** a second signer's rebuild claim on an artifact says the digests did not match
- **THEN** it does not count, and the move is refused naming the required rebuild

### Requirement: A verdict counts only carried in the artifact's provenance

A verdict SHALL count toward a required claim only carried in the
artifact's provenance, for the check and build required (9, 13).

#### Scenario: A verdict for another build

- **WHEN** the claims each version requires are a verdict of `test` from `landing`, and an artifact's provenance from `host` holds a passing `test` verdict from `landing` for a build other than the artifact's
- **THEN** that verdict does not count, and the move is refused naming the required verdict and the artifact

### Requirement: A check writes nothing, and timber signs no acceptance

A check SHALL sign, attach, put and move nothing: a move writes only its
own promotion once its check counts the version, and a refused move only
the refusal's record. Nothing SHALL record that a version carries every
claim the policy requires
(`timber-signs-under-the-public-catalogue-of-claim-kinds`).

#### Scenario: S3, the bytes the ones offered

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** the index holds one more claim, `beta`'s promotion; every artifact's claims are as they were; the index and every artifact resolve to the digests the publish answered; and the store was asked for no put

#### Scenario: S5, a refused version stays offered

- **WHEN** the check of `beta`'s move refuses `0.2.0`
- **THEN** the store was asked for no write, and `0.2.0` still reads by its digest with exactly the claims it was offered with

### Requirement: A move's signer is one the channel's policy names for its kind

Each check SHALL count a move only where its signer is on the list the
channel's policy names for its kind, else refuse it naming both (9,
`a-channel-move-is-signed-by-whoever-makes-it`): for `ci`, an auto
channel's promoters, its cause a publish, reports where an `after`
makes it, or requirements where it moves on them; for `person`, the
members that may claim a promotion, none where it names teams, never of
a channel an `after` makes.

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

#### Scenario: The policy's move on requirements of an auto channel bound to another

- **WHEN** `stable` is auto and bound to `beta`, and the head of its chain is a move naming `ci` with requirements as its cause, signed by one of `stable`'s promoters
- **THEN** the check of the move's signer counts it, and the check goes on to where it moves from

#### Scenario: A move on requirements of a channel bound to none

- **WHEN** `beta` is auto and bound to no channel, and the head of its chain is a move naming `ci` with requirements as its cause
- **THEN** an apply of an installation on `beta` is refused naming the cause and that `beta` moves on a publish, and the target is asked to apply nothing

### Requirement: A move's claim names its asker's kind

Each move's promotion claim SHALL name its asker's kind: `ci` for the
policy's move, with its cause, the publish by the version's revision and
the index its name resolved to, or the reports by their digests;
`person` for a person's move, which its ask writes and its member signs,
with no cause (`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).
A statement naming no asker's kind SHALL read as no promotion.

#### Scenario: The policy's move on a publish

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** `beta`'s promotion names `ci` as its asker's kind and, as its cause, the publish, naming `0.2.0`'s revision and its index

#### Scenario: The policy's move on reports

- **WHEN** `timber follow` moves `second` on `first`'s report
- **THEN** `second`'s promotion names `ci` as its asker's kind and, as its cause, the reports, naming the digest of `first`'s report

#### Scenario: A person's move

- **WHEN** `timber promote 0.2.0 --to stable` asks a move of `stable`, `chuck` signs it, and `timber promote --signed` records it
- **THEN** `stable`'s promotion names `person` as its asker's kind and no cause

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

A move signed by a key that the policy does not name for its kind SHALL never
count, and a workflow's move SHALL count only from a run on the governed
branch. So a host that holds only an offering credential can offer and attach
claims, and no move that it signs counts. What it offered stays unmoved and
attributable to the signer that made its provenance (9, S9,
`offering-is-never-trusting`).

#### Scenario: A thief's promotion at the head

- **WHEN** a build host's key, which the policy lets claim provenance alone, signs a promotion of `beta` naming `ci`, and that promotion is the head of `beta`'s chain
- **THEN** an apply of an installation on `beta` is refused naming the build host's signer and `beta`'s promoters, and the target is asked to apply nothing

#### Scenario: A thief's promotion on the index

- **WHEN** a build host's key signs a promotion claim and attaches it to an offered index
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

### Requirement: A move is told before it is appended

`timber follow` SHALL tell each move it signs, and `timber promote
--signed` the move a member signed that it is given, through the signer
seam, through the list its kind names, with its run where its kind is
`ci`, before the drive store is asked to append it. A move that would not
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
- **THEN** the move is told through `stable`'s approvers before the drive store is asked to append it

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

### Requirement: Only the bound channel's moves that count open a channel

A move of a channel that is bound to another SHALL count only by a move of
the bound channel that counts itself: by its signer, its run, its key and the
version it moved from, and a person's move only once it counts for good
(`act-standing`). A bound channel's move whose standing the host cannot read
SHALL make the check unreadable. `timber verify`, `timber status`, an apply and the move itself
SHALL count the bound channel's moves alike, and SHALL ask no build record of
them.

#### Scenario: A move of beta that does not count

- **WHEN** `stable` is bound to `beta`, and the one move of `beta` to `0.3.0` was signed by no promoter of `beta`
- **THEN** a move of `stable` to `0.3.0` is refused naming that move of `beta` and why it does not count, and `timber status` counts it for nothing

#### Scenario: A person's move of beta that waits

- **WHEN** `stable` is bound to `beta`, and the one move of `beta` to `0.3.0` is `chuck`'s, which no head in the ledger holds
- **THEN** a move of `stable` to `0.3.0` is refused naming that move of `beta` and that it waits, and it counts once a head that holds `chuck`'s move is in the ledger

### Requirement: A follower holds each move of a bound channel to the whole check

A follower SHALL hold each move of the bound channel to the whole check of a
move, the build record of a policy's move among it
(`a-policys-move-counts-only-for-a-version-that-landed-on-its-branch`).

#### Scenario: A move of beta to a version that no promoter built

- **WHEN** a follower checks a policy's move of `stable`, bound to `beta`, to `0.3.0`, and no promoter of `beta` made the build record of `0.3.0`
- **THEN** the move of `beta` counts for nothing, and `stable`'s is refused naming it and why

### Requirement: A recorded head reads the bound channel's policy at the revision it names

An apply of a channel that is bound to another, and `timber status`, SHALL
read the bound channel's policy, its promoters among it, at the revision that
the channel's head names, so a change of the bound channel's promoters stops
no apply of what the channel holds. A new move, a move back among them, SHALL
read it at the landed head
(`each-check-of-a-move-works-out-the-acceptance`,
`each-apply-checks-the-whole-move-it-runs`).

#### Scenario: A promoter of beta is renamed

- **WHEN** `stable` is bound to `beta` and is at `0.2.0`, `studio` moved `beta` to it, and the policy at the landed head lists `studio-2` in `studio`'s place
- **THEN** an apply of an installation on `stable` hands the target `0.2.0`

#### Scenario: A move back to what a dropped promoter moved

- **WHEN** `stable` is bound to `beta`, `studio` moved `beta` to `0.1.0`, the landed head lists no `studio`, and `chuck` moves `stable` back to `0.1.0`
- **THEN** the move is refused naming `studio` and the lines that list it again under `[signers.studio]`, and nothing is appended

#### Scenario: A move back to what a dropped person moved

- **WHEN** `stable` is bound to `beta`, `alice`, a person listed under `acme`, moved `beta` to `0.1.0`, `alice` is no counted approver at the landed head, which does not list `alice`, and `chuck` moves `stable` back to `0.1.0`
- **THEN** the move is refused naming `alice` and `key = "<principal id>@acme"`, the line that lists `alice` again, and nothing is appended

#### Scenario: A move back to what a dropped promoter built

- **WHEN** `beta` is bound to no other, `runner` built `0.1.0`, `beta` held it, the landed head lists no `runner`, and `chuck` moves `beta` back to `0.1.0`
- **THEN** the move is refused naming the artifact, `runner` and the lines that list it again, and nothing is appended

### Requirement: A listing that has ended signs no new move

A new move by a signer whose listing has ended, as an `ssh` line past its
`valid-before` has, SHALL be refused naming the signer. A move that it signed
before SHALL count still (`a-lapsed-signers-signature-is-made-and-expired`).

#### Scenario: A line past its end

- **WHEN** `laptop`'s `ssh` line names a `valid-before` that has passed, and `laptop` runs `timber follow 0.2.0`
- **THEN** `beta` is refused naming `laptop`, and nothing is appended

### Requirement: Every check reads a move as a whole promotion

Each check of a move SHALL be unreadable, naming the claim, where the
claim that it reads as a move holds no promotion of timber's form, one that
names no asker's kind among them: an apply of a channel's head, and the walk
of a chain the drive store lacks by `timber follow` or `timber promote`. A
layout SHALL admit no version by such a claim
(`offering-is-never-trusting`, `a-channel-move-is-signed-by-whoever-makes-it`).
No check SHALL ask the signer seam to verify it.

#### Scenario: A head that is no promotion

- **WHEN** the head of `stable`'s chain is a statement of the promotion's type that names no asker's kind
- **THEN** an apply of an installation on `stable` is unreadable, naming that claim, and the signer seam was asked to verify nothing of it

### Requirement: A person's move counts only through a member's signature

Each check SHALL count a `person` move only where the signer seam tells
its signature as made by a member whose key the ledger of a domain that
the policy pins holds, and SHALL refuse one made by a host key, a key
service's key or a workflow identity, naming its signer and the channel,
whatever list the signer is on (`only-the-gate-accepts-or-promotes`,
`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member's move of stable

- **WHEN** the head of `stable`'s chain is a `person` move that `chuck`, a member under `acme` that may sign a person's move of `stable`, signed and which counts for good, and every other check counts
- **THEN** an apply of an installation on `stable` hands the target the head's version, and names `chuck` and the member `sha256:7c2f…` as who asked

#### Scenario: A person's move that a host key signed

- **WHEN** the head of `stable`'s chain is a `person` move made by `desk`, a signer the policy lists by a host key
- **THEN** an apply of an installation on `stable` is refused naming `desk` and `stable`, saying a person's move is signed by a member, and the target is asked nothing

### Requirement: A person's move of a channel bound to no other asks the build record

Each check of a `person` move of a channel bound to no other SHALL ask the
version's build record as a move the policy makes does, through the channel's
promoters. A bound channel's SHALL ask none: it rests on the person's
signature and on the version that the bound channel held.

#### Scenario: A version built on a laptop moved by a person

- **WHEN** `edge` is bound to no other, `0.2.0`'s artifacts carry provenance from `laptop`, a host key, alone, and `chuck` signs a move of `edge` to `0.2.0`
- **THEN** the move is refused naming the first artifact, the branch `main`, `0.2.0`'s revision and that no promoter's provenance made in a run is found, and nothing is appended

#### Scenario: A bound channel's move

- **WHEN** `stable` is bound to `beta`, `beta` held `0.2.0`, and `chuck` signs a move of `stable` to `0.2.0`
- **THEN** the check asks no run of `0.2.0`'s provenance, and judges it against the claims the policy requires

#### Scenario: A version that a trusted computer built

- **WHEN** `edge` is bound to no other, `studio` is one of its promoters by a host key and made the build record of `0.2.0`, and a member that may sign it signs a move of `edge` to `0.2.0`
- **THEN** the build record counts, and the version is judged against the claims the policy requires

### Requirement: A signed move recorded is a person's

A signed move given to be recorded SHALL name `person` as its asker's
kind. One naming another kind SHALL be refused naming the kind it names and
saying a signed move recorded is a person's, and nothing SHALL be appended.

#### Scenario: A signed move of the policy's kind

- **WHEN** `timber promote --signed` is given a move naming `ci` as its asker's kind, which `chuck` signed
- **THEN** it is refused naming `ci`, saying a signed move recorded is a person's, and nothing is appended

#### Scenario: A signed statement that names no kind

- **WHEN** `timber promote --signed` is given a statement of the promotion's type naming no asker's kind, which `chuck` signed
- **THEN** it is unreadable, saying that it holds no promotion claim of timber's form, and nothing is appended

### Requirement: A layout's admission counts a promotion through the checks of a move

A layout's admission of a version by a promotion SHALL count the
promotion through the same tests of its member, its run and its
version's build record that each check of a move makes, given the
layout's governed branch and the signers its required claim names in
place of the channel's lists, so a promotion counts, and is refused in
words, alike at an apply and at a layout
(`a-given-layout-admits-what-a-counted-move-reached`,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: One move made on another branch, met by an apply and a layout

- **WHEN** `beta`'s head is a `ci` move signed by `main`, one of `beta`'s promoters, in a run on `dev`, and the same promotion is the one by which the given layout of a consumer whose file names `main` for promotion, synced for `main`, admits its version
- **THEN** each apply of `beta`'s head is refused naming `main`, the branch `main` and the run on `dev`, and the layout refuses the version naming the promotion as the claim found wanting, its words holding the apply's refusal

#### Scenario: One version without its build record, met by a move and a layout

- **WHEN** `0.2.0`'s notes carry `laptop`'s provenance alone, `timber follow 0.2.0` runs in a run of main's workflow on `main`, and a promotion of `beta` to `0.2.0` by `main`, made in a run on `main`, is the one by which a consumer's layout synced for `main` admits it
- **THEN** `beta` is refused naming the notes, the branch `main` and `0.2.0`'s revision, and the layout refuses the version naming the promotion as the claim found wanting, its words naming the notes, the branch `main` and the same revision

### Requirement: A person's move counts through the counted approvers

Each check SHALL take the approvers of a person's move from the channel's
counted policy. It SHALL take every other list of who signs a move, the
promoters among them, and the channel's own claims from the policy at
the landed head. So a change of the approvers that waits for a signature
widens no list
(`a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it`,
`a-channels-line-narrows-who-asks-and-never-widens-who-signs`).

#### Scenario: A person's move by an approver of the head alone

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `alice` signed
- **THEN** an apply of an installation on `stable` is refused, naming `alice`, `chuck` as who may sign and the head's revision as the change that waits, and the target is asked nothing

#### Scenario: A person's move by a counted approver while a change waits

- **WHEN** `stable`'s counted approver is `chuck`, the head adds `alice` with no signed policy over it, and the head of `stable`'s chain is a move `chuck` signed that every other check counts
- **THEN** an apply of an installation on `stable` hands the target the head's version, and its answer names the change that waits

#### Scenario: The policy's move while a change waits

- **WHEN** `stable`'s change of approvers waits, and `beta`'s head is the policy's move `main` signed, one of the promoters at the landed head
- **THEN** `beta`'s move is counted through the promoters at the landed head, and no change that waits is named for it

### Requirement: A required test counts only a passed test of its suite and installation

A test claim SHALL count toward a required test only where its body
says the test passed, and, where the requirement names a suite, names
that suite, and, where it names an installation, names that
installation; a test that failed, of another suite or on another
installation, or whose body is not a test's, SHALL count for none
(`stable-moves-once-every-requirement-of-its-policy-holds`).

#### Scenario: e2e passed on staging

- **WHEN** `stable` requires a test of `e2e` on `staging` by `qa`, and the version's index carries a test `qa` signed of `e2e` on `staging` that passed
- **THEN** the check counts the requirement, naming that test among the claims that satisfied the policy

#### Scenario: e2e failed on staging

- **WHEN** the index carries only a test `qa` signed of `e2e` on `staging` that failed
- **THEN** the move is refused naming the required test of `e2e` on `staging`

#### Scenario: A suite passed on another installation

- **WHEN** the index carries only a test `qa` signed of `e2e` on `qa-eu` that passed
- **THEN** the move is refused naming the required test of `e2e` on `staging`

#### Scenario: A test with no body of a test

- **WHEN** `[acceptance]` requires a test by `qa`, and the index carries a test `qa` signed whose body says nothing of a result
- **THEN** the move is refused naming the required test

### Requirement: A soak holds once its installation ran the version, or a later one, for its soak time

A required soak of an installation SHALL count for a version as of a
moment where the installation's counted reports name the version or a
later one, by its semantic version, and the first such report since the
installation's last failed apply and last move back converged at least
the soak time before that moment, as its target told it
(`a-soak-counts-the-versions-after-it`). That report SHALL be the claim
that met the soak.

#### Scenario: A busy staging

- **WHEN** `stable` requires a soak of `staging` for `48h`, and `staging` reported `1.4.1` converged Monday 09:00, `1.4.2` Tuesday 09:00 and `1.4.3` Wednesday 09:00
- **THEN** as of Wednesday 09:00 the soak of `1.4.1` holds, met by the report of `1.4.1`, and the soak of `1.4.2` does not

#### Scenario: A version staging never ran

- **WHEN** `staging`'s counted reports name `1.4.1` alone, and a check judges `1.4.2` against a soak of `staging`
- **THEN** the soak of `1.4.2` is wanting, naming `staging` and that it reported no `1.4.2` or later

#### Scenario: A report its signer may not make

- **WHEN** `staging`'s only report of `1.4.1` is signed by a signer whose kinds lack `report`
- **THEN** the soak of `1.4.1` is wanting, as no report of `staging` counts

### Requirement: A failed apply or a move back ends each soak on its installation

A refusal of the act `apply` that its target gave, naming the
installation and its component, SHALL be a failed apply, and a
promotion in the chain of the channel the installation follows to a
version older than the one it moves from SHALL be a move back. Each
SHALL end every soak on that installation from its moment, and the
next counted report SHALL start the soak of each version up to the one
it names (`a-soak-counts-the-versions-after-it`).

#### Scenario: A failed apply on staging

- **WHEN** `staging` reported `1.4.1` converged Monday 09:00, its target refused the apply of `1.4.2` Tuesday 08:00, and it reported `1.4.2` converged Tuesday 10:00
- **THEN** as of Wednesday 09:00 the soak of `1.4.1` for `48h` is wanting, having run from Tuesday 10:00

#### Scenario: beta moved back

- **WHEN** `staging` follows `beta`, reported `1.4.2` converged Monday 09:00, and `beta` is moved back from `1.4.2` to `1.4.1` Tuesday 09:00, which `staging` reports converged Tuesday 09:30
- **THEN** as of Wednesday 09:00 the soak of `1.4.1` for `24h` is wanting, having run from Tuesday 09:30

#### Scenario: A refusal the check gave

- **WHEN** an apply of `staging` is refused because the policy names no signer of the head of `beta`'s chain, and its target is asked nothing
- **THEN** no soak on `staging` ends

### Requirement: Each check judges a test and a soak as of the move's moment

The check of the policy's move SHALL judge each required test and soak
as of the moment it signs, and the check of a person's move or of an
apply as of the moment the promotion names, reading only reports,
refusals and promotions recorded by then, so a later failed apply never
undoes a move that counted. The policy's move SHALL read them from the
drive store's source; any other check MAY read them as last read.

#### Scenario: An apply after a failed apply

- **WHEN** `stable` moved to `1.4.1` on a soak of `staging` that held, `staging`'s target then refused an apply, and an installation on `stable` is applied
- **THEN** the apply's check counts the soak as of the move's moment, and the target is asked to apply `1.4.1`

#### Scenario: The policy's move on reports as last read

- **WHEN** `timber follow` judges a soak of `staging` while the drive store answers `staging`'s reports as last read
- **THEN** the soak is unreadable naming the drive store, and the channel does not move

### Requirement: A person's move back asks for their approval alone

The check of a person's move to a version that the channel held before, older
or newer than the one that it is at, SHALL ask for the approval that signs the
move and for the version's own proof: its build record and the claims that each
version requires. It SHALL ask for no other claim of the channel's own, its
suites, checks and soaks among them
(`stable-moves-once-every-requirement-of-its-policy-holds@b8d4b320848e`).

#### Scenario: Back after a failed deploy

- **WHEN** `stable` requires a soak of `staging` for `48h`, held `1.4.1` and is at `1.4.2`, `staging`'s target refused an apply of `1.4.2`, and `chuck` moves `stable` back to `1.4.1` a minute later
- **THEN** the move is taken, and an apply of an installation on `stable` hands the target `1.4.1`

#### Scenario: A suite and a check that fail today

- **WHEN** `stable` held `1.4.1` and is at `1.4.2`, a check that it requires has failed at `1.4.1` since, the landed head requires a suite that `1.4.1` did not pass, and `chuck` moves `stable` back to `1.4.1`
- **THEN** the move is taken, and an apply of it hands the target `1.4.1`

#### Scenario: Forward again

- **WHEN** `stable` moved to `1.4.1`, to `1.4.2` and back to `1.4.1`, no soak holds, and `chuck` moves it to `1.4.2`
- **THEN** the move is taken

#### Scenario: No build record

- **WHEN** no promoter that the landed head names made a build record of `1.4.1`, and `chuck` moves `stable`, which is bound to no other, back to it
- **THEN** the move is refused naming the build record, whether or not `stable` held `1.4.1`

### Requirement: Only an earlier move that counted opens a move back

A channel held a version before where an earlier move of its own chain to
the version's index counted, never by the version's name alone. The check SHALL
judge those moves from the oldest on, until one counts, each under everything
that the policy at the revision it names required and as of the moment it
names. So no move back rests on another, and a soak that ended since changes
nothing (`each-apply-checks-the-whole-move-it-runs@f1408988df89`).

#### Scenario: A version never held

- **WHEN** `stable` is at `1.4.2`, no move of its chain names `1.4.0`, the soak of `1.4.0` does not hold, and `chuck` moves `stable` to `1.4.0`
- **THEN** the move is refused naming the soak, and nothing is appended

#### Scenario: An earlier move that did not count

- **WHEN** the one earlier move of `stable` to `1.4.1` was signed by no promoter, or was made before the soak held, and `chuck` moves `stable` back to `1.4.1` while its soak does not hold
- **THEN** the move is refused naming the soak and the earlier move, and nothing is appended

#### Scenario: Two moves back

- **WHEN** `stable` moved to `1.4.1`, to `1.4.2`, back to `1.4.1`, to `1.4.2` and back to `1.4.1`
- **THEN** both moves back are judged by the first move to `1.4.1`

### Requirement: An earlier move's signer is told as a bound channel's is

The signer of an earlier move SHALL be told by the policy at the landed head
for a new move, and at the revision that a recorded head names for that head.
A person's earlier move SHALL count only once it counts for good.

#### Scenario: A dropped promoter's move

- **WHEN** `studio` made the one earlier move of `stable` to `1.4.1`, the landed head lists no `studio`, and `chuck` moves `stable` back to `1.4.1` while its soak does not hold
- **THEN** the move is refused naming the soak and `studio`'s move

### Requirement: A refused move back names the earlier move

Where no earlier move to the version counts, the move SHALL be judged under
each requirement, and its refusal SHALL name an earlier move and why it does
not count. Where an earlier move cannot be read and the move lacks a
requirement, the check SHALL be unreadable, and never refused.

#### Scenario: The ledger cannot be read

- **WHEN** how the one earlier move of `stable` to `1.4.1` stands cannot be read, and `chuck` moves `stable` back to `1.4.1` while its soak does not hold
- **THEN** the answer is unreadable, and nothing is appended

### Requirement: The policy's own move back meets each requirement

A move that the policy makes SHALL meet each requirement of the channel,
whether or not the channel held the version before, but for the soaks of a
move back on reports. A channel that an `after` makes SHALL move by the
policy's move alone, back too.

#### Scenario: A promoter moves stable back

- **WHEN** `stable` held `1.4.1` and is at `1.4.2`, its soak of `1.4.1` ended, and `studio`, a promoter, signs a move of it back to `1.4.1`
- **THEN** an apply of it is refused naming the soak

### Requirement: No channel moves to a withdrawn version

Every check of a move SHALL refuse a move to a version that the default
branch's policy withdraws, the policy's move and a person's, forward and back.
The refusal SHALL name the channel, the version, the revision of that policy and
its reason. A new move SHALL read the list at the default branch's newest landing,
a move of a bolt's channel among them
(`a-withdrawn-version-stays-published-and-no-channel-moves-to-it@1079a0da1f97`).

#### Scenario: A person's move forward

- **WHEN** `stable` is at `1.4.1`, the landed head of `main` withdraws `1.4.2`, and `chuck` asks to move `stable` to `1.4.2`
- **THEN** the move is refused naming `stable`, `1.4.2`, that head and its reason, the refusal is recorded, and nothing is appended

#### Scenario: A move back to a version held before

- **WHEN** `stable` held `1.4.1` and is at `1.4.2`, the landed head withdraws `1.4.1`, and `chuck` moves `stable` back
- **THEN** the move is refused as withdrawn, though their approval alone would be enough

#### Scenario: The policy's move

- **WHEN** the landed head withdraws `1.4.2`, and `timber follow 1.4.2` runs for `beta`
- **THEN** the move is refused as withdrawn, and nothing is appended

#### Scenario: A move signed before the withdrawal

- **WHEN** `chuck` signed a move of `stable` to `1.4.2`, a landing then withdraws `1.4.2`, and the signed move is handed over
- **THEN** it is refused as withdrawn, and nothing is appended

#### Scenario: A channel that moves on requirements

- **WHEN** `beta` held `1.4.1` and `1.4.2`, both meet each requirement of `stable`, which is at `1.4.0`, and the landed head withdraws `1.4.2`
- **THEN** `stable` moves to `1.4.1`, and its next move is refused as withdrawn

#### Scenario: A bolt's channel

- **WHEN** `main`'s landed head withdraws a version of `bolt/x`, and a move of `alpha/x` to it is asked
- **THEN** the move is refused naming `main`'s revision, and a list in the bolt's own policy refuses nothing

#### Scenario: The withdrawal ends

- **WHEN** a later landing of `main` leaves `1.4.2` out of the list
- **THEN** a move of `stable` to `1.4.2` is judged as any other

### Requirement: A channel at a withdrawn version stays there

The check of a recorded move SHALL read the list at the revision of the policy
that the move names. So a channel at a version that is withdrawn since stays there,
and each installation that follows it goes on with the version. A recorded move
of a bolt's channel names the bolt's policy, which withdraws nothing, so its check
SHALL refuse nothing as withdrawn
(`a-withdrawn-version-stays-published-and-no-channel-moves-to-it@1079a0da1f97`).

#### Scenario: Withdrawn after the move

- **WHEN** `stable` moved to `1.4.2`, a later landing withdraws `1.4.2`, and an installation on `stable` is applied
- **THEN** the target is handed `1.4.2`

#### Scenario: A move made while the version was withdrawn

- **WHEN** a move of `stable` to `1.4.1` that names a policy which withdraws `1.4.1` was appended with no check, and an installation on `stable` is applied
- **THEN** the apply is refused as withdrawn, also once a later landing has ended the withdrawal

### Requirement: A soak found wanting says how long it ran

A soak found wanting SHALL name its installation, its soak time, and
the time the installation has run the version or a later one since its
start, or that it reported none since its last failed apply and last
move back, in its answer's words and its machine-readable form alike
(57, 58).

#### Scenario: Twenty hours of forty-eight

- **WHEN** `staging` has run `1.4.1` or later for `20h`, and a check judges `1.4.1` against a soak of `staging` for `48h`
- **THEN** the soak is wanting, naming `staging`, `48h` and `20h`

#### Scenario: A soak refused at an apply

- **WHEN** the head of `stable`'s chain is a move to `1.4.1`, `stable` requires a soak of `staging` for `48h`, `staging` had run `1.4.1` or later for `20h` at the moment the move names, and an installation on `stable` is applied
- **THEN** the apply is refused, its refusal naming `staging`, `48h` and the 20 hours run in its words and in its machine-readable form, and the target is asked to apply nothing

### Requirement: The policy's move judges a soak on what the drive store's source holds

The policy's move SHALL answer a soak unreadable naming the drive store
where the drive store answers the installation's reports, the chain of
the channel the installation follows, or its own read, under which it
answers the refusals, as last read, since a copy behind may lack a
report, a move back or a failed apply another host recorded
(nothing-acts-on-a-chain-read-as-last-read).

#### Scenario: The policy's move on a chain as last read

- **WHEN** `timber follow` judges a soak of `staging` while the drive store answers `staging`'s reports from its source and the chain of `beta`, which `staging` follows, as last read
- **THEN** the soak is unreadable naming the drive store and the chain of `beta`, and the channel does not move

#### Scenario: The policy's move on refusals as last read

- **WHEN** `timber follow` judges a soak of `staging` while the drive store answers `staging`'s reports and `beta`'s chain from its source, but its own read as last read
- **THEN** the soak is unreadable naming the drive store and the refusals, and the channel does not move

### Requirement: A verdict of an output's task is asked of that output's artifact alone

A check SHALL tell an artifact's output where each counted provenance
of it naming a build names that one output (29). A required verdict
whose check is the task the policy names for the version's outputs
SHALL be asked of their artifacts and of each built artifact told as no
output it declares; where one of them has no artifact told as it, of
each built artifact. It SHALL count for a told artifact only in the
provenances that told it
(`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: Each output's own task

- **WHEN** the claims each version requires are provenance from `host` and the landing's verdicts of `lib-pack:make` and `lib-docs:make`, and each output carries the verdict of its own task alone
- **THEN** the version is counted

#### Scenario: A policy that asks no provenance

- **WHEN** the claims each version requires are the verdicts of both tasks alone
- **THEN** the move is refused naming the first output and the verdict of `lib-docs:make`

#### Scenario: A task whose output the version lacks

- **WHEN** the declarations at the head name a third output of `lib`, `lib-extra`, made by `lib-extra:make`, and a channel requires that task's verdict
- **THEN** the move is refused naming the first output and the verdict of `lib-extra:make`

#### Scenario: A task of two outputs, one lacking

- **WHEN** the declarations at the version's judging revision name a third output of `lib`, `lib-extra`, made by `lib-pack:make`, and the claims each version requires are provenance from `host` and the verdicts of both tasks
- **THEN** the move is refused naming `lib-docs`'s artifact and the verdict of `lib-pack:make`

#### Scenario: An output the policy does not declare

- **WHEN** the declarations at the version's judging revision name `lib-pack` alone as `lib`'s output, and the claims each version requires are provenance from `host` and the verdict of `lib-pack:make`
- **THEN** the move is refused naming `lib-docs`'s artifact and the verdict of `lib-pack:make`

#### Scenario: Two provenances that name different outputs

- **WHEN** `lib-pack`'s artifact carries a second provenance from `host` that names `lib-docs` and carries no verdict, and the claims each version requires are provenance from `host` and the verdicts of both tasks
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-docs:make`

#### Scenario: A verdict carried in another provenance

- **WHEN** `lib-pack`'s own provenance carries its task's verdict from a signer the policy does not name, and a provenance from `mallory` on each artifact carries the landing's verdict of `lib-pack:make` on another build
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-pack:make`

#### Scenario: sluice 0.135.0 moves to beta

- **WHEN** sluice 0.135.0's landing is published from its two pool records and followed, and the claims each version requires are main's provenance and the verdict of each Linux archive's task from `forge`
- **THEN** `beta` moves to the version's index, both verdicts among the claims that satisfied the policy

### Requirement: A verdict of another component's task is asked of no artifact

A required verdict whose check is a task the policy names for outputs
of other components alone SHALL be asked of no artifact of the version,
none of which is such an output's artifact. A built artifact told as no
output of its own component SHALL still be asked every verdict of its
component's tasks
(`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: A task of another component's output

- **WHEN** one landing publishes a version of `lib` and of `web`, each output carrying its own task's verdict, and the claims each version requires are provenance from `host` and the verdicts of `lib-pack:make`, `lib-docs:make` and `site:make`
- **THEN** each version is counted, `lib`'s asked no verdict of `site:make` and `web`'s none of `lib`'s tasks

#### Scenario: An archive told as another component's output

- **WHEN** `lib-pack`'s artifact of that version of `lib` carries a second provenance from `host` that names `web`'s `site` and carries no verdict
- **THEN** the move is refused naming `lib-pack`'s artifact and the verdict of `lib-docs:make`

#### Scenario: sluice's archives under its two components

- **WHEN** sluice 0.135.0's landing is published from its two pool records and followed under sluice's policy at 4e7aaee, which declares `site` a component whose `site.tar.gz` `site:archive` makes, and the claims each version requires are main's provenance and the verdicts of both archives' tasks and of `site:archive` from `forge`
- **THEN** `beta` moves to the version's index, no archive asked the verdict of `site:archive`

#### Scenario: timber's own policy

- **WHEN** a landing that grows timber and its site is published under timber's own `.config/timber.toml`, each output carrying `forge`'s verdict of its own task, and each version is followed
- **THEN** each component's `beta` moves, `timber`'s version asked no verdict of `site:release` and the site's none of either archive's task

### Requirement: The check of a move is one, whoever gathers its records

Each check of a move SHALL run the same judgment over what it is given:
the policy at the head, the channel's chain, the bound channel's, and the
version's index and claims. timber's own checks gather these from the
landed revision, the drive store and the version's store. A follower's
check gathers them from signed records (`followed-moves`). No check SHALL
judge a move by rules of its own
(`a-follower-counts-a-followed-move-only-where-the-publishers-check-would`).

#### Scenario: One move, two gatherings

- **WHEN** the head of `beta`'s chain lacks a verdict that the policy requires, and it is checked by an apply and from its signed records alone
- **THEN** each refuses it naming the same artifact and the same verdict

### Requirement: A move names its version's revision

Each check SHALL count a move only where the revision that the move's
claim names is the version's: the one its tag names, where the check has
the repository, and the one its index names, where it has not and the index
names one. Otherwise it SHALL refuse the move naming both revisions
(`every-claim-names-its-revision-and-its-build`).

#### Scenario: A move naming another revision

- **WHEN** `0.2.0`'s tag names `4f2a9c1`, and the head of `beta`'s chain is a move to `0.2.0` whose claim names `7b0e3d9`
- **THEN** an apply of an installation on `beta` is refused naming `4f2a9c1` and `7b0e3d9`, and the target is asked to apply nothing

#### Scenario: A move naming the version's revision

- **WHEN** the same move's claim names `4f2a9c1`
- **THEN** the check goes on to the version's claims

#### Scenario: A layout's promotion naming another revision

- **WHEN** a version's index names `4f2a9c1`, and the one promotion on it, `main`'s made in a run on `main` or the member `chuck`'s, has a claim that names `7b0e3d9`
- **THEN** a layout refuses the version naming the promotion as the claim found wanting, its words naming `4f2a9c1` and `7b0e3d9`

### Requirement: The claims each version requires are read at the version's judging revision

Each check that has the repository SHALL read the claims each version
requires at the version's judging revision: the one that the landing of its tag's revision names,
or its tag's revision where the landing names none
(`each-check-of-a-move-works-out-the-acceptance@815222236eb9`).
A judging revision whose policy states none SHALL require none. One whose
policy cannot be read SHALL answer the check unreadable naming that
revision.

#### Scenario: An acceptance landed after the version

- **WHEN** `0.2.0` is published, the branch then lands a revision whose `[acceptance]` adds a verdict `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` moves to `0.2.0`, and the added verdict is not asked

#### Scenario: A landing that adds a claim to acceptance

- **WHEN** the landing of `0.2.0` itself adds a verdict to `[acceptance]`, it names the revision before it as its judging revision, and `0.2.0` lacks the verdict
- **THEN** `0.2.0` is not asked the verdict, and the version of the next landing, whose judging revision holds it, is

#### Scenario: A landing that names no judging revision

- **WHEN** `0.2.0`'s landing names no judging revision, `[acceptance]` at its own revision requires a verdict it lacks, and the head's requires none
- **THEN** the move is refused naming the verdict

#### Scenario: A judging revision with no acceptance

- **WHEN** `0.2.0`'s judging revision holds no `[acceptance]`
- **THEN** the move is judged by the channel's own claims alone

#### Scenario: A judging revision that cannot be read

- **WHEN** the policy at `0.2.0`'s judging revision cannot be read, and the policy at the head can
- **THEN** the check is unreadable naming the judging revision, and nothing is signed or appended

### Requirement: Each claim is asked by the declarations read with it

A check SHALL take the declarations that say which artifact a verdict is
asked of from the revision it read the claim at: the version's judging
revision for a claim each version requires, and the landed head for a
channel's own claim (`each-check-of-a-move-works-out-the-acceptance`,
`the-policy-names-the-artifacts-each-claim-is-asked-of`).

#### Scenario: A task renamed after the version

- **WHEN** `0.2.0`'s judging revision names `lib-pack:make` as the task of `lib-pack` and requires its verdict of each version, and the head names `lib-pack:build` in its place
- **THEN** the verdict of `lib-pack:make` is asked of `lib-pack`'s artifact alone, and `0.2.0` is counted

#### Scenario: A channel's verdict by the head's declarations

- **WHEN** the policy for `beta` at the head requires the verdict of `lib-pack:make`, which the head's declarations alone name as the task of `lib-pack`
- **THEN** the verdict is asked of `lib-pack`'s artifact alone

### Requirement: A new move counts each claim through its signer's entry at the landed head

A check of a new move SHALL count each claim, and tell each artifact's
making, through the signers the claim's requirement names, each by its
entry in the policy at the landed head: its verifier, its kinds and its
checks. A signer that the landed head does not list SHALL count for no
new move of any version
(`each-check-of-a-move-works-out-the-acceptance`,
`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A signer dropped after the version

- **WHEN** `0.2.0`'s judging revision requires provenance by `laptop`, `laptop` signed it, the head lists no `laptop`, and `timber follow 0.2.0` runs
- **THEN** `beta` is refused naming the provenance and `laptop`

#### Scenario: A signer listed under a new key

- **WHEN** the head lists `laptop` under another key than `0.2.0`'s judging revision does, and `0.2.0`'s provenance is signed by the older key
- **THEN** a new move of `0.2.0` is refused naming the provenance, and counts once a provenance by the newer key is attached

#### Scenario: A signer that may claim less at the head

- **WHEN** the head lets `forge` claim no verdict of `test`, and `0.2.0`'s judging revision requires that verdict by `forge`
- **THEN** a new move of `0.2.0` is refused naming the verdict of `test`

#### Scenario: A version another channel holds

- **WHEN** `beta` moved to `0.2.0` counting `laptop`'s provenance, the head then lists no `laptop`, and `stable` is asked to move to `0.2.0`
- **THEN** the move of `stable` is refused naming the provenance and `laptop`

### Requirement: A refusal says that the landed head no longer lists a signer

Where a required claim does not count, no claim came nearer, and the
landed head lists no entry for a signer the requirement names, the
refusal SHALL name that signer and the landed head, and say that the
policy there does not list it.

#### Scenario: A dropped signer named

- **WHEN** a new move of `0.2.0` lacks only the provenance by `laptop`, which the policy at the head `7b0e3d9` does not list
- **THEN** the refusal says the policy at `7b0e3d9` lists no signer `laptop`

#### Scenario: An expired signer comes first

- **WHEN** the requirement names `laptop`, which the head does not list, and `host`, whose claim is attached and whose identity has expired
- **THEN** the refusal says `host`'s identity has expired

### Requirement: A check holds a version to the policy its provenance names

Where a provenance that counts names a policy, by an entry `policy` of
its `resolvedDependencies`, each check that has the repository SHALL hold
the entry's SHA-256 digest against the digest of the policy file it read
the claims each version requires from. Where the two differ, or the entry
gives no such digest, it SHALL refuse the version, whatever other claims
it carries, naming both digests. Where no provenance that counts names a
policy, the check SHALL ask nothing of it.

#### Scenario: A provenance that names the judging revision's policy

- **WHEN** `0.2.0`'s provenance names the digest of the policy file at `4f2a9c1`, its judging revision, and the head holds another policy file
- **THEN** the version is counted

#### Scenario: A provenance that names another policy

- **WHEN** `0.2.0`'s provenance names the digest of the policy file at `7b0e3d9`, and its judging revision `4f2a9c1` holds another policy file
- **THEN** the move is refused naming the provenance, and its words hold both digests

#### Scenario: Another policy and a check not met

- **WHEN** `0.2.0`'s provenance names another policy than its judging revision holds, and `0.2.0` lacks a check that `stable` requires
- **THEN** the move is refused naming the provenance and both digests, and not the check

#### Scenario: No provenance names a policy

- **WHEN** no provenance of `0.2.0` that counts names a policy
- **THEN** the version is judged by its claims alone, and the policy file's digest is not asked

### Requirement: An apply counts a claim its move counted through the entry at the move's revision

An apply SHALL count each claim that the head's promotion names among
those that satisfied its policy through the signer's entry at the
revision the promotion names as its policy's, once the landing says that
revision is landed. It SHALL count every other claim, a soak's report
among them, through the entry at the landed head
(`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: A signer dropped after the move

- **WHEN** `stable` moved to `0.2.0` counting `laptop`'s provenance at `4f2a9c1`, and the head then lists no `laptop`
- **THEN** an apply of an installation on `stable` counts the provenance, and the target is handed `0.2.0`

#### Scenario: A signer listed under a new key after the move

- **WHEN** `stable` moved to `0.2.0` counting `laptop`'s provenance, and the head then lists `laptop` under another key
- **THEN** an apply of an installation on `stable` counts the provenance through the older key

#### Scenario: A claim the move did not count

- **WHEN** the policy for `stable` at the head adds a review by `box`, and a review by `box` was attached after the move
- **THEN** an apply counts the review through `box`'s entry at the head

#### Scenario: A soak's report the move counted

- **WHEN** `stable` moved to `0.2.0` counting a report by `deployer` for its soak, and the head then lists `deployer` under another key
- **THEN** an apply of an installation on `stable` counts that report, and the soak holds

#### Scenario: A move's revision the branch does not hold

- **WHEN** the head's promotion names as its policy's a revision the landing says the branch has not landed
- **THEN** the apply is refused naming the branch and that revision, and the target is asked to apply nothing

### Requirement: Another builder's provenance makes no artifact rendered

A provenance in SLSA's layout whose build type is not timber's for notes
SHALL leave its artifact judged as built, whether or not it names an
invocation's id (29).

#### Scenario: A provenance with no invocation's id

- **WHEN** an artifact's only counted provenance names the build type `https://example.com/build/v1` and no invocation's id, and a verdict of `test` is asked of built artifacts
- **THEN** the move is refused naming the artifact and the required verdict

#### Scenario: A member added by the other builder

- **WHEN** that provenance also holds a member `output` or `notes` at its top
- **THEN** the move is refused naming the artifact and the required verdict

### Requirement: A result that a listed computer signed counts as a workflow's does

A required verdict SHALL be met by a carried result that a key signed in
the merge queue's signing name, where the policy lists that key for a signer
the requirement names, with the kind verdict and the check. Every check of a
move, an apply's and a follower's among them, SHALL count it alike
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A version released on a computer's result

- **WHEN** `[acceptance]` requires a verdict of `cli:dist` from `studio`, listed by its key with `kinds = ["verdict"]` and `checks = ["cli:dist"]`, and `studio` signed the pass that landed the revision
- **THEN** `beta` moves to the version, and its promotion names the claims it counted

#### Scenario: The key taken out

- **WHEN** the policy lists no `studio`
- **THEN** the move is refused, and `beta` stays

#### Scenario: Another check's name

- **WHEN** `studio`'s `checks` list `site:release` alone
- **THEN** the move is refused, and `beta` stays

#### Scenario: Signed in timber's own name

- **WHEN** `studio`'s key signed the same result in timber's signing name
- **THEN** the move is refused, and `beta` stays

### Requirement: A key listed for results moves no channel

A signature in the merge queue's signing name SHALL count for no
promotion, provenance or other claim of timber's, whatever kinds its signer
may claim.

#### Scenario: A promotion signed as a result

- **WHEN** a key listed with `kinds = ["verdict", "promotion"]` signed a promotion of `beta` in the merge queue's name
- **THEN** an apply refuses the move, as made by no signer that may make it

#### Scenario: A key listed for verdicts alone

- **WHEN** a key listed with `kinds = ["verdict"]` signed a promotion of `beta` in timber's name
- **THEN** an apply refuses the move

### Requirement: A change cannot name the key that its own results count by

A result that `[acceptance]` requires SHALL count only where the policy at
the judging revision counts it too, through its own entry of the same signer.
Every check of a move SHALL ask it, a new move's, an apply's and a
follower's, whatever the move names as counted
(`the-policy-is-read-from-a-landed-revision`). An expired signer's result
that a move counted SHALL keep counting. A refusal SHALL name the version,
the signer and the judging revision.

#### Scenario: A landing that lists a computer

- **WHEN** a landing adds `[signers.studio]` and names `studio` in `[acceptance]`, and its own result is signed by `studio`
- **THEN** a move to its version is refused, and the next landing's version, on a result by `studio`, moves `beta`

#### Scenario: A landing that swaps a listed key

- **WHEN** the judging revision lists `studio` with one key, the landing lists it with another, and the other key signed the landing's result
- **THEN** a move to its version is refused, naming `studio` and the judging revision

#### Scenario: A move that names a result the judging policy does not count

- **WHEN** a move of `beta` names as counted a result by a key that the judging revision does not list for `studio`
- **THEN** an apply refuses the move, naming the version, `studio` and the judging revision, and what is installed stays

#### Scenario: One identity written another way

- **WHEN** the landing adds a comment after `studio`'s key, and the key signed the result
- **THEN** the result counts

#### Scenario: An apply after the key changed

- **WHEN** `beta` moved to a version counting `studio`'s result, and the head then lists `studio` with another key
- **THEN** an apply of that move counts the result

### Requirement: What a result says is read from its signed statement alone

A carried result SHALL count only where the merge queue's signed statement
inside it says that the check ran on the build it is carried for, and
passed. What is written around the statement SHALL decide nothing, and a
result whose statement says otherwise SHALL not count
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A statement of another check

- **WHEN** a provenance carries as `cli:dist` a result whose signed statement holds no pass of `cli:dist` on that build
- **THEN** the result does not count, and the refusal says that its signed statement does not say so

### Requirement: A carried result counts only in a provenance that counts

A carried result SHALL count, for every check, only in a provenance that is
about the artifact and the version's revision, and that a signer made who may
vouch for it. Where `[acceptance]` requires no provenance, each signer that the
policy lists for one may, and where it lists none, who made it SHALL decide
nothing
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A provenance about another artifact

- **WHEN** a listed signer's provenance that names another artifact hangs on the version's and carries a result
- **THEN** the result does not count

#### Scenario: A check that is no output's task

- **WHEN** `[acceptance]` requires `cli:test`, which makes no output, and the only provenance that carries its result was made by no signer that may vouch for it
- **THEN** the move is refused, and `beta` stays

### Requirement: Only a signer that acceptance names vouches for a result

Where `[acceptance]` requires a provenance, read at the judging revision, only
a signer that this requirement names SHALL vouch for a carried result
(`the-policy-is-read-from-a-landed-revision`). It SHALL be told by its entry at
the landed head, or, for a claim that a move counted, at the revision that the
move names, and one with no entry there SHALL vouch for nothing. A refusal
SHALL name these signers and the judging revision.

#### Scenario: A signer that the policy lists and acceptance does not name

- **WHEN** the policy lists `press` for a provenance, `[acceptance]` names `host` alone for one, and `press` made the provenance that carries a result
- **THEN** the result does not count, and the refusal names `host` and the judging revision

#### Scenario: A landing that names a signer of its own

- **WHEN** a landing adds `press` to the signers that `[acceptance]` names for a provenance, and `press` made the provenance of its version
- **THEN** no result that it carries counts

#### Scenario: A landing that renames its publishing workflow

- **WHEN** a landing lists `press`, which `[acceptance]` named at the judging revision, by another workflow or key, and that one made the provenance
- **THEN** the results that it carries count, and `beta` moves

### Requirement: A move names no policy older than its version's landing

The policy revision that a move names SHALL be its version's own landing, or a
later commit on the branch's first-parent line. Each check of the move that
has the repository SHALL refuse any other, naming it and the version's landing
(`the-policy-is-read-from-a-landed-revision`), and status and verify SHALL take
no claim as counted by such a move.

#### Scenario: An older policy

- **WHEN** a move to a version names the policy at a commit that landed before it
- **THEN** an apply refuses the move, naming both revisions

#### Scenario: The version's own landing, or a later one

- **WHEN** the move names the policy at the version's landing, or at a commit that landed after it
- **THEN** the apply runs the version

### Requirement: A policy that the clone has not reached is refused as the clone's being behind

Where this clone does not hold the policy revision that a move names, or the
landing that the check goes by, the branch's newest for an apply, has not
reached that revision, the check SHALL be refused naming the
revision, saying that the clone is behind, and giving the command that brings
the branch up to date from the remote that it follows. It SHALL NOT say that
the move names an older policy.

#### Scenario: A branch behind the move's policy

- **WHEN** a move names the policy at the newest landing, and the clone's own `main` is at the landing before
- **THEN** an apply reads the policy at the newest landing, and runs the version

#### Scenario: A commit that the clone does not hold

- **WHEN** a move names the policy at a commit that the clone does not hold
- **THEN** an apply refuses the move in the same words, with the landing's own words beside them where it says that the branch has not landed the commit

### Requirement: A claim counts only for the artifact its statement names

Every claim of timber's SHALL count only on a digest that its signed
statement names as a subject, whatever it is attached to: a provenance, a
test, a rebuild, a report and a build record alike. A claim of several
subjects SHALL be read for the one that is asked about. How an artifact was made
SHALL be told only from a provenance that is about it
(`a-claim-counts-only-through-a-signer-the-policy-names`).

#### Scenario: A build record of two files

- **WHEN** the policy's signer signed one build record whose subjects are a file of another version and the version's own
- **THEN** it counts for the version's own file

#### Scenario: A test of another artifact

- **WHEN** `beta` requires a test by `studio`, and `studio`'s passed test that names another artifact is attached to the version's
- **THEN** the move is refused as lacking the test

#### Scenario: A test of the version's artifact

- **WHEN** the test's statement names the version's artifact
- **THEN** `beta` moves

### Requirement: An earlier pass counts only through a listed signer's replay

A pass of another commit that the merge queue replayed SHALL count only
where it counts itself, and a signer the policy lets claim a verdict of the
check signed the replay: a passing result of the same check, build and
system (`a-replay-counts-only-through-a-trusted-pass-for-its-key`). The two
may be by two signers.

#### Scenario: A replay by a listed signer

- **WHEN** `forge` ran `cli:test`, and `studio`, listed for `cli:test`, signed the replay of it for the landing
- **THEN** the pass counts as `forge`'s

#### Scenario: A replay by no listed signer

- **WHEN** no signer that the policy lists for `cli:test` signed a replay of the pass
- **THEN** the pass does not count, and a refusal that read the landing's results says that no such signer signed a replay

#### Scenario: A version published beside such a pass

- **WHEN** `[acceptance]` requires `cli:dist` of `mini`, `studio` passed it for the landing, `mini` passed it on the same key and system for another commit, and a key that the policy does not list signed the replay
- **THEN** the version's provenance does not carry `mini`'s pass, a move of `beta` is refused as lacking `cli:dist`, and `beta` stays

#### Scenario: A landing that lists the first signers of results

- **WHEN** the policy at the judging revision lists no signer of results, the landing lists `studio` and `mini` and has `beta` require `cli:dist` of `mini`, and `mini`'s pass of another commit was replayed by `studio` or by a key that nobody lists
- **THEN** a move of `beta` is refused as lacking `cli:dist`, and `beta` stays

#### Scenario: The required signer's pass, replayed by another

- **WHEN** the same landing's replay was signed by `studio`, listed for `cli:dist`
- **THEN** `beta` moves, and its promotion names `mini`'s pass among the claims it counted

### Requirement: A key listed under two names counts by either

Where the policy lists one key under several signers, a result by it SHALL
count through any of them that the requirement names and that may claim a
verdict of the check.

#### Scenario: One name lists another check

- **WHEN** `studio` and `studio-site` list one key, `studio-site` first and for `site:release` alone, and `cli:dist` is required of both
- **THEN** its result of `cli:dist` counts as `studio`'s

### Requirement: A refusal over a result that does not count names its signer and why

Where a passing result of the required check and build is carried and does
not count, the refusal SHALL name the name it was recorded under, never as
who made it, the policy's revision, and what is lacking: the key, the kind,
the check, its name in the requirement, a replay, its statement's words, or
the merge queue's signing name. An expired signer SHALL be named before it.

#### Scenario: A key not listed

- **WHEN** no entry of the policy lists the key that signed `studio`'s pass of `cli:dist`
- **THEN** the refusal says that a result recorded under the name `studio` does not count, names `cli:dist` and the revision, and says that no entry lists the key

#### Scenario: Another key than the one listed

- **WHEN** the policy lists `studio` with one key, and another key signed the result recorded under that name
- **THEN** the refusal says that this is NOT the key listed for `studio`, gives both keys' fingerprints, and gives no line

#### Scenario: Signed in timber's name

- **WHEN** the result was signed in timber's signing name by a listed key
- **THEN** the refusal names `studio` and says that a result counts only in the merge queue's signing name, and gives no line

#### Scenario: No result at all

- **WHEN** no pass of `cli:dist` is carried
- **THEN** the refusal says that no claim attached counts, as before

### Requirement: The refusal gives the line that would name the signer

Such a refusal SHALL give, under its table, each line that would let the
result count: `ssh`, `kinds` and `checks`, the one lacking, or the
requirement with the signer among its `signers`. It SHALL say that a line
counts for later landings alone. It SHALL give a key only from a good
signature and for a name the policy does not list, with its fingerprint and
the words to compare it on that computer first; and a workflow by its identity. Each name SHALL be written as
TOML writes it.

#### Scenario: A key to add

- **WHEN** no entry lists `studio`'s key, and `[acceptance]` names `forge` alone
- **THEN** the words give the key's fingerprint, say to compare it on that computer first, and give `[signers.studio]` with the key's `ssh` line, `kinds = ["verdict"]` and `checks = ["cli:dist"]`, and the requirement with `signers = ["forge", "studio"]`

#### Scenario: A check to add

- **WHEN** `studio` is listed with `checks = ["site:release"]`
- **THEN** the words give, under `[signers.studio]`, `checks = ["site:release", "cli:dist"]`, and no key

#### Scenario: The lines written

- **WHEN** the lines that a refusal gave are written into the policy, and a later landing's result is by the same key
- **THEN** `beta` moves to that landing's version

#### Scenario: A signature that is not good

- **WHEN** a carried result's signature does not verify under the key it holds
- **THEN** the refusal names the signer and gives no key

#### Scenario: A pool's workflow to add

- **WHEN** no entry lists the workflow whose good signature is on `forge`'s result
- **THEN** the words name the workflow, say to read it first, and give `[signers.forge]` with its `workflow` line, `kinds = ["verdict"]` and the check

#### Scenario: A signer's name out of the bare form

- **WHEN** the result was recorded under the signer `mac studio`
- **THEN** its table is written `[signers."mac studio"]`

### Requirement: A gate counts a person's move only once it counts for good

A gate that moves a channel's name or applies an installation SHALL count
a person's move only once the move counts for good (`act-standing`,
`a-release-moves-only-on-a-yes-that-counts-for-good`). A move that waits
SHALL be refused there, naming the store whose head it waits for, and one
that counts for nothing SHALL be refused naming why. The signed policy that
brought the move's signer SHALL count for good too. A policy's move that a
workflow signed SHALL ask no ledger.

#### Scenario: A move that waits

- **WHEN** the head of `stable`'s chain is `chuck`'s move, which no head in the ledger holds, and an installation on `stable` is applied
- **THEN** the apply is refused naming `chuck`'s move and the store's head it waits for, and the target is asked nothing

#### Scenario: A move whose key was revoked first

- **WHEN** the head of `stable`'s chain is `chuck`'s move, whose key's revocation is in the ledger before any head that holds it
- **THEN** the apply is refused naming `chuck`, the key's fingerprint and the revocation's entry

#### Scenario: The policy's move

- **WHEN** the head of `beta`'s chain is the policy's move `main` signed in a run, on a host with no ledger
- **THEN** the move is counted, and the keys' seam is asked nothing

#### Scenario: A signer whom a waiting change brought

- **WHEN** `timber verify` or `timber status` reads `alice`'s move of `stable`, and the signed policy that added `alice` waits for its store's head
- **THEN** the move does not count there, as an apply does not count it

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

#### Scenario: A result of another repository

- **WHEN** the provenance carries the result at `sha256:4be1…`, whose signed statement names `https://github.com/acme/site`, and the version is read for `https://github.com/acme/shop` (`claim-names`)
- **THEN** the move is refused naming the result and both addresses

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

### Requirement: A person's key signs no move of the policy

Where the policy lists the signer of a policy's move by a key, an SSH key or
a key in a key service, and a trust domain that the policy at the landed
head pins holds that key for an owner or a member, every check of the move
SHALL refuse it, naming the signer, the key's fingerprint and the person,
before a target is asked anything and before the move is appended
(`who-signed-is-read-from-the-key`).

#### Scenario: A key that the ledger holds for a person

- **WHEN** `[signers.laptop]` lists by `ssh` the key that `acme`'s domain holds for the member `chuck`, and `laptop` signed the move at `beta`'s head
- **THEN** an apply is refused naming `laptop`, the key and `chuck`'s principal, and the target is asked nothing

#### Scenario: A machine's key listed

- **WHEN** the domain holds the listed key for a machine
- **THEN** the move counts as the policy says

### Requirement: The policy's move is signed by a key that still stands

The policy says whom a channel trusts, and the ledger whether that key still
stands (`who-signed-is-read-from-the-key`). A new move of the policy SHALL be
refused naming its signer, with nothing appended, where a trust domain that
the policy at the landed head pins holds the signer's key as revoked, or
where the key is past the `valid-before` of its line or disabled in its key
service. An SSH key and a key in a key service SHALL be told alike.

#### Scenario: A new move by a revoked key

- **WHEN** `[signers.studio]` lists by `ssh` a key that `acme`'s domain holds as revoked at entry 28, and `timber follow 0.2.0` runs on the host that signs as `studio`
- **THEN** `beta`'s answer is refused naming `studio`, the key and entry 28, and nothing is appended

#### Scenario: A new move by a revoked key in KMS

- **WHEN** `[signers.release]` lists a KMS key by its ARN, whose public half the domain holds as revoked, and `release` signs a move
- **THEN** the move is refused as `studio`'s is

#### Scenario: A new move by a key past its valid-before

- **WHEN** `studio`'s line names a `valid-before` that has passed, and `studio` signs a move
- **THEN** the move is refused saying that the listing `[signers.studio]` has ended, and nothing is appended

### Requirement: An earlier move of the policy counts by a head before its key's revocation

A move of the policy whose key was revoked since SHALL count where a head
that holds it, of the store's own tree, is in the ledger before the
revocation (`act-standing`), and SHALL be refused otherwise, naming the
signer, the key's fingerprint and the revocation's entry. An earlier move by
a key that is now past its `valid-before` SHALL count.

#### Scenario: An earlier move held before the revocation

- **WHEN** `studio`'s move of `beta` is held by a head at entry 20, and its key was revoked at entry 28
- **THEN** an apply of `beta`'s head counts the move

#### Scenario: An earlier move that no head holds

- **WHEN** no head in the ledger before entry 28 holds `studio`'s move
- **THEN** an apply of it is refused naming `studio`, the key and entry 28, and the target is asked nothing

### Requirement: The policy alone says who signs its moves where no ledger holds the key

A key that no pinned domain holds SHALL count by the policy alone. So SHALL
one on a host that holds no copy of a pinned domain's ledger, as a CI job
holds none of an account's, and there the act's answer SHALL warn that a
revocation of the key can't be seen, naming the signer and the domain. A
ledger that the host holds and can't read SHALL make the check unreadable.
A person's move, and a policy's move that a workflow signed, SHALL ask no
ledger for this.

#### Scenario: A CI job's apply

- **WHEN** a CI job, which holds no copy of an account's ledger, applies a move of `beta` that a listed `ssh` key signed
- **THEN** the move counts as the policy says, and the answer warns that a revocation of the key can't be seen there

#### Scenario: A ledger that can't be read

- **WHEN** the host holds the pinned domain's ledger, and its read fails
- **THEN** the check is unreadable naming the ledger, and the target is asked nothing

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

#### Scenario: Claims that state no executor

- **WHEN** a version and its move by a promoter state no executor
- **THEN** they count just where the same claims stating an open executor count
