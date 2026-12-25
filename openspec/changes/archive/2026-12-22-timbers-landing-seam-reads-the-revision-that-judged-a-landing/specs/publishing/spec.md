## ADDED Requirements

### Requirement: A publish reads its declarations after its policy

A publish SHALL read the declarations once it has handed the drive store
the policy of the landing's own revision, or found why it cannot, and
before any component is derived, at the judging revision the landing
names or at the landed revision where it names none
(`a-publish-records-its-landings-policy-after-its-root-and-before-its-components@379bced4f93b`).
A carry SHALL read them before the policy, and the publish SHALL then
take the carry's answer and ask no second time.

#### Scenario: The policy before the declarations

- **WHEN** a landed revision whose landing names the judging revision `4f2a9c1` is published
- **THEN** the fake policy is asked the channels and the installations at the landed revision before it is asked the declarations at `4f2a9c1`, and the fake drive store records the policy before any publish

#### Scenario: A carry reads them first

- **WHEN** a moved repository's first publish carries its history, and its landing names a judging revision
- **THEN** the declarations are asked once, at the judging revision, before the policy is asked, and every component published is one they declare

### Requirement: A publish answers its declarations

A publish's answer SHALL name its declarations, after its policy and
before its components: the revision they were read at and whether the
landing named it as its judging revision; or that the judging revision
declares no component, naming the revision and the file it lacks; or the
policy seam's unreadable or refused answer, with no component then
published (57). The text SHALL print one line for them where the
landing named a judging revision, or where they were not read.

#### Scenario: The declarations in the answer

- **WHEN** a landed revision whose landing names `4f2a9c1` is published, and its answer is read as JSON and as text
- **THEN** the JSON's `declarations` names `4f2a9c1` as the judging revision, and the text prints a line naming `4f2a9c1` after the policy's line and before the components

#### Scenario: A judging revision that declares no component

- **WHEN** the judging revision holds no policy file, and the landed revision is published
- **THEN** the answer's `declarations` says the revision declares no component, naming it and `.config/timber.toml`, the answer holds no component, and the text prints that line after the policy's

#### Scenario: Declarations that cannot be read

- **WHEN** the fake policy answers the judging revision's declarations unreadable with the words `bad file`
- **THEN** the answer's `declarations` is that unreadable answer with `bad file`, the answer holds no component, and the policy it handed the drive store stands in the answer

#### Scenario: A landing that names no judging revision

- **WHEN** a landed revision whose landing names none is published, and its answer is read as text
- **THEN** the text prints no line for the declarations, and the JSON's `declarations` names the landed revision as not named by the landing

### Requirement: A publish's exit counts its declarations

The exit of `timber publish` SHALL be the worst of its components'
answers, its policy's answer and its declarations' answer, a refused or
an unreadable answer of the declarations among them. A judging revision
that declares no component SHALL set no failing exit. A refused answer
of the declarations SHALL be recorded as a refusal of the act `publish`,
naming the branch and the revision, as a whole publish's refusal is.

#### Scenario: No component declared

- **WHEN** the judging revision holds no policy file, the landing's own policy is recorded, and `timber publish` runs
- **THEN** it exits 0

#### Scenario: Declarations unreadable

- **WHEN** the judging revision's declarations answer unreadable, and `timber publish` runs
- **THEN** it exits as for an unreadable answer, and the drive store records no refusal for it

#### Scenario: Declarations refused

- **WHEN** the judging revision's policy file gives two components one prefix, and `timber publish` runs
- **THEN** it exits as for a refusal, and the fake drive store records one refusal of the act `publish` naming the branch, the revision and both components

## MODIFIED Requirements

### Requirement: A publish reads its root before anything is built

A publish SHALL, after the landing check and before it records the
policy or derives, builds, claims or offers any component, read the root
its store is bound for and the last root the record of claimed versions
names (22, 62, C.1). Where the store places no name by repository it
SHALL read and write neither. An empty record SHALL be written the bound
root, and a record whose last root is the bound one SHALL be written
nothing. Only a carry SHALL read the declarations to read the root.

#### Scenario: A first root recorded

- **WHEN** a repository whose record names no root publishes to a store bound for `acme/site`
- **THEN** the record names `acme/site` before the version's name is claimed, and the answer says the root was recorded

#### Scenario: The same root

- **WHEN** a repository whose record's last root is `acme/site` publishes to a store bound for `Acme/Site`
- **THEN** nothing is carried or recorded, and the answer says nothing of the root

#### Scenario: A layout

- **WHEN** a repository publishes to a layout
- **THEN** the record is neither read nor written

### Requirement: A publish records the policy its landing declares

Once the root is read, and before the declarations are read or any
component is derived, a publish SHALL read the channels and the
installations the policy declares at the landing's own revision and hand
them to the drive store as that revision's and branch's policy, whatever
it then publishes (65, 131, 136,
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

#### Scenario: The landing's own policy, not its judging revision's

- **WHEN** a landed revision declares `srv`, its judging revision declares no installation, and it is published
- **THEN** the fake drive store records the policy of the landed revision, naming it and `srv`

### Requirement: The index carries the publisher's layout policy

Where the publishing repository's file writes a policy for layouts at
the judging revision the landing names, or at the landed revision where
it names none, a publish SHALL sign it as a layout-policy claim about
the index, in the identity of the party running the publish and naming
the landed revision, and attach it to the index after the index is put
and before any artifact's name or the version's name is made (113, 8,
138, core.8, core.9).

#### Scenario: A publish under a policy for layouts
- **WHEN** a revision whose policy file declares a policy for layouts is published
- **THEN** the index carries one layout-policy claim by the publishing host naming the revision and the claims that policy requires, attached before the first artifact's name was made

#### Scenario: A publish with no layout line
- **WHEN** a revision whose policy file lists a signer that may claim a promotion and no `[layout]` is published
- **THEN** the index carries no layout-policy claim, and the given is left for a consumer to lay beneath itself

#### Scenario: A publish with no policy file
- **WHEN** a revision whose tree holds no policy file is published
- **THEN** the index carries no layout-policy claim, and the given is left for a consumer to lay beneath itself, and the publish answers as before

#### Scenario: A repeat publish
- **WHEN** the same revision is published again and ends at the same index
- **THEN** the index still carries one layout-policy claim

#### Scenario: A layout line that the landing adds
- **WHEN** a landing adds a `[layout]` line, its judging revision writes none, and the landing is published
- **THEN** the index carries no layout-policy claim
