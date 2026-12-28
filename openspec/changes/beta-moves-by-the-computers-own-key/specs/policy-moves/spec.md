# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The policy's move names main's CI job and its cause`
- TO: `### Requirement: The policy's move names its kind and its cause`

## MODIFIED Requirements

### Requirement: The policy's move on a publish moves each channel that follows each publish

`timber follow <version>`, run after a publish by a host that signs as one of
the channel's promoters, SHALL move each auto channel of the version's
component bound to no other and coming after no installation to the version's
index, as the policy's move, and no manual channel
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`). A publish
SHALL move no channel, and SHALL tell nothing to move one (20,
`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: S3, beta moves on the policy's move

- **WHEN** `0.2.0` is published, `beta` follows each publish, `0.2.0` carries every claim the policy requires, and `timber follow 0.2.0` runs
- **THEN** `beta` names `0.2.0`'s index, and the answer for `beta` names the promotion

#### Scenario: A channel that moves at an asking

- **WHEN** `[channels.lts]` names `bound_to = "stable"` and `policy = "manual"`, and `timber follow 0.2.0` runs
- **THEN** `beta` moves, `lts` does not and is not answered, and `lts` moves only at a person's move

#### Scenario: A publish with no follow

- **WHEN** `0.2.0` is published, `beta` follows each publish, and `timber follow` does not run
- **THEN** `beta` names nothing new, and its chain holds no new promotion

### Requirement: The policy's move is signed by one of the channel's promoters

The policy's move SHALL be signed by the host's signer, a key or a workflow's
identity, which SHALL be among the channel's promoters (9, C.9,
`a-channel-move-is-signed-by-whoever-makes-it`). Where it is not, that
channel's answer SHALL be refused naming the host's signer and the channel's
promoters, before anything is signed, and nothing SHALL be appended for it. A
policy that lets no signer claim a promotion moves no channel.

#### Scenario: A following channel the host may not promote

- **WHEN** the hand-declared `edge` moves on each publish and its policy names `release` as its one promoter, and the host signing as `main` runs `timber follow 0.2.0`
- **THEN** `beta` moves, `edge` does not, and the answer for `edge` is refused naming `main` and `release`

#### Scenario: A host that is no promoter of a channel an after makes

- **WHEN** the host running `timber follow` signs as a signer that is not among `second`'s promoters
- **THEN** the answer for `second` is refused naming the host's signer and the promoters, and nothing is appended

#### Scenario: A policy that lets no signer claim a promotion

- **WHEN** `[signers]` lets no signer claim a promotion, and `timber follow 0.2.0` runs
- **THEN** the answer for `beta` is refused naming the host's signer and that `beta` has no promoter, and no channel moves

#### Scenario: main's workflow signs beta's move

- **WHEN** the policy lists `main` by `https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main` among `beta`'s promoters, and `timber follow 0.2.0` runs in a run of that workflow on `main` whose host binds `[signing]` to the job's workflow identity as `main`
- **THEN** `beta`'s promotion is signed with a certificate for that identity, carries its certificate and the log's entry, names `ci` as its asker's kind, and counts at an apply of an installation on `beta`

#### Scenario: A computer's key signs beta's move

- **WHEN** the policy lists `studio` by its host key among `beta`'s promoters, `0.2.0` was published by a host that signs as `studio`, and `timber follow 0.2.0` runs on that host, outside any workflow
- **THEN** `beta`'s promotion is signed by `studio`'s key, names `ci` as its asker's kind, and counts at an apply of an installation on `beta`

### Requirement: The policy's move names its kind and its cause

The policy's move SHALL name `ci`, the name of the policy's kind of move
whatever executor makes it, as its asker's kind, and its cause: on a publish,
the version's revision and the index its name resolved to, for a channel bound
to another too; on reports, the digest of each report it moved on, each among
the claims the promotion names as counted
(`a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause`).

#### Scenario: beta's approvers and a publish

- **WHEN** `[channels.beta]` names no approvers, `[signers.desk]` is a member that may claim a promotion, and the host signing as `main` runs `timber follow 0.2.0`
- **THEN** `beta` moves, its claim made by `main`, naming `ci` as its asker's kind and as its cause the publish, `0.2.0`'s revision and index

#### Scenario: stable made auto, and a publish

- **WHEN** `[channels.stable]` names `policy = "auto"`, and the host signing as `main` runs `timber follow 0.2.0`
- **THEN** `beta` moves, then `stable`, each claim made by `main`, naming `ci` as its asker's kind and as its cause the publish, `0.2.0`'s revision and index

#### Scenario: second's promotion claim

- **WHEN** the host signing as `deployer` runs `timber follow`, and it moves `second`'s channel on `first`'s report
- **THEN** the promotion is made by `deployer`, names `ci` as its asker's kind and as its cause the reports, naming `first`'s report by its digest, and names that report among the counted claims

## ADDED Requirements

### Requirement: The policy's move states its executor

Each move that the policy makes SHALL state in its signed body the executor
that made it: the name of the signer that it is signed as, and that the
executor was not confined. It SHALL state no confined executor, whatever
machine it runs on, and SHALL name no host
(`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A computer's move

- **WHEN** `timber follow 0.2.0` runs on a host that signs as `studio`
- **THEN** `beta`'s promotion states the executor `studio`, not confined

#### Scenario: A workflow's move on reports

- **WHEN** a workflow's run that signs as `main` moves a channel on its installations' reports
- **THEN** the promotion states the executor `main`, not confined, in the same form
