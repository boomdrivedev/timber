# policy-moves Specification

## Purpose
`timber follow`, the move the policy makes, which a host that signs as one
of the channel's promoters runs as a step of its own after a publish: each
channel that follows each
publish, on a publish, and each channel an `after` makes, on its
installations' reports, each checked as every move is and signed by one
of the channel's promoters (`a-channel-move-is-signed-by-whoever-makes-it`).

## Requirements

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

- **WHEN** `[channels.lts]` names `promotes_from = "stable"` and `policy = "manual"`, and `timber follow 0.2.0` runs
- **THEN** `beta` moves, `lts` does not and is not answered, and `lts` moves only at a person's move

#### Scenario: A publish with no follow

- **WHEN** `0.2.0` is published, `beta` follows each publish, and `timber follow` does not run
- **THEN** `beta` names nothing new, and its chain holds no new promotion

### Requirement: The policy's move reads the newest landing that is known

The landed head that `timber follow` reads SHALL be the governed branch's
newest landing, also where the clone's own branch is behind it. Where the
landing's remote does not answer, it SHALL be the newest that the clone last
read. The move SHALL then go on, and SHALL warn with the remote's words and
with the commit and the time that the policy is from, since each apply judges
the move again.

#### Scenario: A clone behind another's merge

- **WHEN** another clone landed a policy that makes `beta` manual, and `timber follow 0.2.0` runs in a clone whose own `main` lacks it
- **THEN** `beta` does not move, and the answer's `policy_at` is the newer landing

#### Scenario: A remote that does not answer

- **WHEN** the landing's remote does not answer, and `timber follow` runs, with a version or with none
- **THEN** it goes on by the newest policy that the clone read, and its warnings hold the remote's words and `The policy and its roots are from <commit>, read <time>. A newer one may have merged.`

#### Scenario: A pull, and then no remote

- **WHEN** a pull brought a landing that timber's own copy of the remote lacks, the clone's `main` holds a commit over it that never landed, the remote goes away, and `timber follow` runs
- **THEN** it goes on by the policy at the pulled landing, and its warning says `merged <time>`, the commit's, in place of `read <time>`

### Requirement: A branch's move moves that branch's own channel alone

Where `timber follow` goes by another branch than the default one, with a version
or with none, and where a publish of that branch moves channels, it SHALL move the
branch's own channel alone
(`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`). Any other
channel that the branch's policy names SHALL be left out of the answer.

#### Scenario: A bolt whose policy moves beta

- **WHEN** `bolt/x`'s policy has `beta` and `alpha/x` follow each publish, and 0.3.0 is published on `bolt/x`
- **THEN** `alpha/x` moves to 0.3.0, and `beta` stays where it is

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

- **WHEN** `[channels.alpha]` names `prereleases = true`, `[channels.rc]` names `promotes_from = "alpha"`, and `timber follow 1.3.0-pre.2` runs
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
component that the channels answer lists as made by an `after` whose
installation names no `soak_time`, read the newest counted report of
each installation it comes after, and where every one names one index
SHALL move the channel to that index as the policy's move, whatever
binding the installations have (37, 43, 91,
`an-after-channel-moves-only-to-what-every-environment-last-reported`). <!-- boom: allow environment -->

#### Scenario: second follows first

- **WHEN** `second` comes after `first`, `first`'s newest report names `0.4.0`'s index, and `timber follow` runs
- **THEN** `second`'s channel moves to `0.4.0`

#### Scenario: An apply moves nothing

- **WHEN** `first` is applied at `0.4.0` and signs its report, and `timber follow` does not run
- **THEN** `second`'s channel does not move

#### Scenario: A channel that soaks is no move on reports

- **WHEN** `eu` comes after `us` and names `soak_time = "1h"`, `us`'s newest report names `0.4.0`'s index, converged ten minutes before, and `timber follow` runs
- **THEN** `eu`'s channel does not move to `0.4.0`, and its answer waits naming the soak of `us`

### Requirement: The channel is never moved ahead of what was last reported

The policy's move SHALL never move a channel an `after` makes to a
version newer than one an installation it comes after last reported it
runs, and where its installation names no `soak_time`, to none that
installation did not last report, even on a report that counts but is
not its newest. It SHALL take the version only from among those its
bound channel has held (37, 83).

#### Scenario: An older report of a newer version

- **WHEN** `first` reported `0.4.0`, then was moved back and reported `0.3.0`, and `timber follow` runs
- **THEN** `second`'s channel is moved to `0.3.0`, never to `0.4.0`

#### Scenario: A soak of the version before the newest

- **WHEN** `eu` comes after `us` and names `soak_time = "1h"`, and `us` reported `0.3.0` converged two hours before and `0.4.0` converged ten minutes before, and `timber follow` runs
- **THEN** `eu`'s channel moves to `0.3.0`, whose soak holds, and not to `0.4.0`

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
reports, waiting naming the version and the requirement it wants, or
refused or unreadable naming why (57, 58). A refused channel SHALL leave
the others' moves standing, the publish SHALL stand whichever channels
move, and nothing SHALL be retried (35, core.6).

#### Scenario: One moves and one is refused

- **WHEN** two channels come after `first`, the second's policy wants a review the version lacks, and `timber follow` runs
- **THEN** the first channel moves, and the second's answer is refused naming the review

#### Scenario: The publish stands

- **WHEN** `beta` and `alpha` follow each publish, `alpha` requires a review `1.3.0` lacks, and `timber follow 1.3.0` runs
- **THEN** `beta` moves, `alpha`'s answer is refused naming the review, and `1.3.0` stays offered with exactly the claims it was offered with and `beta`'s promotion

#### Scenario: One moves and one waits

- **WHEN** `beta` follows each publish, `stable` is auto, bound to `beta` and requires a soak of `staging` for `48h`, and `timber follow 1.4.3` runs
- **THEN** `beta` moves to `1.4.3`, and `stable`'s answer waits naming `1.4.3` and the soak of `staging`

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

Where a channel's head that counts already moved it to the index the policy's
move would move it to, the move SHALL sign and append nothing, its answer
SHALL say the channel is there already, and the store SHALL be brought
to the promotion chain. Run again with nothing new, `timber follow` SHALL append
nothing (`an-after-channel-moves-only-to-what-every-environment-last-reported`).

#### Scenario: A channel already at the version

- **WHEN** the head of `beta`'s chain is already a promotion to `0.2.0`'s index, and `timber follow 0.2.0` runs
- **THEN** nothing is signed, appended or moved, and the answer for `beta` says it was there already

#### Scenario: A run on reports with nothing new

- **WHEN** `timber follow` moved `second` to `0.4.0` on `first`'s report, and runs again before any installation reports anything new
- **THEN** nothing is appended to `second`'s chain, and the answer for `second` says it is there already

### Requirement: A head that does not count is moved from anew

A head that does not count SHALL never be answered as there already, for the
policy's move and for a person's ask alike. The move SHALL be made anew
after it, to the head's own version too. Where it cannot be told whether the
head counts, no move SHALL be made anew over it. A person's head whose
standing the host cannot read SHALL be taken there, by the policy's move, as
one that counts.

#### Scenario: A promoter moves the channel to the same version

- **WHEN** the head of `beta`'s chain moved it to `0.2.0`, signed by no promoter of `beta`, and `main`'s job runs `timber follow 0.2.0`
- **THEN** a move of `beta` to `0.2.0` that `main` signed is appended after it, and `beta`'s name follows

#### Scenario: A head by a key revoked since

- **WHEN** `studio`'s key moved `beta` to `0.2.0`, the key was revoked with no head before the revocation that holds the move, and `main`, another promoter, runs `timber follow 0.2.0`
- **THEN** `beta`'s chain takes `main`'s move to `0.2.0` after `studio`'s

#### Scenario: A head that counts

- **WHEN** a head of the store's own tree holds `studio`'s move before the revocation, and `main` runs `timber follow 0.2.0`
- **THEN** nothing is appended, and the answer for `beta` says it was there already

### Requirement: A version of the bound channel is passed over where no counted move held it

A move on requirements SHALL pass over a version to which no move of the
bound channel that counts moved it, for the next older version that one did.
Where every version is passed over, the move SHALL be refused naming the
newest move of the bound channel to the newest of them and why it does not
count (`move-checks`).

#### Scenario: An older version that beta held

- **WHEN** the one move of `beta` to `0.3.0` does not count, its move to `0.2.0` does, and every requirement of `stable` holds for both
- **THEN** `timber follow` moves `stable` to `0.2.0`

### Requirement: A channel whose installations disagree is held

Where a channel's installation names no `soak_time`, and the newest
reports of the installations it comes after name different indexes, or
one is absent or unreadable, the policy's move SHALL not move the
channel. Its answer SHALL name each installation and what it last
reported, or its absent or unreadable answer (58).

#### Scenario: Two installations that disagree

- **WHEN** `eu` comes after `us` and `asia`, both following `stable`, `us` last reported `0.4.0` while `asia` last reported `0.3.0`, and `timber follow` runs
- **THEN** `eu`'s channel does not move, and its answer names `us` at `0.4.0` and `asia` at `0.3.0`

#### Scenario: Two installations that disagree, each soaked

- **WHEN** `eu` comes after `us` and `asia` and names `soak_time = "1h"`, `us` has run `0.3.0` or later for two hours and last reported `0.4.0`, `asia` has run `0.3.0` for two hours, and `timber follow` runs
- **THEN** `eu`'s channel moves to `0.3.0`, whose soak holds on both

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

- **WHEN** `[channels.lts]` names `promotes_from = "stable"`, `stable` is manual and its chain holds no promotion to `0.2.0`, and `timber follow 0.2.0` runs
- **THEN** `beta` moves, and `lts` is not answered and its chain holds no new promotion

#### Scenario: A version its bound channel held before

- **WHEN** `[channels.lts]` names `promotes_from = "stable"`, `beta` is at `0.2.0`, a person moved `stable` to `0.2.0`, and `timber follow 0.2.0` runs
- **THEN** `beta` is there already, and `lts` moves to `0.2.0`, naming `ci` as its asker's kind and the publish as its cause

### Requirement: A policy's move that is refused is recorded

A channel's move that `timber follow` answers refused SHALL be recorded
through the drive store as a refusal of the act `promote`, naming the
channel, its component, the version, the revision of the policy, the
refusing source and its words verbatim. A channel held, waiting,
already there, or answered unreadable SHALL record none. A drive store
that cannot record a refusal SHALL leave the answer as it is, with the
drive store's words beside it.

#### Scenario: beta refused for a review

- **WHEN** `timber follow 0.2.0` is refused for `beta` naming a review `0.2.0` lacks
- **THEN** the drive store records one refusal of the act `promote` naming `beta`, its component, `0.2.0` and the review's words, and records no refusal of the act `accept`

#### Scenario: A refusal the drive store cannot record

- **WHEN** `timber follow 0.2.0` is refused for `beta` naming a review, and the drive store's record is faulted unreadable with the words `disk full`
- **THEN** the answer for `beta` is its refusal naming the review, with `disk full` beside it

#### Scenario: A channel that waits records nothing

- **WHEN** `timber follow` answers `stable` waiting on a soak of `staging`
- **THEN** the drive store records no refusal, and `stable`'s chain holds no new promotion

### Requirement: The policy's move on requirements moves each auto channel bound to another

`timber follow` with no version SHALL, for each auto channel of the
component bound to another, made by no `after` or by one whose
installation names `soak_time`, judge the versions its bound channel's
chain moved to that are newer, by semantic version, than the one it is
at, newest first, and move it as the policy's move to the first for
which every requirement holds
(`stable-moves-once-every-requirement-of-its-policy-holds`,
`a-soak-counts-the-versions-after-it`).

#### Scenario: stable moves one soak behind beta

- **WHEN** `stable` is auto, bound to `beta` and requires a soak of `staging` for `48h`, `beta` moved to `1.4.1`, `1.4.2` and `1.4.3`, which `staging` reported converged Monday, Tuesday and Wednesday at 09:00, and `timber follow` runs Wednesday at 09:00
- **THEN** `stable` moves to `1.4.1`, the newest version whose soak holds

#### Scenario: Thursday's run

- **WHEN** `stable` is at `1.4.1`, `staging` reported `1.4.4` converged Thursday 09:00, and `timber follow` runs Thursday at 09:00
- **THEN** `stable` moves to `1.4.2`

#### Scenario: A version older than the one stable is at

- **WHEN** `stable` is at `1.4.2`, `beta` was moved back from `1.4.2` to `1.4.1`, whose soak holds, and `beta`'s chain holds no version newer than `1.4.2`
- **THEN** `stable` is not moved to `1.4.1`, and its answer is that it is there already

#### Scenario: A manual channel is no move on requirements

- **WHEN** `stable` is manual, bound to `beta` and requires a soak of `staging`, and `timber follow` runs
- **THEN** `stable` is not answered, and moves only by a person's move

#### Scenario: eu moves on us's soak and smoke check

- **WHEN** `eu` comes after `us`, names `soak_time = "1h"` and requires a passed test of `smoke` on `us`, `us` has run `0.4.0` for two hours, and `0.4.0`'s index carries that test
- **THEN** `timber follow` moves `eu`'s channel to `0.4.0`

### Requirement: A move on requirements takes no other branch's version

A move on requirements SHALL pass over each version of the bound channel
that is of another branch than the one it goes by, whoever moved that channel
to it (`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: A bolt's version that a person moved beta to

- **WHEN** a person moved `beta` to 9.0.0-bolt.x.1, and `timber follow` runs on `main`
- **THEN** `stable` is not moved to it, and moves to the newest of `main`'s versions on `beta` for which every requirement holds

### Requirement: A move on requirements is held back by no head that does not count

Where the channel's head does not count, a move on requirements SHALL judge
each version that its bound channel's chain moved to, newest first, whether
or not it is newer than the one that the head names.

#### Scenario: A head that does not count at a higher version

- **WHEN** the head of `stable`'s chain names `9.9.9`, no promoter of `stable` signed it, `beta` held `1.4.2`, and every requirement of `stable` holds for it
- **THEN** `timber follow` moves `stable` to `1.4.2`

### Requirement: A move on requirements names each claim as its cause

The policy's move on requirements SHALL name `ci` as its asker's kind
and as its cause the requirements: the promotion of the bound channel's
chain that moved it to the version, then each claim that met a
requirement of the channel's own, in the policy's order, a soak by the
report that started it, each by its digest and each among the claims
the promotion names as counted
(`stable-moves-once-every-requirement-of-its-policy-holds`).

#### Scenario: stable's cause

- **WHEN** `timber follow` moves `stable` to `1.4.1` on a passed test of `e2e` on `staging` and a soak of `staging`
- **THEN** `stable`'s promotion names `ci` and as its cause `beta`'s promotion to `1.4.1`, the test and the report of `staging` that started the soak, by their digests

### Requirement: A channel wanting a requirement waits

On the move on requirements, where no version counts, a channel's
answer SHALL wait, naming the newest version judged and the first
requirement it wants, a soak with how long it ran, with nothing signed,
appended or recorded. On a publish or on reports, a version wanting a
required check, a test naming an installation, or a soak, SHALL wait in
the same way, and one wanting any other claim alone SHALL be refused as
before.

#### Scenario: stable waits on staging's soak

- **WHEN** `stable` is auto, bound to `beta` and requires a soak of `staging` for `48h`, and `staging` has run `1.4.1` or later for `20h`
- **THEN** `timber follow`'s answer for `stable` waits naming `1.4.3`, the soak of `staging`, `48h` and `20h`, and nothing is appended

#### Scenario: stable waits on a review on the move on requirements

- **WHEN** `stable` is auto, bound to `beta` and requires a review that no version `beta` held carries, and `timber follow` runs with no version
- **THEN** `stable`'s answer waits naming the newest version and the review, and no refusal is recorded

#### Scenario: A canary waits on its smoke check on reports

- **WHEN** `eu` comes after `us`, names no `soak_time` and requires a passed test of `smoke` on `us`, `us` last reported `0.4.0`, whose index carries no such test, and `timber follow` runs
- **THEN** `eu`'s answer waits naming `0.4.0` and the test, and no refusal is recorded

#### Scenario: A canary waits on a soak of its own on reports

- **WHEN** `eu` comes after `us`, names no `soak_time` and requires a soak of `us` for `2h` in its installation's `require`, `us` last reported `0.4.0`, converged ten minutes before, and `timber follow` runs
- **THEN** `eu`'s channel does not move, its answer waits naming `0.4.0` and the soak of `us`, and no refusal is recorded

#### Scenario: stable waits on its checks on a publish

- **WHEN** `stable` is auto, bound to `beta` and requires `cli:test-tools` and `cli:test-e2e`, and `timber follow 1.4.3` moves `beta` to a version at whose revision neither is recorded
- **THEN** `stable`'s answer waits naming `1.4.3` and both checks missing, `timber follow` exits 0, and no refusal is recorded

#### Scenario: A canary waits on a check on reports

- **WHEN** `eu` comes after `us` and requires the check `cli:test-e2e`, `us` last reported `0.4.0`, at whose revision `cli:test-e2e` is not recorded, and `timber follow` runs
- **THEN** `eu`'s answer waits naming `0.4.0` and `cli:test-e2e` missing, and no refusal is recorded

### Requirement: A channel that soaks still follows its installations back

A channel an `after` makes whose installation names `soak_time` SHALL
still move back at once where every installation it comes after last
reported one version older than the one it names, as the policy's move
on their reports, with no soak, since a soak gates only a move forward
(`a-soak-counts-the-versions-after-it`).

#### Scenario: eu back with us

- **WHEN** `eu` comes after `us`, names `soak_time = "1h"` and is at `0.4.0`, and `us`'s channel is moved back to `0.3.0`, which `us` reports
- **THEN** `timber follow` moves `eu`'s channel back to `0.3.0`, its cause `us`'s report

### Requirement: A move on reports judges a soak on a move forward alone

Every check of a move on reports SHALL judge each soak the channel
requires as a report of its installation where the move is back, to a
version older than the one it moves from, and as a soak where it is
forward, whether or not the channel's installation names `soak_time`
(`a-soak-counts-the-versions-after-it`).

#### Scenario: A canary's own soak on a move back

- **WHEN** `eu` comes after `us`, names no `soak_time`, requires a soak of `us` for `2h` and is at `0.4.0`, and `us`'s channel is moved back to `0.3.0`, which `us` reports
- **THEN** `timber follow` moves `eu`'s channel back to `0.3.0` at once

### Requirement: A channel that waits for checks alone moves by itself

An auto channel bound to another whose policy requires checks alone SHALL
move, at `timber follow` with no version and with no person's act, to the
newest version its bound channel held that is newer than its own and
meets every check
(`stable-moves-once-every-requirement-of-its-policy-holds`,
`mains-ci-job-runs-timber-follow-after-its-publish`).

#### Scenario: The newest version lacks one

- **WHEN** `stable` is at `1.4.0` and requires `cli:test-tools` and `cli:test-e2e`, `beta` held `1.4.1`, `1.4.2` and `1.4.3`, the first two meet both checks, and `1.4.3` meets `cli:test-tools` alone
- **THEN** `timber follow` moves `stable` to `1.4.2`

#### Scenario: A version that failed is passed over

- **WHEN** `cli:test-e2e` failed at `1.4.2`'s revision, `1.4.1` meets both checks, and `1.4.3` has no result
- **THEN** `timber follow` moves `stable` to `1.4.1`

#### Scenario: The cause of the move

- **WHEN** `timber follow` moves `stable` to `1.4.2` on both checks
- **THEN** its promotion names as its cause `beta`'s promotion to `1.4.2` and then each signed result that met a check, in the policy's order, by their digests

### Requirement: A wait for checks prints each one

`timber follow` SHALL print, on the line of a channel that waits for
checks, the version and each check not met as missing or as failed, and
SHALL carry them in its JSON.

#### Scenario: One missing and one failed

- **WHEN** `stable` waits for `1.4.3`, `cli:test-tools` missing and `cli:test-e2e` failed by `forge`
- **THEN** its line names `1.4.3`, `cli:test-tools` missing and `cli:test-e2e` failed by `forge`, and its JSON names both with the same standing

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
