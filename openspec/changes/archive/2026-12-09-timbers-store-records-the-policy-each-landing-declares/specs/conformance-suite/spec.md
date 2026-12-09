## MODIFIED Requirements

### Requirement: The keeper's group holds the records

The keeper's group SHALL hold a keeper to its records: a publish, a
report, a refusal and a policy each answered held and read back as
given, a record given twice held once, a policy held once only where
the newest declares the same, the publishes of one component answered
apart from another's, and an environment's reports answered with their
indexes and envelopes as signed.

#### Scenario: A report recorded and read back

- **WHEN** a report of `srv` is recorded, then recorded again, and the reports of `srv` are asked
- **THEN** one report is answered, with its index and its envelope byte for byte

#### Scenario: Publishes of two components

- **WHEN** a publish of `lib` and one of `web` are recorded, and the publishes of `web` are asked
- **THEN** the publish of `web` is answered alone

#### Scenario: A policy recorded and read back

- **WHEN** a policy declaring `srv` of `lib`, following `beta` and applied by `{ kind = "timber/apply" }`, is recorded, then recorded again for a later revision, and the policies are asked
- **THEN** one policy is answered, naming the first revision, `srv`, `beta` and `{ "kind": "timber/apply" }` as given

#### Scenario: A policy back as it was

- **WHEN** a policy A is recorded, then a policy B whose channel `eu` comes after `us`, then A again
- **THEN** the policies answer A, B and A, in that order

#### Scenario: A first policy that declares nothing

- **WHEN** a keeper holding no policy records one declaring no environment and no channel
- **THEN** the record answers held, and the policies are absent

#### Scenario: A policy recorded as last read

- **WHEN** a policy is recorded and read back, the keeper is made unreachable, and the same policy is recorded again
- **THEN** the record answers held, and the keeper holds the policy twice once it is read again

### Requirement: Publish's refusals over the fakes

The publish group SHALL hold publish to 14 to 18, 102 and 111 over the
fakes: what has not landed, what did not pass, what no verdict names,
a publish that stops before its index, a store that names bytes
wrongly, and a repeat that packs differently.

#### Scenario: A revision not landed

- **WHEN** a revision the branch has not landed is published
- **THEN** the publish is refused naming the branch, and no seam but the landing is asked

#### Scenario: An output that did not pass

- **WHEN** one of two outputs is unmade, or its build reports a failure, or only a failing verdict names its build
- **THEN** the version is refused whole naming that output, no name is claimed, and nothing is offered

#### Scenario: A build no verdict names

- **WHEN** the landing carries verdicts and none names an output's build identity
- **THEN** the publish is refused naming the output and the identities the verdicts carry

#### Scenario: A publish that stops before its index

- **WHEN** the store refuses the index after the artifacts were put
- **THEN** the version's name names nothing, and no version exists

#### Scenario: A store that names bytes wrongly

- **WHEN** the store answers a digest other than the bytes' own
- **THEN** the publish is refused naming both digests

#### Scenario: A repeat that packs differently

- **WHEN** a revision is published again with a projection that now packs other bytes
- **THEN** the publish is refused naming the artifact and both digests, and the version's name stays with the first index

#### Scenario: Channels declared or not

- **WHEN** one revision is published in two worlds alike but that one's policy declares a channel
- **THEN** the two answers' components are equal, each answer's policy names its world's channels, no chain is asked or appended to in either world, and neither world's target is asked

## ADDED Requirements

### Requirement: The publish group holds the policy a landing declares

The publish group SHALL hold publish, over the fakes and below its
marker, citing 57, 58, 61, 65, 131 and 136, to recording the policy the
landed revision declares before any component is published, held once
where the newest declares the same, and to answering it apart: a
policy that cannot be read or recorded stops no component, and a
revision not landed records none.

#### Scenario: A landing's policy recorded

- **WHEN** a world's policy declares `srv` following `beta` and applied by `{ ci = "github-actions" }`, and the landed revision is published
- **THEN** the fake keeper records the policy before the version's publish, naming the revision, `srv`, `beta` and what runs its apply, and the publish's answer names that policy

#### Scenario: A landing that touched no component

- **WHEN** a revision that touched no component since its last release is published, and its policy declares an environment
- **THEN** the answer names every component unchanged and the policy, and the fake keeper holds the policy

#### Scenario: A policy that cannot be read

- **WHEN** the fake policy answers the environments unreadable with the words `bad table`, and the landed revision is published
- **THEN** the version is published, the publish's policy answers unreadable with `bad table`, and the fake keeper holds no policy

#### Scenario: A policy the keeper cannot hold

- **WHEN** the fake keeper's record of a policy is scripted unreadable with the words `disk full`, and the landed revision is published
- **THEN** the version is published and its publish recorded, and the publish's policy answers unreadable with `disk full`

#### Scenario: A revision not landed records no policy

- **WHEN** a revision the branch has not landed is published
- **THEN** the fake policy is asked nothing, and the fake keeper records the publish's refusal and no policy
