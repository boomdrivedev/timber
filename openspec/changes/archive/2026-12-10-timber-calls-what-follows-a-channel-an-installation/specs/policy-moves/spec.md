## RENAMED Requirements

- FROM: `### Requirement: The channel follows its environments back`
- TO: `### Requirement: The channel follows its installations back`

- FROM: `### Requirement: A move on reports requires a counted report of each environment`
- TO: `### Requirement: A move on reports requires a counted report of each installation`

## MODIFIED Requirements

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
predecessor, held by the ledger before the store is written (33, 34,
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

### Requirement: A move the policy has made already appends nothing

Where a channel's head already moved it to the index the policy's move
would move it to, the move SHALL sign and append nothing, its answer
SHALL say the channel is there already, and the store SHALL be brought
to the ledger. Run again with nothing new, `timber follow` SHALL append
nothing (`an-after-channel-moves-only-to-what-every-environment-last-reported`).

#### Scenario: A channel already at the version

- **WHEN** the head of `beta`'s chain is already a promotion to `0.2.0`'s index, and `timber follow 0.2.0` runs
- **THEN** nothing is signed, appended or moved, and the answer for `beta` says it was there already

#### Scenario: A run on reports with nothing new

- **WHEN** `timber follow` moved `second` to `0.4.0` on `first`'s report, and runs again before any installation reports anything new
- **THEN** nothing is appended to `second`'s chain, and the answer for `second` says it is there already

## REMOVED Requirements

### Requirement: A channel whose environments disagree is held

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A channel whose installations disagree is held".

## ADDED Requirements

### Requirement: A channel whose installations disagree is held

Where the newest reports of the installations a channel comes after name
different indexes, or one is absent or unreadable, the policy's move
SHALL not move the channel. Its answer SHALL name each installation and
what it last reported, or its absent or unreadable answer (58).

#### Scenario: Two installations that disagree

- **WHEN** `eu` comes after `us` and `asia`, both following `stable`, `us` last reported `0.4.0` while `asia` last reported `0.3.0`, and `timber follow` runs
- **THEN** `eu`'s channel does not move, and its answer names `us` at `0.4.0` and `asia` at `0.3.0`
