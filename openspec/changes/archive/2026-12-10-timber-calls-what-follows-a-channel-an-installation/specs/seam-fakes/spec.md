## RENAMED Requirements

- FROM: `### Requirement: The fake policy lists a channel that comes after environments`
- TO: `### Requirement: The fake policy lists a channel that comes after installations`

## MODIFIED Requirements

### Requirement: Scriptable per test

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

- **WHEN** a test scripts the fake policy with policies for `beta` of `lib`, which it says moves on each publish, `stable` of `lib` bound to `beta`, and `edge` of no declared component at one revision only
- **THEN** channels at that revision answers `beta` of `lib` moving on each publish, `edge` moving by promotion alone and `stable` of `lib` bound to `beta`, and at another revision only the two of `lib`, with the call recorded and faultable like policy-for

#### Scenario: A scripted following channel that takes prereleases

- **WHEN** a test scripts the fake policy with `nightly` moving on each publish with prereleases
- **THEN** channels answers `nightly` moving on each publish with prereleases

#### Scenario: A scripted given held off

- **WHEN** a test scripts the fake policy with `canary` held off, moving on each publish, with the line `[channels.canary]`, and scripts no other
- **THEN** the channels answer carries `canary` held, with how it would move and its line, apart from the channels in force, which do not include it, and a fake scripted with none held carries an empty list held, the one call recorded and faultable as before

#### Scenario: The fake keeper's two components

- **WHEN** a test appends a promotion to `beta` of `lib` on the fake keeper
- **THEN** the chain of `beta` of `lib` holds it, and the chain of `beta` of `web` and of `beta` of no declared component are absent

### Requirement: The fake target answers the head it is handed

The fake target SHALL answer desired with the head the core hands it,
as a target that is pushed to does (88), and SHALL hold, per
installation, what it runs, or that it cannot be read, as a test sets.
Every call SHALL be recorded.

#### Scenario: The head handed

- **WHEN** the fake target's desired is asked with a head answering `i2`, and with one answering the channel empty
- **THEN** the first answers `i2` and the second absent

### Requirement: The fake target holds no marker where a test says so

Where a test says the fake target holds no marker, current and report
SHALL answer unreadable naming why after any apply, never the digest
applied (119).

#### Scenario: A fake that holds no marker

- **WHEN** a test says the fake target holds no marker, and a version is applied to an installation
- **THEN** current and report answer unreadable naming why, and the apply is recorded

### Requirement: The fake target reads only the settings a test lets it

The fake target SHALL read only the settings keys a test lets it read,
answering desired, current and apply unreadable naming the first other
key of an installation's settings, with nothing applied (45).

#### Scenario: A settings key the fake does not read

- **WHEN** a test lets the fake read `cache`, and an installation's settings hold `cache` and `token`
- **THEN** apply answers unreadable naming `token`, and nothing is applied

### Requirement: The fake policy lists a channel that comes after installations

A test SHALL be able to script the fake policy with a bound channel
coming after the installations it names, and with a policy for that
channel requiring a report of each. The fake policy SHALL answer both
as scripted, recording each call and faultable like every other (B.5).

#### Scenario: second scripted after first

- **WHEN** a test scripts `second` bound to `first`'s channel and coming after `first`, with a policy requiring a report of `first` by `deployer`
- **THEN** channels answers `second` coming after `first`, and policy-for `second` answers that requirement, both calls recorded

### Requirement: The fake keeper keeps policies

The fake keeper SHALL keep in memory each policy it is given, holding
one once where its newest declares the same installations and channels
while it is reachable, and writing it whatever it holds once a test
makes it unreachable, as the keeper's contract says. It SHALL answer
them back, record each call, and let a test script a policy's record
refused or unreadable while the other records are held.

#### Scenario: A policy kept

- **WHEN** the core records a policy through the fake keeper
- **THEN** the fake keeper's calls name the record with the policy's revision, its installations and its channels, and its policies answer it

#### Scenario: A policy's record scripted unreadable

- **WHEN** a test scripts the fake keeper's record of a policy unreadable with the words `disk full`
- **THEN** recording a policy answers unreadable with `disk full`, the fake keeper holds no policy, and a publish recorded meanwhile is held

## REMOVED Requirements

### Requirement: The fake policy answers the environments a test sets

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The fake policy answers the installations a test sets".

## ADDED Requirements

### Requirement: The fake policy answers the installations a test sets

The fake policy SHALL answer installations, at a revision, the
installations a test set for that revision, ordered by component and then
name, each with its channel, whether it waits, its approvers and its
target's profile and settings, and an empty list at a revision given
none; the call SHALL be recorded and faultable as policy-for and
channels are (136).

#### Scenario: Installations set by the test

- **WHEN** a test sets `cache` of `web`, following `beta` of `web` with the target `nix_cache` and settings, at one revision, and asks installations at that revision and another
- **THEN** the first answer is `cache` of `web` as set, and the second an empty list

#### Scenario: Installations made to fail

- **WHEN** a test scripts installations to answer unreadable
- **THEN** installations answers unreadable carrying the scripted words, and the call is recorded
