## MODIFIED Requirements

### Requirement: A publish records the policy its landing declares

Once the root is read, and before any component is derived, a publish
SHALL read the channels and the installations the policy declares at the
landed revision and hand them to the keeper as that revision's and
branch's policy, whatever it then publishes (65, 131, 136,
`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
start nothing the policy names
(`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A policy recorded before the version

- **WHEN** a revision whose policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }` is published as `0.2.0` of `lib`
- **THEN** the fake keeper records the policy, naming the revision, the branch, `srv`, `beta` and what runs its apply, before it records the publish of `0.2.0`, and the fake target records no call

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares `srv`
- **THEN** every component is answered unchanged, and the fake keeper holds the policy naming `srv`

#### Scenario: One component asked for

- **WHEN** a publish names `lib` in a repository that declares `lib` and `web`, each with an installation
- **THEN** the policy recorded names both installations, each with its component

#### Scenario: A revision not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the fake policy is asked nothing, and the fake keeper records no policy

#### Scenario: A publish under a root left

- **WHEN** a publish runs from a checkout whose record marks its root left
- **THEN** the publish is refused as before, and the fake keeper records no policy

### Requirement: A publish answers the policy it handed the keeper

A publish's answer SHALL name the policy it handed the keeper: the
revision and branch, each installation with its component, the channel it
follows and what runs its apply or none, and each channel in force with
its component, the channel it is bound to or none and the installations
it comes after; or why it handed none. A publish refused whole SHALL
name no policy (57).

#### Scenario: The policy in the answer

- **WHEN** a revision whose policy declares `eu` after `us` is published and its answer is read as JSON
- **THEN** the answer's `policy` is an answer naming the revision, `us` and `eu` each with its channel, and the channel `eu` bound to `us` and coming after `us`

## REMOVED Requirements

### Requirement: A policy that cannot be read or held stops no component

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A policy whose channels or installations cannot be read or held stops no component".

## ADDED Requirements

### Requirement: A policy whose channels or installations cannot be read or held stops no component

A policy whose channels or installations the policy seam answers
unreadable or absent, or that the keeper cannot hold, SHALL be answered
apart in the publish's answer with its source's words, and every
component SHALL be published as it would be otherwise. No refusal SHALL
be recorded for it, since an answer absent or unreadable records none
(58, 59).

#### Scenario: Installations that cannot be read

- **WHEN** the fake policy answers the installations unreadable with the words `bad table`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and recorded, the publish's policy answers unreadable with `bad table`, and the fake keeper holds no policy and no refusal

#### Scenario: A keeper that cannot hold the policy

- **WHEN** the fake keeper's record of a policy is scripted unreadable with the words `disk full`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and its publish recorded, and the publish's policy answers unreadable with `disk full`
