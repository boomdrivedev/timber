## MODIFIED Requirements

### Requirement: The policy's move on a publish moves each channel that follows each publish

`timber follow <version>`, which main's CI job runs after its publish,
SHALL move each auto channel of the version's component bound to no
other and coming after no installation to the version's index, as the
policy's move, for the branch and component it is given, and no manual
channel (`publish-offers-only-what-the-verdicts-name-and-moves-nothing`). A
publish SHALL move no channel, and SHALL tell nothing to move one (20,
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

### Requirement: The channels that follow each publish come from the policy seam

The policy's move on a publish SHALL read, at the governed branch's
landed head, which channels it moves from the policy seam's channels
answer alone: each auto channel of the version's component that comes
after no installation, with the channel it is bound to where it is bound
(125, 131, `a-channel-is-its-component-and-its-name`). It SHALL read no
key of the policy file itself, and SHALL find each channel's promoters
through the policy for that channel (core.1, core.2, core.7).

#### Scenario: beta follows each publish with no line written

- **WHEN** the policy at the branch's head writes no channel in a repository of one component, and `timber follow 0.2.0` runs
- **THEN** `beta` moves to `0.2.0`, and `stable` does not

#### Scenario: Two components' beta

- **WHEN** the repository declares `lib` and `web`, and `timber follow 0.2.0 --component lib` runs
- **THEN** `beta` of `lib` moves to `0.2.0`, and `beta` of `web` does not

#### Scenario: A channels answer that cannot be read

- **WHEN** the policy's channels answer is unreadable at the branch's head
- **THEN** `timber follow`'s answer is unreadable with the policy's words, and no channel moves

### Requirement: A prerelease moves only the channels that take prereleases

The policy's move on a publish SHALL move, of the auto channels bound
to no other, every one for a release, and for a prerelease only those
the channels answer says take prereleases; an auto channel bound to
another SHALL take a prerelease only where its bound channel held it
(C.10, 131). A version is a prerelease where the version rule made it
one, its semantic version carrying a prerelease part (21).

#### Scenario: A prerelease

- **WHEN** `[channels.alpha]` names `prereleases = true`, and `timber follow 1.3.0-pre.2` runs
- **THEN** `alpha` moves to it, and `beta` does not and holds no new promotion

#### Scenario: A release

- **WHEN** `[channels.alpha]` names `prereleases = true`, and `timber follow 1.3.0` runs
- **THEN** both `alpha` and `beta` move to it

#### Scenario: A prerelease along its bound channel

- **WHEN** `[channels.alpha]` names `prereleases = true`, `[channels.rc]` names `bound_to = "alpha"`, and `timber follow 1.3.0-pre.2` runs
- **THEN** `alpha` moves to it, then `rc` moves to it, and `beta` does not

### Requirement: The policy's move names main's CI job and its cause

The policy's move SHALL name `ci`, main's CI job, as its asker's kind,
and its cause: on a publish, the version's revision and the index its
name resolved to, for a channel bound to another as for one bound to
none; on reports, the digest of each report it moved on, each among the
claims the promotion names as counted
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

### Requirement: The policy's move on a publish moves each auto channel bound to another along what it held

`timber follow <version>` SHALL move each auto channel of the version's
component that is bound to another and comes after no installation to
the version's index, as the policy's move, where its bound channel's
chain holds a promotion to that index, taking it after the channel it is
bound to, so the same run's move of that channel counts. One whose bound
channel's chain holds none SHALL not be moved or answered (37, 83).

#### Scenario: stable made auto follows beta

- **WHEN** `[channels.stable]` names `policy = "auto"`, `0.2.0` carries every claim the policy requires, and `timber follow 0.2.0` runs
- **THEN** `beta` moves to `0.2.0`, then `stable` moves to `0.2.0`, and the answer names both promotions, `beta`'s first

#### Scenario: stable waits on its own claim

- **WHEN** `[channels.stable]` names `policy = "auto"` and requires a verdict of `slow:test` that `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` moves, and the answer for `stable` is refused naming the required verdict, with nothing appended to `stable`'s chain

#### Scenario: A version its bound channel refused

- **WHEN** `[channels.stable]` names `policy = "auto"`, `beta` requires a review that `0.2.0` lacks, and `timber follow 0.2.0` runs
- **THEN** `beta`'s answer is refused naming the review, `stable` is not answered, and neither chain holds a new promotion

#### Scenario: An auto channel bound to a manual one

- **WHEN** `[channels.lts]` names `bound_to = "stable"`, `stable` is manual and its chain holds no promotion to `0.2.0`, and `timber follow 0.2.0` runs
- **THEN** `beta` moves, and `lts` is not answered and its chain holds no new promotion

#### Scenario: A version its bound channel held before

- **WHEN** `[channels.lts]` names `bound_to = "stable"`, `beta` is at `0.2.0`, a person moved `stable` to `0.2.0`, and `timber follow 0.2.0` runs
- **THEN** `beta` is there already, and `lts` moves to `0.2.0`, naming `ci` as its asker's kind and the publish as its cause
