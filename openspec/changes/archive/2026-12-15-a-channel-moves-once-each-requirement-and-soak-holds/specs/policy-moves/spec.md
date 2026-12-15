## MODIFIED Requirements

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

## ADDED Requirements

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
test naming an installation, or a soak, SHALL wait in the same way, and
one wanting any other claim SHALL be refused as before.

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
