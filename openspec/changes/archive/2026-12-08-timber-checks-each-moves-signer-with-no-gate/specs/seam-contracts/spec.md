## ADDED Requirements

### Requirement: A promotion names its asker's kind, and the policy's move its cause

A promotion claim's body SHALL name its asker's kind: `ci` for a move
the policy makes, or `person` for a move a person asks for. A `ci` body
SHALL also name its cause: `{ "publish": { "revision", "index" } }`,
the publish it follows, or `{ "reports": [<digest>…] }`, the reports it
moved on by their digests. A body that names no asker's kind SHALL be
read as a host's, as a move made before
(a-promotion-names-its-askers-kind-and-a-publishs-promotion-names-its-cause).

#### Scenario: The policy's move on a publish read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of a publish at a revision and an index, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci`, that revision and that index

#### Scenario: The policy's move on reports read back

- **WHEN** a promotion's body names the asker's kind `ci` and the cause of two reports by their digests, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `ci` and both digests in the order made

#### Scenario: A person's move read back

- **WHEN** a promotion's body names the asker's kind `person`, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming `person` and no cause

#### Scenario: A body written before

- **WHEN** a promotion's body that names no asker's kind is read
- **THEN** it reads as a host's move with no cause, and written again it gives the same form

### Requirement: An acceptance is read as made and never signed

The claim kinds SHALL keep acceptance, so an acceptance claim a store
holds reads back as made, of the acceptance kind. No act of timber SHALL
sign one, and no policy SHALL name it as a kind a signer may claim or a
claim required (timber-signs-under-the-public-catalogue-of-claim-kinds,
verify-answers-a-claim-signed-under-timbers-old-type).

#### Scenario: An old acceptance read back

- **WHEN** an acceptance claim about an index, signed before timber signed none, is read back from its envelope
- **THEN** it is a claim of the acceptance kind about that index, as made, and reading its body as a promotion's answers none

#### Scenario: No act signs an acceptance

- **WHEN** a version is published, moved by the policy's move, moved by a person and applied, over the fakes
- **THEN** the fake signer records no sign of a claim of the acceptance kind

## MODIFIED Requirements

### Requirement: The policy's contract

The policy SHALL answer policy-for, given a repository at a landed
revision and an audience of acceptance, the claims each version
requires, a channel with its component, or a layout, with the claims
required, each with the signers that may make it and what each may
claim (82), or absent where no policy is declared. The policy for
acceptance SHALL name no channel (83). The policy seam SHALL have no
operation for the held givens apart from channels (136).

#### Scenario: Acceptance names no channel

- **WHEN** policy-for is asked for acceptance
- **THEN** its answer names no channel, and requirements for acceptance cannot be made naming one

#### Scenario: The channels and policy-for agree on a binding

- **WHEN** channels answers a channel bound to another, and policy-for is asked for that channel at the same revision
- **THEN** both name the same channel it is bound to

#### Scenario: A channel's promoters

- **WHEN** policy-for is asked for a channel
- **THEN** it names the signers whose promotion of that channel counts, each with what it may claim

#### Scenario: A channel's approvers

- **WHEN** policy-for is asked for a channel whose policy names who may ask for it, and for one whose policy names none
- **THEN** the first names those signers, and the second names none, which a check reads as any signer the policy lets claim a promotion

#### Scenario: A given held off

- **WHEN** the channels are asked at a revision whose policy holds a given the repository has not switched on
- **THEN** the one answer carries the channels in force and, apart from them, the held given marked held, naming its component, how it would move and the line that would switch it on, and no channel is both in force and held

#### Scenario: A channels answer written and read back

- **WHEN** a channels answer holding a channel in force and a given held off is written in its machine-readable form and read back
- **THEN** it is the same value, the held given naming the channel, its component or that the repository declares none, how it would move and its line, apart from the channels in force

### Requirement: The promotion claim's body

A promotion claim's body SHALL be one type defined with the ledger seam,
readable by a program and read back the same (57): the channel, the
component, the version and index it moves to, the version and index it
moves from or none for the channel's first, the digest of the promotion
it follows or none, who asked and its kind, the revision the channel's
policy was read at and the digests of the claims that satisfied it, and
when, in seconds since the Unix epoch (33, 39, 105).

#### Scenario: A promotion's body read back

- **WHEN** a promotion claim is made with a body and its envelope is read back
- **THEN** the body read is the body made, value for value, and an acceptance claim's envelope reads as no promotion

### Requirement: A report is a kind of claim

A report SHALL be a claim kind a signer may be listed for, beside
provenance, verdict, test, review, rebuild and promotion (116, C.12). A
claim the policy requires of kind report SHALL name the environment it
is a report of, as a verdict names its check. It SHALL be asked of
every artifact, and a report on the version's index SHALL satisfy it
(7, 134).

#### Scenario: A report requirement written and read back

- **WHEN** a requirement of a report of `first` by the signers `deployer` is written in its machine-readable form and read back
- **THEN** it is the same value, of kind report, naming `first`, asked of every artifact

#### Scenario: A report on the index

- **WHEN** a version's index carries a report of `first` by `deployer`, and a channel's policy requires one
- **THEN** the requirement is satisfied for every artifact the index names

### Requirement: The policy for a channel names its promoters, its askers and its binding

The policy for a channel SHALL name its promoters, who may sign the
policy's move of it (a-channel-move-is-signed-by-whoever-makes-it), and
its approvers, who may sign a person's move of it; where the channel
names none, it SHALL say so and answer each signer the policy lets claim
a promotion as one that may sign a person's move (C.10). The policy for
a channel bound to another SHALL name the channel it is bound to (83).

#### Scenario: A bound channel's policy

- **WHEN** policy-for is asked for `stable`, bound to `beta`
- **THEN** it names `beta` as the channel it is bound to, its promoters and its approvers

#### Scenario: A channel that names no approvers

- **WHEN** policy-for is asked for `stable`, which names no approvers, and the policy lets `main` and `desk` claim a promotion
- **THEN** it answers that `stable` names no approvers, and `main` and `desk` as the signers that may sign a person's move of it

### Requirement: The policy answers the channels in force

The policy SHALL answer channels, given a repository at a landed
revision, with every channel its policy declares or gives, once each,
ordered by name and then by component, each with the one component it
belongs to (125) and how it moves: on each publish that carries the
claims each version requires, by the policy's move, with releases alone
or prereleases too, by a promotion alone, or bound to a channel of the
same component (37, 83, 131, C.10).

#### Scenario: Channels ordered by name, then component

- **WHEN** the channels are asked at a revision declaring `lib` and `web`, each with `beta` and `stable`
- **THEN** the answer is `beta` of `lib`, `beta` of `web`, `stable` of `lib` and `stable` of `web`, in that order, once each
