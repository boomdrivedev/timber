## RENAMED Requirements

- FROM: `### Requirement: A publish answers the policy it handed the keeper`
- TO: `### Requirement: A publish answers the policy it handed the drive store`

- FROM: `### Requirement: The keeper's publish carries its link`
- TO: `### Requirement: The drive store's publish carries its link`

- FROM: `### Requirement: A publish hands the keeper each channel's gate`
- TO: `### Requirement: A publish hands the drive store each channel's gate`

## REMOVED Requirements

### Requirement: A policy whose channels or installations cannot be read or held stops no component

**Reason**: Its words or its scenarios' names gave the drive store its earlier name; the requirement added below holds it whole in the drive store's words.

**Migration**: None: the requirement added below holds the same behavior.

## MODIFIED Requirements

### Requirement: Attestations are held beside their digest

Every claim a publish makes SHALL be attached to the digest it is about
in the store the artifact is offered to, and kept nowhere apart from
that digest (8, core.27), but for the publish's link, which the
drive store's record of the publish also carries whole
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: Nothing attested elsewhere

- **WHEN** a version is published
- **THEN** every envelope the publish signed is answered by claims-of the digest it names as its subject, and the host's record holds no envelope but the link, byte for byte the one claims-of the index answers

### Requirement: A publish offers and does nothing more

A publish SHALL never accept, promote, move a channel or reach a target,
SHALL tell nothing of what it offered, and SHALL move no name in the
store but its version's and its artifacts' names (20, 138, core.10,
I2). A channel that follows each publish moves only at the policy's
move, a step of its own after the publish
(publish-offers-only-what-the-verdicts-name-and-moves-nothing).

#### Scenario: No channel moved

- **WHEN** a version of two artifacts is published with a target and a drive store bound
- **THEN** the fake drive store and the fake target record no call, and the fake store records three names made, the two artifacts' and the version's

#### Scenario: A following channel stays where it was

- **WHEN** a version is published in a repository where `beta` follows each publish
- **THEN** `beta`'s chain holds no new promotion, the store's name `beta` is not moved, and no claim but the publish's own is attached to the index

### Requirement: Each carried chain goes on from its head

A carry SHALL read each channel's chain from the root left as the
source holds it, a chain answered as last read being unreadable. Where
the channel's name at the bound root is elsewhere than the head left,
the bound chain SHALL hold that head, or the carry SHALL be refused as
a fork naming both heads (105). After the carry, each bound chain's head
SHALL be the head left or a claim after it.

#### Scenario: A chain as last read

- **WHEN** the root left's drive store answers `beta`'s chain as last read
- **THEN** the carry is unreadable with its words, and the record still names the root left

#### Scenario: A channel moved on after an earlier carry

- **WHEN** a carry runs again after `beta` was promoted at the bound root past the head left
- **THEN** `beta`'s name is left where it is, and the carry goes on

#### Scenario: Two heads

- **WHEN** `beta`'s name at the bound root is at an index whose chain does not hold the head left
- **THEN** the carry is refused as a fork naming both heads, and the record still names the root left

### Requirement: A moved repository's chains are read across its roots

The drive store SHALL read a channel's chain across the roots the record of
claimed versions names, oldest first, each root's promotions in the
order they were appended, and SHALL append under the bound root alone.
A carry SHALL hand the drive store those roots, the bound one last, before
it reads any chain, and SHALL append nothing to the promotion chain (105, 120,
121).

#### Scenario: A move read across its roots

- **WHEN** a repository that moved `beta` to `v1.2.0` under `acme/app` publishes from a checkout whose remote now names `acme/site`, through a drive store the host's bindings bind for `acme/site` with no roots, and the policy's move then moves `beta` again
- **THEN** the carry appends no promotion, and `beta`'s chain answers the promotion appended under `acme/app` and then the one under `acme/site`, which names it as its predecessor

### Requirement: A refused publish is recorded

A publish the core answers refused SHALL be recorded through the drive store
as a refusal of the act `publish`, naming the branch, the revision, the
component and version where the refusal names them, the refusing source
and its words verbatim, after the answer is made and before it is
returned. A drive store that cannot record it SHALL leave the publish's
answer as it is, with the drive store's words beside it.

#### Scenario: A revision the branch has not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the answer is refused naming the branch and the revision, the fake build, projections, signer and store record no call, and the fake drive store records one refusal of the act `publish` naming them

#### Scenario: A publish that offered nothing more

- **WHEN** a publish is refused because the store answers an artifact's put with another digest
- **THEN** the fake drive store records the refusal naming the store and its words, and no publish

### Requirement: A publish records the policy its landing declares

Once the root is read, and before any component is derived, a publish
SHALL read the channels and the installations the policy declares at the
landed revision and hand them to the drive store as that revision's and
branch's policy, whatever it then publishes (65, 131, 136,
`timbers-records-are-events-of-its-store-for-each-drive`). It SHALL
start nothing the policy names
(`the-core-starts-nothing-after-an-offer-or-a-landing`).

#### Scenario: A policy recorded before the version

- **WHEN** a revision whose policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }` is published as `0.2.0` of `lib`
- **THEN** the fake drive store records the policy, naming the revision, the branch, `srv`, `beta` and what runs its apply, before it records the publish of `0.2.0`, and the fake target records no call

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares `srv`
- **THEN** every component is answered unchanged, and the fake drive store holds the policy naming `srv`

#### Scenario: One component asked for

- **WHEN** a publish names `lib` in a repository that declares `lib` and `web`, each with an installation
- **THEN** the policy recorded names both installations, each with its component

#### Scenario: A revision not landed

- **WHEN** a revision the fake landing has not landed on the branch is published
- **THEN** the fake policy is asked nothing, and the fake drive store records no policy

#### Scenario: A publish under a root left

- **WHEN** a publish runs from a checkout whose record marks its root left
- **THEN** the publish is refused as before, and the fake drive store records no policy

### Requirement: A publish answers the policy it handed the drive store

A publish's answer SHALL name the policy it handed the drive store: the
revision and branch, each installation with its component, the channel it
follows and what runs its apply or none, and each channel in force with
its component, the channel it is bound to or none and the installations
it comes after; or why it handed none. A publish refused whole SHALL
name no policy (57).

#### Scenario: The policy in the answer

- **WHEN** a revision whose policy declares `eu` after `us` is published and its answer is read as JSON
- **THEN** the answer's `policy` is an answer naming the revision, `us` and `eu` each with its channel, and the channel `eu` bound to `us` and coming after `us`

### Requirement: The link is attached before the version is named

The link SHALL be attached beside the index after the index is put and
the publisher's layout policy attached, and before any artifact's name
or the version's name is made, so a version the store names carries its
link (8, 138, 144). A link that cannot be signed or attached SHALL stop
the version before its name is made.

#### Scenario: The order of a link

- **WHEN** a version whose revision's file writes a policy for layouts is published
- **THEN** the fake store records the index put, then the layout-policy claim, then the link attached to the index, and only then the first artifact's name

#### Scenario: A signer that cannot sign the link

- **WHEN** the signer signs each provenance and answers the link's signing unreadable with the words `agent locked`
- **THEN** the version is answered unreadable with `agent locked`, its name and every artifact's name resolve to nothing, and the drive store holds no publish of it

### Requirement: The drive store's publish carries its link

The publish of each version SHALL be recorded through the drive store with
its link whole, the envelope attached beside the index
(`timbers-records-are-events-of-its-store-for-each-drive`, 61).

#### Scenario: The link recorded

- **WHEN** a version is published
- **THEN** the fake drive store holds one publish of it whose link is byte for byte the link the fake store holds beside the index, and verifies under the publishing host

### Requirement: A publish hands the drive store each channel's gate

A publish SHALL read, at the landed revision, the policy for acceptance
and for each channel in force, and hand the drive store each channel with its
promotion policy, the claims each version requires followed by the
channel's own, and the member id of each approver it names
(`a-stores-gate-records-use-the-gates-words`, 65, 136). An absent
acceptance SHALL require no claim, as a check of a move reads it.

#### Scenario: A manual stable recorded with its gate

- **WHEN** a revision whose acceptance requires a verdict of `test` from `landing`, and whose `stable` is manual, requires a review from `qa` and names the approver `chuck`, listed as `mbr_7Q2@acme`, is published as `0.2.0` of `lib`
- **THEN** the fake drive store records the policy before the publish of `0.2.0`, naming `stable` manual, requiring the verdict and then the review, with the approver `mbr_7Q2`

#### Scenario: No acceptance declared

- **WHEN** a revision whose file holds no `[acceptance]`, and whose `beta` writes no line, is published
- **THEN** the fake drive store records the policy naming `beta` auto, requiring no claim and naming no approver

### Requirement: A channel's policy that cannot be read stops no component

Where the policy for acceptance or for a channel in force answers
unreadable, or a channel's is absent, the publish's policy SHALL be that
answer, the drive store SHALL record no policy, and each component SHALL be
published as if the policy were read
(`timbers-records-are-events-of-its-store-for-each-drive`).

#### Scenario: A gate's policy unreadable

- **WHEN** the fake policy answers the next policy for an audience it is asked unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy

## ADDED Requirements

### Requirement: A landing's policy whose channels or installations cannot be read or held stops no component

A policy whose channels or installations the policy seam answers
unreadable or absent, or that the drive store cannot hold, SHALL be answered
apart in the publish's answer with its source's words, and every
component SHALL be published as it would be otherwise. No refusal SHALL
be recorded for it, since an answer absent or unreadable records none
(58, 59).

#### Scenario: Installations that cannot be read

- **WHEN** the fake policy answers the installations unreadable with the words `bad table`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and recorded, the publish's policy answers unreadable with `bad table`, and the fake drive store holds no policy and no refusal

#### Scenario: A drive store that cannot hold the policy

- **WHEN** the fake drive store's record of a policy is scripted unreadable with the words `disk full`, and a revision is published as `0.2.0` of `lib`
- **THEN** `0.2.0` is published and its publish recorded, and the publish's policy answers unreadable with `disk full`
