## MODIFIED Requirements

### Requirement: The build's contract

The build's group SHALL hold a build to 74 to 76: every output ensured
in one asking or the unmade ones named, the same revision giving the
same build identity on every host, what a checkout's run left answered
with each build identity, its tasks, its outcome and its files, or an
empty list for a checkout that ran nothing, and an output restored from
an entry another host made while the build's tool is out of reach.

#### Scenario: Outputs ensured and reported

- **WHEN** every declared output of a revision is ensured in one asking, one of them by a build that fails, and each is reported
- **THEN** each report names a build identity and the build's outcome, and each that passed names where the output's files are

#### Scenario: Outputs the build could not make

- **WHEN** two of three outputs cannot be made
- **THEN** ensure is refused naming exactly those two

#### Scenario: The same revision on a second host

- **WHEN** one revision's output is reported on the rig's host and on a second host the rig gives
- **THEN** both name the same build identity

#### Scenario: What an ensure left

- **WHEN** a revision's outputs are ensured in a checkout the rig gives and left is asked of that checkout
- **THEN** left names the build identity each report answered, with a pass

#### Scenario: A checkout that ran nothing

- **WHEN** left is asked of a checkout the rig gives in which nothing has run
- **THEN** it answers an empty list

#### Scenario: An output restored with no tool

- **WHEN** a revision's output is made on the second host the rig gives, its entry is rendered on the rig's host, the build's tool is put out of reach, and restore is asked of the output with the build identity the second host reported
- **THEN** the answer names that build identity, a pass and where the output's files are

#### Scenario: A tool that cannot be reached

- **WHEN** the build's tool is put out of reach and ensure is asked
- **THEN** ensure answers unreadable carrying the words the rig gives

### Requirement: Publish's refusals over the fakes

The publish group SHALL hold publish to 14 to 18, 102 and 111 over the
fakes: what has not landed, what did not pass, an output whose task no
verdict is of, a publish that stops before its index, a store that names
bytes wrongly, and a repeat that packs differently.

#### Scenario: A revision not landed

- **WHEN** a revision the branch has not landed is published
- **THEN** the publish is refused naming the branch, and no seam but the landing is asked

#### Scenario: An output that did not pass

- **WHEN** on a landing with no verdicts one of two outputs is unmade or its build reports a failure, or on a landing with verdicts only a failing verdict is of an output's task
- **THEN** the version is refused whole naming that output, no name is claimed, and nothing is offered

#### Scenario: A build no verdict names

- **WHEN** the landing carries verdicts and none is of an output's task
- **THEN** the publish is refused naming the output, its task and the checks the verdicts are of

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
