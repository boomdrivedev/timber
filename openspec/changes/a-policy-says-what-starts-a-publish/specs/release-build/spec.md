# Spec Delta

## Purpose

What timber does as the one command of a pool's release project in a team's own
AWS account: what it reads for itself, what it refuses to do, how a deploy never
goes back by an old chain, and which signed records it leaves
(`one-public-template-makes-a-codebuild-pool-of-three-sorts-of-project`).

## ADDED Requirements

### Requirement: timber job --codebuild runs one act of a release build

`timber job --codebuild` SHALL run the act that `TIMBER_ACT` names, `publish` or
`apply`, and end. It SHALL take no other argument. Outside a build of CodeBuild
it SHALL be refused, and SHALL start no build itself, whatever the policy names.

#### Scenario: A publish

- **WHEN** the variables name the act `publish` and the branch `main`
- **THEN** it publishes `main`'s newest merged commit and makes the policy's moves, as `timber publish` with no revision does

#### Scenario: Run on a laptop

- **WHEN** `timber job --codebuild` runs where `CODEBUILD_BUILD_ARN` is not set
- **THEN** it is refused naming that variable, and nothing is read

### Requirement: Each variable is held to its form before its first use

The command SHALL read each variable of the start and of the project itself, and
SHALL refuse, before anything is asked, one that is missing or not in its form:
an `https` address with a host, an owner and a name; an act of the two; a
branch's name as git takes it; `<component>.<installation>`; a path
`in/<32 hex digits>/records.json`; a build's ARN. One that begins with a dash
SHALL be refused.

#### Scenario: A name with a shell's signs

- **WHEN** `TIMBER_BRANCH` is `x$(id)` or `a;b` or `--upload-pack=x`
- **THEN** the first two reach git as one argument or are refused as no branch's name, the third is refused, and no shell is started

#### Scenario: An act that is none

- **WHEN** `TIMBER_ACT` is `follow`
- **THEN** it is refused naming `publish` and `apply`

#### Scenario: Both names at once

- **WHEN** the act is `publish` and `TIMBER_INSTALLATION` is not empty
- **THEN** it is refused naming both variables

### Requirement: The build reads the repository at its forge

The build SHALL ask the forge for the repository, its number and its default
branch, and clone it whole, with a token for that one repository. It SHALL take
the policy from the default branch's landed head as the forge holds it, and
nothing of the source or of the policy from the start
(`a-confined-executor-is-started-with-names-alone`).

#### Scenario: A policy that the starter changed

- **WHEN** a computer starts a build from a checkout whose own policy lets another signer move `stable`
- **THEN** the build judges by the default branch's policy at the forge

#### Scenario: A repository that the App does not cover

- **WHEN** the pool's App is not installed on the repository
- **THEN** the build is refused naming the repository, also where anyone can read it, and nothing is signed

### Requirement: The token is for one repository and stands in no file

The build SHALL read the App's key from the secret that `POOL_APP_SECRET` names,
and ask GitHub for a token of the one repository that may write its contents and
nothing else. The key and the token SHALL stand in no file, variable, argument,
address or answer, and no deploy tool SHALL see either. A token that ends soon
SHALL be asked for anew (`timber-keeps-no-credential`).

#### Scenario: A deploy tool's view

- **WHEN** a build applies an installation, and the deploy tool prints its variables
- **THEN** they hold no token of the forge, and no name of the secret

#### Scenario: What git is given

- **WHEN** the build clones the repository and pushes a version's tag
- **THEN** no argument of git and no file of the clone holds the token

### Requirement: The policy must name this project

The build SHALL act only where the default branch's policy names, under
`[ci.codebuild]`, the project and the region of the build itself. A publish SHALL
need `[publish] runs` to name `codebuild`, and a branch that is the default one
or that a channel pattern names; an apply SHALL need an installation whose `runs`
names `codebuild`. Anything else SHALL be refused naming what the policy says.

#### Scenario: A repository that names no pool

- **WHEN** the App covers the repository, and its policy holds no `[ci.codebuild]`
- **THEN** the build is refused, and nothing is signed or deployed

#### Scenario: A branch that the policy does not govern

- **WHEN** a publish of `topic/x` is asked, and no channel pattern names it
- **THEN** it is refused naming `topic/x`

#### Scenario: An installation that GitHub applies

- **WHEN** an apply of `shop.live` is asked, and its `runs` names `github-actions`
- **THEN** it is refused naming `shop.live` and `github-actions`

### Requirement: The build reads its records from what it was handed

The build SHALL open no drive's store and hold no token for one. Its drive store
SHALL answer the publishes, chains, reports and signed policies of the file that
`TIMBER_RECORDS` names, in their order, and those that the build makes after
them. The core SHALL count each signature as it does on a host
(`no-build-of-a-codebuild-pool-reaches-a-drives-store`).

#### Scenario: A forged record

- **WHEN** the file holds a move of `beta` that no signer of the policy signed, and an installation that follows `beta` is applied
- **THEN** the apply is refused naming the signature, and nothing is deployed

#### Scenario: Records of another repository

- **WHEN** the file names another repository's address than the forge gives
- **THEN** the build is refused naming both

#### Scenario: Two links to one predecessor

- **WHEN** the file holds two moves of one channel that name one predecessor
- **THEN** the chain is refused as a fork naming both

### Requirement: The build says what it can't answer of the drive's store

The build's drive store SHALL answer no place, root or tree of the drive's store,
and the build SHALL hold no copy of an account's ledger. A check that needs one
SHALL be unreadable naming what lacks, as in a job of a forge, and SHALL never be
answered as passed.

#### Scenario: A person's move under a pinned domain

- **WHEN** `stable`'s head is a move that a member signed, the policy pins an account's domain, and an installation that follows `stable` is applied
- **THEN** the apply is unreadable naming the signer, the root and the domain, and nothing is deployed

### Requirement: The build signs with the project's key alone

The build SHALL sign as the key that `POOL_KEY` names, and read no `[signing]` of
its image. Its records SHALL be a publish's claims, the policy's moves and an
installation's report, each naming the repository's address as the forge gives it
and the component.

#### Scenario: A version's claims

- **WHEN** a build publishes `0.3.0` of `shop`
- **THEN** its provenance and its link are signed by `POOL_KEY`'s key, and name the repository's address, the component and the merged commit

#### Scenario: A key that the policy does not list

- **WHEN** the policy names no signer with `POOL_KEY`'s key for a promotion
- **THEN** the version is published, and the move is refused naming the key

### Requirement: A release build builds nothing

A publish in a build SHALL take each file of a version from the registry, by the
digest that a signed result of a passed check names. An output that no such
result names SHALL be refused naming the output and its task, before the
version's tag is made. No task of the repository SHALL run, and no check SHALL be
asked for.

#### Scenario: An output with no result

- **WHEN** `cli`'s output `server` has no signed result at the merged commit
- **THEN** the component is refused naming `server` and its task, no tag is made, and no other program than git ran

#### Scenario: A check that a channel still wants

- **WHEN** `beta` requires a check that has not run for the version
- **THEN** `beta` waits, naming the check, and the build asks nobody to run it

### Requirement: A release build runs no program of the repository

An apply in a build SHALL use the adapters that the image defines and those of
timber's own that run apart from a checkout. It SHALL refuse, before it asks a
target anything, an installation whose adapter the repository defines or runs in
the checkout, and one whose deploy a program of the repository is told of. The
refusal SHALL name the adapter, and say that its installation needs another
`runs`.

#### Scenario: An adapter of the repository's own

- **WHEN** `shop.staging` names `target.fly`, and the policy defines `[adapters.fly]`
- **THEN** the apply is refused naming `fly`, and no program ran

#### Scenario: An adapter that runs in the checkout

- **WHEN** the installation names `target.alchemy`, or `target.cloudflare_workers`
- **THEN** the apply is refused naming that adapter

#### Scenario: An adapter of the image

- **WHEN** the image's bindings file defines `[adapters.rollout]`, which runs apart from a checkout, and the policy defines none of that name
- **THEN** the installation is applied by it

### Requirement: The registry is an AWS one, signed in to by the build's role

The build SHALL write and read the registry that the records' file names, and
SHALL sign in with a token that ECR gives its role, kept in no file. A registry
that is no ECR repository's SHALL be refused naming it, before anything is
published.

#### Scenario: A registry in the pool's account

- **WHEN** the file names `111122223333.dkr.ecr.us-west-2.amazonaws.com/acme`
- **THEN** the version is pushed there, and no Docker configuration is written

#### Scenario: Another registry

- **WHEN** the file names `registry.example.com/acme`
- **THEN** the build is refused naming it, and no tag is made

### Requirement: The last move applied stands where release builds alone write

After an apply judged the channel's move, and before the target is handed the
version, the build SHALL write that move's digest and its own build into
`applied/<repository>/<installation>.json`, on the condition that the file is as
it read it, or is not there. `<repository>` SHALL be the first 32 hexadecimal
digits of the SHA-256 of the forge's host, a line feed and the forge's number
for the repository.

#### Scenario: A first deploy

- **WHEN** no file stands for `shop.staging`, and its first version is applied
- **THEN** the file holds the move's digest and the build's ARN before the deploy tool starts

#### Scenario: A repository that was renamed

- **WHEN** the repository has another name at the forge than at the last deploy
- **THEN** the build reads the same file

#### Scenario: A move that did not count

- **WHEN** the channel's head is refused
- **THEN** the file stays as it was

### Requirement: A deploy never goes back by an old chain

Where the file names a move that no handed chain of the installation's component
holds, the apply SHALL be refused naming that move, though each signature of the
chains counts. Where one holds it, the apply SHALL go on, also where the
channel's head is that same move.

#### Scenario: An old chain

- **WHEN** the file names `m5`, and the chain handed over ends at `m4`
- **THEN** the apply is refused naming `m5`, and no target is handed a version

#### Scenario: A person who goes back

- **WHEN** the chain's head `m6` moves `stable` from `0.5.0` to `0.4.0`, after `m5`
- **THEN** `0.4.0` is applied

#### Scenario: The same move again

- **WHEN** the deploy of `m5` failed, and an apply with the same chain runs
- **THEN** it is applied again

#### Scenario: An installation that follows another channel now

- **WHEN** the landed policy moves `shop.staging` from `beta` to `stable`, and the file names a move of `beta`
- **THEN** the handed chain of `beta` holds that move, and `stable`'s head is applied

### Requirement: Two applies of one installation never run at once

Where the build that the file names still runs, an apply SHALL end and change
nothing, naming that build. Where the file changed since it was read, the apply
SHALL do the same.

#### Scenario: Another build at work

- **WHEN** the file names a build that AWS says is in progress
- **THEN** the apply is refused naming it, and says that a later start applies the version

#### Scenario: Two at one moment

- **WHEN** two builds read the same file, and both write
- **THEN** one write is taken, and the other build hands its target nothing

### Requirement: The build leaves its signed records once

At its end the build SHALL write `runs/<its own build>/records.json`, in the form
`timber-records/1`, once: each record that it signed, in the order it made them,
and the act's answer. It SHALL write the file also where the act was refused or
failed, and SHALL end well where the file is written. Where it can't be written,
the build SHALL fail.

#### Scenario: A publish with a move

- **WHEN** a build published `0.3.0` and moved `beta`
- **THEN** the file holds the publish and then the move, none of the records it was handed, and the answer

#### Scenario: A deploy that failed

- **WHEN** the deploy tool exits 1
- **THEN** the file holds no report, its answer is the failure, and the build ends well

#### Scenario: A file that is there already

- **WHEN** the bucket refuses the write, since the name is taken
- **THEN** the build fails naming the file
