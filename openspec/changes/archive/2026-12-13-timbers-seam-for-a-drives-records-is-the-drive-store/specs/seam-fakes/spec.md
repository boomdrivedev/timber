## RENAMED Requirements

- FROM: `### Requirement: The fake keeper answers as last read`
- TO: `### Requirement: The fake drive store answers as last read`

- FROM: `### Requirement: The fake roots bind a store and a keeper per root`
- TO: `### Requirement: The fake roots bind a store and a drive store per root`

- FROM: `### Requirement: The fake keeper keeps publishes, reports and refusals`
- TO: `### Requirement: The fake drive store keeps publishes, reports and refusals`

- FROM: `### Requirement: The fake keeper keeps policies`
- TO: `### Requirement: The fake drive store keeps policies`

- FROM: `### Requirement: The fake keeper takes another host's append between a move's appends`
- TO: `### Requirement: The fake drive store takes another host's append between a move's appends`

- FROM: `### Requirement: The fake keeper keeps signed policies`
- TO: `### Requirement: The fake drive store keeps signed policies`

## REMOVED Requirements

### Requirement: A fake keeps its seam's contract

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

### Requirement: Scriptable per test

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

## MODIFIED Requirements

### Requirement: Scripted faults the core must catch

The fakes SHALL let a test script what the core is bound to detect: a
store holding other bytes under a digest (2), a build leaving an output
unmade or failed (74, 16), a signer whose identity has expired (81) or
an attestation whose bytes were changed after signing, a projection
whose packing is not the same twice (87), and a drive store holding a fork
(105).

#### Scenario: Other bytes under a digest

- **WHEN** a test makes the fake store hold other bytes under a digest it holds
- **THEN** read of that digest answers those other bytes, so the core can refuse naming both

#### Scenario: An attestation changed after signing

- **WHEN** an envelope the fake signer made has its claim changed, and is verified against that signer
- **THEN** verify refuses it

#### Scenario: A fork held

- **WHEN** a test makes the fake drive store hold two claims naming one predecessor
- **THEN** chain refuses naming the fork and both claims

### Requirement: The fake drive store answers as last read

The fake drive store SHALL keep, per channel, the chain as it last answered
it, and once made unreachable SHALL answer a channel it has answered
with that chain, the time it answered by the fakes' clock and the words
it was made unreachable with, and a channel it never answered
unreadable with those words; append SHALL then be unreadable (C.13,
C.14). Every chain it answers while reachable SHALL say it was read from
the drive store itself.

#### Scenario: Unreachable after a read

- **WHEN** the fake drive store answers `stable`'s chain, is made unreachable with the words `ref unreadable`, and is asked again
- **THEN** it answers the same claims, the fakes' fixed moment as the time of the first answer, and `ref unreadable`, and an append is unreadable with those words

### Requirement: The fake roots bind a store and a drive store per root

The fake roots SHALL answer the root a test binds, or none, and, asked
for a root left, a fake store and a fake drive store of that root's own,
which a test holds handles to, absent for a root the test bound none
for; and SHALL record every asking (92).

#### Scenario: A root left asked

- **WHEN** a test binds `acme/site` and a root left `acme/app` with a store holding `v1.2.0`, and the core asks for `acme/app`
- **THEN** the core reads `v1.2.0` through that store, and the test's handle sees the asking

### Requirement: The fake drive store keeps publishes, reports and refusals

The fake drive store SHALL keep in memory each publish, report and refusal
it is given, answer them back as the drive store's contract says, record
each call, and answer the sync a test sets, no backend where it sets
none. It SHALL answer its read from the source until a test makes it
unreachable, then as last read at the latest moment it answered from
the source, unreadable where it answered none. A test SHALL be able to
script any of these acts refused or unreadable.

#### Scenario: A refusal kept

- **WHEN** the core records a refused promotion through the fake drive store
- **THEN** the fake drive store's calls name the refusal with its act, its source and its words

#### Scenario: A record scripted unreadable

- **WHEN** a test scripts the fake drive store's record of a publish unreadable with the words `disk full`
- **THEN** recording a publish answers unreadable with `disk full`, the fake drive store holds no publish, and a refusal recorded meanwhile is held

### Requirement: The fake drive store keeps policies

The fake drive store SHALL keep in memory each policy it is given, holding
one once where its newest declares the same installations and channels
while it is reachable, and writing it whatever it holds once a test
makes it unreachable, as the drive store's contract says. It SHALL answer
them back, record each call, and let a test script a policy's record
refused or unreadable while the other records are held.

#### Scenario: A policy kept

- **WHEN** the core records a policy through the fake drive store
- **THEN** the fake drive store's calls name the record with the policy's revision, its installations and its channels, and its policies answer it

#### Scenario: A policy's record scripted unreadable

- **WHEN** a test scripts the fake drive store's record of a policy unreadable with the words `disk full`
- **THEN** recording a policy answers unreadable with `disk full`, the fake drive store holds no policy, and a publish recorded meanwhile is held

### Requirement: The fake drive store takes another host's append between a move's appends

The fake drive store SHALL let a test script a promotion that it appends to a
channel's chain just before its nth append to that channel, as another
host on the drive appends between two appends of one move, so that the
nth append is refused as not after the head.

#### Scenario: Another host's claim before the second append

- **WHEN** a test scripts a claim appended to `stable`'s chain before the fake drive store's second append to it, and a first promotion is appended with no predecessor and a second naming the first
- **THEN** the first is held, the scripted claim is held after it, and the second is refused naming the scripted claim as the head and the second as the promotion it refused

### Requirement: The fake drive store keeps signed policies

The fake drive store SHALL keep in memory each signed policy it is given, once
by its envelope's digest, and SHALL answer them in the order recorded. Once
a test makes it unreachable, it SHALL answer them as last read. It SHALL
record each call, and let a test script a signed policy's record refused
or unreadable.

#### Scenario: A signed policy kept

- **WHEN** the core records a signed policy through the fake drive store
- **THEN** the fake drive store's calls name the record with its revision and its envelope's digest, and its signed policies answer it

#### Scenario: Signed policies as last read

- **WHEN** a test makes the fake drive store unreachable after it holds one signed policy
- **THEN** its signed policies answer that one as last read, with the time and the words the test sets

## ADDED Requirements

### Requirement: Each fake keeps its seam's contract

A fake's answers SHALL keep what Part B says of its seam, so that a
fake passes the conformance suite as a profile must (93): bytes held by
digest and never altered (73), the same bytes put twice held once (66,
5), a name moved only from where it is expected (70), a chain never
reordered (122).

#### Scenario: The same bytes put twice

- **WHEN** the fake store is given the same bytes twice
- **THEN** the second answer names the same digest and says the bytes were held already, and the store holds them once

#### Scenario: A name moved from where it is not

- **WHEN** the fake store is asked to move a name from a digest it is not at
- **THEN** it refuses naming the digest the name is at, and the name stays

#### Scenario: Attestations travel with their digest

- **WHEN** an attestation is attached to a digest the fake store holds
- **THEN** claims-of that digest answers it as attached, and claims-of a digest the store does not hold answers absent

#### Scenario: The drive store refuses a stale predecessor

- **WHEN** two promotions are appended to one channel naming the same predecessor
- **THEN** the first is held at the head and the second is refused naming the first as the head and the second as the promotion it refused

### Requirement: Each fake is scriptable per test

Each fake SHALL be set up by the test that uses it, with what its seam
holds (the revisions a branch has landed and their verdicts, the
outputs a build leaves and their identities and outcomes, the policy
for each audience, each channel with its component, and how each
channel moves, the signers and their identities, a projection's
ecosystem, an installation's channel head and what it runs), and SHALL
share that state with every copy the test hands to the core.

#### Scenario: A landing scripted for one test

- **WHEN** a test scripts the fake landing to have landed one revision on a branch, with two verdicts
- **THEN** landed answers yes for that revision and no for any other, and verdicts-of answers the two verdicts as scripted

#### Scenario: State seen through a copy

- **WHEN** a test keeps one handle to a fake store and puts bytes through a copy of it
- **THEN** the test's handle sees the bytes held

#### Scenario: The fake policy's channels

- **WHEN** a test scripts the fake policy with policies for `beta` of `lib`, which it says is auto, `stable` of `lib` bound to `beta`, and `edge` of no declared component at one revision only
- **THEN** channels at that revision answers `beta` of `lib` auto, `edge` manual and `stable` of `lib` manual and bound to `beta`, and at another revision only the two of `lib`, with the call recorded and faultable like policy-for

#### Scenario: A scripted following channel that takes prereleases

- **WHEN** a test scripts the fake policy with `nightly` auto with prereleases
- **THEN** channels answers `nightly` auto with prereleases

#### Scenario: A scripted auto channel bound to another

- **WHEN** a test scripts the fake policy with `next` of `lib` bound to `beta`, which it says is auto
- **THEN** channels answers `next` of `lib` auto and bound to `beta`, taking no prereleases of its own

#### Scenario: A scripted given held off

- **WHEN** a test scripts the fake policy with `canary` held off, auto, with the line `[channels.canary]`, and scripts no other
- **THEN** the channels answer carries `canary` held, with how it would move and its line, apart from the channels in force, which do not include it, and a fake scripted with none held carries an empty list held, the one call recorded and faultable as before

#### Scenario: The fake drive store's two components

- **WHEN** a test appends a promotion to `beta` of `lib` on the fake drive store
- **THEN** the chain of `beta` of `lib` holds it, and the chain of `beta` of `web` and of `beta` of no declared component are absent
