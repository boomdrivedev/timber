# policy-moves Specification

## Purpose
`timber follow`, the move the policy makes, which main's CI job runs as
a step of its own after its publish: each channel that follows each
publish, on a publish, and each channel an `after` makes, on its
installations' reports, each checked as every move is and signed by one
of the channel's promoters (`a-channel-move-is-signed-by-whoever-makes-it`).

## Requirements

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

### Requirement: The policy's move is checked as every move is

Before it signs anything for a channel, the policy's move SHALL make the
check of a move (`move-checks`): its signer checked for its kind, the
version's build record, the version judged against the claims each
version requires and then the channel's own, and the index it moves
from. A claim found wanting SHALL refuse that channel naming the claim,
with nothing signed or appended for it
(`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A channel's own policy refuses

- **WHEN** `beta` follows each publish and requires a review that `0.2.0` does not carry, and `timber follow 0.2.0` runs
- **THEN** `beta` does not move, and the answer for `beta` is refused naming the required review

#### Scenario: A claim each version requires is wanting

- **WHEN** the claims each version requires are a verdict of `test` from `landing`, `0.2.0`'s first output carries none, and `timber follow 0.2.0` runs
- **THEN** `beta` does not move, its answer is refused naming the first output and the required verdict, and nothing is signed or appended

#### Scenario: A version main's workflow did not build

- **WHEN** `0.2.0` was published from a laptop whose key the policy lets claim provenance, and `timber follow 0.2.0` runs in a run of main's workflow
- **THEN** `beta` does not move, its answer is refused naming the first artifact and its build record, and nothing is signed or appended

### Requirement: The policy's move is signed by one of the channel's promoters

The policy's move SHALL be signed by the host's signer, main's CI job's
workflow identity in a run on the governed branch, which SHALL be among
the channel's promoters (9, C.9,
`a-channel-move-is-signed-by-whoever-makes-it`). Where it is not, that
channel's answer SHALL be refused naming the host's signer and the
channel's promoters, before anything is signed, and nothing SHALL be
appended for it. A policy that lets no signer claim a promotion moves no
channel.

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

### Requirement: A following channel moves through the promotion chain first

The policy's move SHALL sign a promotion claim about the index naming
the channel, the versions it moves from and to, its asker's kind and
cause, the policy and claims that satisfied it, when, and its
predecessor; append it after the chain's head through the drive store;
attach it to the index; and only then move the channel's name in the
store (33, 39, 105, core.6, core.15). A refused append or a fork SHALL
be reported, and nothing retried (35, core.34).

#### Scenario: The ledger holds the move before the name

- **WHEN** `timber follow 0.2.0` moves `beta`
- **THEN** the promotion is held at the head of `beta`'s chain, naming the previous head as its predecessor, before the store is asked to move the name `beta`, and the promotion is attached to the index

#### Scenario: A predecessor that is no longer the head

- **WHEN** another promotion of `beta` is appended between the policy's move's read of the chain and its append
- **THEN** the answer for `beta` is refused naming the claim at the head, the store's name `beta` is not moved, and nothing is retried

### Requirement: The policy's move on reports moves each channel an after makes

`timber follow` with no version SHALL, for each channel of the
component that the channels answer lists as made by an `after`, read
the newest counted report of each installation it comes after, and where
every one names one index SHALL move the channel to that index as the
policy's move, whatever binding the installations have (37, 43, 91,
`an-after-channel-moves-only-to-what-every-environment-last-reported`).

#### Scenario: second follows first

- **WHEN** `second` comes after `first`, `first`'s newest report names `0.4.0`'s index, and `timber follow` runs
- **THEN** `second`'s channel moves to `0.4.0`

#### Scenario: An apply moves nothing

- **WHEN** `first` is applied at `0.4.0` and signs its report, and `timber follow` does not run
- **THEN** `second`'s channel does not move

### Requirement: The channel is never moved ahead of what was last reported

The policy's move SHALL never move a channel an `after` makes to a
version that an installation it comes after did not last report it runs,
even on a report that counts but is not that installation's newest. It
SHALL take the version only from among those its bound channel has held
(37, 83).

#### Scenario: An older report of a newer version

- **WHEN** `first` reported `0.4.0`, then was moved back and reported `0.3.0`, and `timber follow` runs
- **THEN** `second`'s channel is moved to `0.3.0`, never to `0.4.0`

### Requirement: The channel follows its installations back

Where every installation a channel comes after last reported a version
older than the one the channel names, the policy's move SHALL move the
channel back to it as any move is made: a promotion naming its
predecessor, held in the promotion chain before the store is written (33, 34,
105).

#### Scenario: S16, back with first

- **WHEN** `first`'s channel is moved back from `0.4.0` to `0.3.0`, `first` converges back and reports `0.3.0`, and `timber follow` runs
- **THEN** `second`'s channel moves back to `0.3.0`, and its chain holds both moves

### Requirement: A move on reports requires a counted report of each installation

The policy for a channel an `after` makes SHALL require, beside the
claims each version requires and its line's claims, a counted report of
each installation it comes after, and a report SHALL count only through a
signer the policy lets claim one (83, 9). A report found wanting SHALL
leave that channel unmoved, with nothing signed or appended.

#### Scenario: The report is from a signer that may not report

- **WHEN** `first`'s only report of `0.4.0` is signed by a signer whose kinds lack `report`, and `timber follow` runs
- **THEN** `first`'s newest report is absent, and `second`'s channel does not move

### Requirement: Each channel is answered on its own

`timber follow`'s answer SHALL carry one answer for each channel it
moves or holds: moved, already there, held with its installations'
reports, or refused or unreadable naming why (57, 58). A refused
channel SHALL leave the others' moves standing, the publish SHALL stand
whichever channels move, and nothing SHALL be retried (35, core.6).

#### Scenario: One moves and one is refused

- **WHEN** two channels come after `first`, the second's policy wants a review the version lacks, and `timber follow` runs
- **THEN** the first channel moves, and the second's answer is refused naming the review

#### Scenario: The publish stands

- **WHEN** `beta` and `alpha` follow each publish, `alpha` requires a review `1.3.0` lacks, and `timber follow 1.3.0` runs
- **THEN** `beta` moves, `alpha`'s answer is refused naming the review, and `1.3.0` stays offered with exactly the claims it was offered with and `beta`'s promotion

### Requirement: A refusal of the policy's whole move is recorded

A refusal that `timber follow` answers for its whole act, the branch's
head or the version's tag revision not landed, or several components
and none named, SHALL be recorded through the drive store as one refusal of
the act `promote`, naming the branch, its head and the version where
the act names one, and no channel. A name that names nothing SHALL
record none.

#### Scenario: A version whose revision did not land

- **WHEN** `timber follow 0.2.0` is run where the revision `0.2.0`'s tag names did not land on the branch
- **THEN** the answer is refused naming the branch and the revision, nothing is signed or appended, and the drive store records one refusal of the act `promote` naming `0.2.0` and no channel

#### Scenario: Several components and none named

- **WHEN** `timber follow 0.2.0` is run with no `--component` in a repository that declares `lib` and `web`
- **THEN** the answer is refused naming both, and the drive store records one refusal of the act `promote` naming `0.2.0` and no component or channel

### Requirement: A move the policy has made already appends nothing

Where a channel's head already moved it to the index the policy's move
would move it to, the move SHALL sign and append nothing, its answer
SHALL say the channel is there already, and the store SHALL be brought
to the promotion chain. Run again with nothing new, `timber follow` SHALL append
nothing (`an-after-channel-moves-only-to-what-every-environment-last-reported`).

#### Scenario: A channel already at the version

- **WHEN** the head of `beta`'s chain is already a promotion to `0.2.0`'s index, and `timber follow 0.2.0` runs
- **THEN** nothing is signed, appended or moved, and the answer for `beta` says it was there already

#### Scenario: A run on reports with nothing new

- **WHEN** `timber follow` moved `second` to `0.4.0` on `first`'s report, and runs again before any installation reports anything new
- **THEN** nothing is appended to `second`'s chain, and the answer for `second` says it is there already

### Requirement: A channel whose installations disagree is held

Where the newest reports of the installations a channel comes after name
different indexes, or one is absent or unreadable, the policy's move
SHALL not move the channel. Its answer SHALL name each installation and
what it last reported, or its absent or unreadable answer (58).

#### Scenario: Two installations that disagree

- **WHEN** `eu` comes after `us` and `asia`, both following `stable`, `us` last reported `0.4.0` while `asia` last reported `0.3.0`, and `timber follow` runs
- **THEN** `eu`'s channel does not move, and its answer names `us` at `0.4.0` and `asia` at `0.3.0`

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

### Requirement: A policy's move that is refused is recorded

A channel's move that `timber follow` answers refused SHALL be recorded
through the drive store as a refusal of the act `promote`, naming the
channel, its component, the version, the revision of the policy, the
refusing source and its words verbatim. A channel held, already there,
or answered unreadable SHALL record none. A drive store that cannot record a
refusal SHALL leave the answer as it is, with the drive store's words beside
it.

#### Scenario: beta refused for a review

- **WHEN** `timber follow 0.2.0` is refused for `beta` naming a review `0.2.0` lacks
- **THEN** the drive store records one refusal of the act `promote` naming `beta`, its component, `0.2.0` and the review's words, and records no refusal of the act `accept`

#### Scenario: A refusal the drive store cannot record

- **WHEN** `timber follow 0.2.0` is refused for `beta` naming a review, and the drive store's record is faulted unreadable with the words `disk full`
- **THEN** the answer for `beta` is its refusal naming the review, with `disk full` beside it
