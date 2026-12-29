# Spec Delta

## Purpose

How a computer starts a release build in the team's own AWS account, finds a
build again that it had started, and checks and records each signed record that
the build left (`no-build-of-a-codebuild-pool-reaches-a-drives-store`).

## ADDED Requirements

### Requirement: A command of a computer starts the build that the policy names

Where the policy at the default branch's landed head names `ci = "codebuild"`
for the publish, `timber publish` SHALL start one release build; where it names
it for an installation, `timber apply` of that installation SHALL. The computer
SHALL publish, sign, move and deploy nothing itself, and need no `[signing]`
(`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A publish

- **WHEN** `[publish]` names `codebuild`, and `timber publish --branch main` runs on a computer with no signer bound
- **THEN** one build is started with the act `publish` and the branch `main`, and the computer writes nothing to the registry and signs nothing

#### Scenario: An apply

- **WHEN** `staging` of `shop` names `codebuild`, and `timber apply staging --component shop` runs
- **THEN** one build is started with the act `apply` and the installation `shop.staging`, and the computer asks no target anything

#### Scenario: Any other binding

- **WHEN** `[publish]` names a kind, a scheduler, `github-actions` or nothing, and `timber publish` runs
- **THEN** the computer publishes itself, and nothing in AWS is asked

### Requirement: A start names nothing that a build would not take

A command that would start a build SHALL refuse what a start can't carry,
before anything in AWS is asked: a revision or a `--component` given to
`timber publish`, and a `--branch` given to `timber apply` that is not the
repository's default branch. The refusal SHALL say which command to run.

#### Scenario: A revision

- **WHEN** `[publish]` names `codebuild`, and `timber publish 4f2c9e1` runs
- **THEN** it is refused, says that the build takes the branch's newest merged commit, and names `timber publish`

#### Scenario: A repository with no remote

- **WHEN** the checkout has no remote, and its policy names `codebuild`
- **THEN** the command is refused, saying that the build reads the repository at its forge

### Requirement: The door is started with names alone

The computer SHALL start the state machine that bears the project's name in its
region and account, never the project, with one JSON object of five texts and no
other key: `TIMBER_REPOSITORY`, `TIMBER_ACT`, `TIMBER_BRANCH`,
`TIMBER_INSTALLATION` and `TIMBER_RECORDS`. The branch SHALL be empty for an
apply, and the installation for a publish
(`a-confined-executor-is-started-with-names-alone`).

#### Scenario: A publish's input

- **WHEN** a publish of `main` is started from a checkout whose remote is `git@github.com:Acme/shop.git`
- **THEN** the input is `TIMBER_REPOSITORY` `https://github.com/Acme/shop`, `TIMBER_ACT` `publish`, `TIMBER_BRANCH` `main`, an empty `TIMBER_INSTALLATION`, and `TIMBER_RECORDS` `in/<start>/records.json`

#### Scenario: An installation of no component

- **WHEN** an apply of `site` is started in a repository that declares no component
- **THEN** `TIMBER_INSTALLATION` is `repository.site`

### Requirement: A start's name follows from the pool, the repository and a random id

`<start>` SHALL be the first 32 hexadecimal digits of the SHA-256 of the pool's
name, the repository's address in lower case and the start's own random id, with
a line feed between them. It SHALL name the execution and the folder of its
records. The pool's name and its bucket SHALL be read from the project's own
variables `POOL_NAME` and `POOL_BUCKET`, and a project that lacks one SHALL be
refused naming it.

#### Scenario: A known start

- **WHEN** the pool is `acme-pool`, the address is `https://github.com/Acme/shop` and the id is `7c1e`
- **THEN** `<start>` is the first 32 hexadecimal digits of the SHA-256 of `acme-pool`, `https://github.com/acme/shop` and `7c1e` on three lines, the last with no line feed

#### Scenario: A project that is no pool's

- **WHEN** the project holds no variable `POOL_BUCKET`
- **THEN** the command is refused naming the project and `POOL_BUCKET`, and nothing is started

### Requirement: The computer hands over the signed records of the repository

Before the start, the computer SHALL write `in/<start>/records.json` once, with
a condition that no file is there. It SHALL hold the form `timber-records/1`,
the repository's address, the address of the drive's registry, and each publish,
promotion, report and signed policy that the drive's store holds of the
repository, in the order of the store, each envelope as it was signed. It SHALL
hold no source, no policy file and no credential.

#### Scenario: A repository with a chain

- **WHEN** the store holds the publish of `0.2.0`, its move to `beta` and a report of `staging`, and a build is started
- **THEN** the file holds the three in that order, and each envelope reads back to the digest that the store holds it by

#### Scenario: A store read as last read

- **WHEN** the drive's store answers its chains only as last read
- **THEN** the command is unreadable with the store's words, and nothing is started

#### Scenario: A first release

- **WHEN** the store holds nothing of the repository
- **THEN** the file holds the form, the two addresses and no record

### Requirement: The computer records what the landing declares

The computer SHALL record in the drive's store the policy that the branch's
newest merged commit declares, before it starts a publish in a build, as a
publish on the computer records it: the build reaches no store, and the policy's
event carries no signature that could come back
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components`).

#### Scenario: A policy that changed

- **WHEN** the newest merged commit declares a new installation, and `timber publish` starts a build
- **THEN** the drive's store holds that policy before the door is started, whatever the build then comes to

### Requirement: A start is kept until its end is known

The computer SHALL keep each start in timber's state folder before it asks the
door, and SHALL let it go once its records are collected or it is known to have
ended with none. A command for the same act of the same repository SHALL first
look up the start that is kept, by its name, and collect it, and SHALL start no
second build while that one runs
(`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`).

#### Scenario: An answer that was lost

- **WHEN** the door took the start and its answer was lost, and `timber publish` runs again
- **THEN** it finds the execution by its name, waits for its build and records what it left, and one build ran

#### Scenario: A computer that stopped

- **WHEN** the command is ended while the build runs, and `timber publish` runs again after the build ended
- **THEN** it records what that build left, and says so

#### Scenario: A start that the door never took

- **WHEN** the start is kept and no execution bears its name
- **THEN** the same start is made again under the same name

### Requirement: The computer waits for the build and holds nothing

The computer SHALL read the build's address from the execution and then ask
CodeBuild how the build goes, until it ended. It SHALL hold no drive store and
no connection to the serving process while it waits, and SHALL print the build's
address at its start (`a-call-that-can-wait-never-holds-a-queue`).

#### Scenario: Another command meanwhile

- **WHEN** a build runs, and `timber status` runs in the same drive
- **THEN** it answers with no wait for the build

#### Scenario: A build that failed

- **WHEN** the build ends as failed and left no file
- **THEN** the command is unreadable naming the build, its state in AWS and its log's address, and records nothing

#### Scenario: A door that is refused

- **WHEN** AWS refuses the start, since the role may not start the door
- **THEN** the command is refused with AWS's words, naming the door and the region

### Requirement: Only the started build's own file is read

The computer SHALL read `runs/<build>/records.json` of the build that its own
start made, and no other. It SHALL refuse a build that is not of the policy's
project, and a file of another form than `timber-records/1`, and record nothing
of either.

#### Scenario: An execution that names another project's build

- **WHEN** the execution's output names a build of `acme-pool-sign`
- **THEN** the command is refused naming both projects, and no file is read

#### Scenario: A newer form

- **WHEN** the file's form is `timber-records/2`
- **THEN** it is unreadable naming the form, and nothing is recorded

### Requirement: Each record is checked before it is recorded

The computer SHALL record a record that a build left only where a signer that the
counted policy names for its kind signed it, and where it names this repository,
the component it is read for, and what was asked: a commit that landed on the
branch, or the installation
(`a-claim-counts-only-through-a-signer-the-policy-names`,
`each-claim-that-timber-signs-names-its-repository-and-its-component`). It SHALL
name each one that it refuses, with why.

#### Scenario: Another repository's record

- **WHEN** the file holds a publish that the pool's key signed for `https://github.com/acme/site`
- **THEN** it is refused naming both addresses, and the store takes nothing of it

#### Scenario: A record that nobody listed signed

- **WHEN** a promotion's signature is by a key that the channel's policy does not name
- **THEN** it is refused, and the channel stays where it was

#### Scenario: A report of another installation

- **WHEN** `shop.staging` was asked, and the file holds a report of `shop.live`
- **THEN** the report is refused naming both

### Requirement: A record is taken only with those that it rests on

The computer SHALL record the records in the order in which the build made them.
A move SHALL be appended only after its predecessor is the chain's head, by the
store's own rule, and only where the store holds the publish of its version. A
record that is refused SHALL leave each one before it recorded, and none that
rests on it SHALL be taken
(`a-promotion-is-appended-only-after-its-predecessor-is-the-head`).

#### Scenario: A channel that moved meanwhile

- **WHEN** the build signed a move of `beta` after `m1`, and the store took `m2` after `m1` while the build ran
- **THEN** the publish is recorded, the move is refused naming `m2`, and the answer says that the next publish makes the move anew

#### Scenario: Collected twice

- **WHEN** the same file is collected a second time
- **THEN** each record is answered as held, and the store's log is no longer

### Requirement: The command answers as the act does

After it recorded, the command SHALL print the answer that the build gave, in the
form of `timber publish` or `timber apply`, with the build's address and each
record that the computer refused, and SHALL exit with the worst of them. What the
build says and did not sign SHALL be printed as its word, and recorded nowhere.

#### Scenario: A version published in a build

- **WHEN** a build published `0.3.0` and moved `beta`, and both records are taken
- **THEN** the command names `0.3.0`, `beta` and the build, and exits 0

#### Scenario: A refusal in the build

- **WHEN** the build refused `web`, since a check of it lacks a signed result
- **THEN** the command prints that refusal, and exits 1

#### Scenario: A move that the store refused

- **WHEN** the build answers `beta` moved, and the store refused the move
- **THEN** the answer says that `beta` did not move, and the exit is 1

### Requirement: At a terminal an apply in a build is asked about before its start

Where `timber apply` would ask a person at a terminal, and the installation runs
in a build, it SHALL ask before the start, with the lines that the question has.
The version that runs SHALL be the one that the installation last reported, and
the line SHALL say so, since the computer asks no target. After a no, nothing is
started.

#### Scenario: The question

- **WHEN** `timber apply staging` runs at a terminal, `staging` last reported `0.4.0`, and its channel is at `0.5.0`
- **THEN** the first line names `v0.4.0`, as last reported, and `v0.5.0`

#### Scenario: A no

- **WHEN** the person answers `n`
- **THEN** no file is written to the bucket, and the door is not asked

### Requirement: The computer's right is its own AWS session

The computer SHALL take its AWS credentials as the AWS tools find them, at each
call, and keep none. It SHALL ask nothing of the pool's keys and secrets
(`timber-keeps-no-credential`). A policy whose release signer carries no public
half SHALL be answered as every signature of a key service's key is.

#### Scenario: No session

- **WHEN** the computer has no AWS credentials, and the policy names `codebuild`
- **THEN** the command answers absent with the SDK's words, naming the project and the region

#### Scenario: A role that may only start

- **WHEN** the role may start the door and read the bucket, the policy carries the key's public half, and a build published a version
- **THEN** the version is checked and recorded
