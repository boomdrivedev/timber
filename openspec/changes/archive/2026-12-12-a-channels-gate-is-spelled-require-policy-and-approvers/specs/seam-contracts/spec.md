## MODIFIED Requirements

### Requirement: The types that cross a seam

Every value an operation takes or gives SHALL be a type defined with the
seams, in the statement's words, and nowhere else: those "The seams
define the types of bytes, builds and claims" and "The seams define the
types of policies, channels and ranges" name. Every such type SHALL be
readable by a program (57).

#### Scenario: A value written and read back

- **WHEN** any value of these types is written in its machine-readable form and read back
- **THEN** it is the same value

#### Scenario: A cache entry is no artifact

- **WHEN** a cache entry is written in its machine-readable form
- **THEN** it names a build identity and a digest and nothing else, and reading it as artifact metadata is rejected

#### Scenario: A requirement keeps the manifest's spelling

- **WHEN** a requirement naming a scoped name and a range with an operator and a prerelease is written in its machine-readable form
- **THEN** it names that name and that range, character for character, and reads back as the same requirement

#### Scenario: A declared channel names its component

- **WHEN** a channel a policy declares is written in its machine-readable form
- **THEN** it names the channel's name, its component or that the repository declares none, and how it moves in the gate's words: `policy`, `auto` or `manual`; `bound_to`, the channel it is bound to, where it is bound; `after`, the installations it comes after, where an `after` makes it; and `prereleases` where an auto channel bound to no other takes them

#### Scenario: A channel spelled

- **WHEN** the channel `beta` of no declared component and the channel `beta` of `lib` are spelled
- **THEN** they are `beta` and `lib/beta`, and the two are not equal

### Requirement: The seams define the types of policies, channels and ranges

The seams SHALL define signer, audience and the policy's requirements
(82), a gate's promotion policy, `auto` or `manual`, the channel a
policy declares with how it moves (131), a given channel held off with
the line that would switch it on (C.10), installation and channel, and
a manifest's range and the requirement that pairs an ecosystem name
with one (140). A range and a requirement SHALL carry the text as the
manifest spells it, unchanged.

#### Scenario: A held given read back

- **WHEN** a given channel held off, with how it would move and the line that would switch it on, is written in its machine-readable form and read back
- **THEN** it is the same value

#### Scenario: A promotion policy spelled

- **WHEN** a gate's promotion policy is written in its machine-readable form
- **THEN** it is `auto` or `manual`, and reads back as the same policy

### Requirement: The policy answers the channels in force

The policy SHALL answer channels, given a repository at a landed
revision, with every channel its policy declares or gives, once each,
ordered by name and then by component, each with the one component it
belongs to (125) and how it moves: its promotion policy, `auto` or
`manual`; the channel of the same component it is bound to, where it is
bound; the installations it comes after, where an `after` makes it; and
whether an auto channel bound to no other takes prereleases (37, 83,
131, C.10).

#### Scenario: Channels ordered by name, then component

- **WHEN** the channels are asked at a revision declaring `lib` and `web`, each with `beta` and `stable`
- **THEN** the answer is `beta` of `lib`, `beta` of `web`, `stable` of `lib` and `stable` of `web`, in that order, once each

#### Scenario: An auto channel and a manual one

- **WHEN** the channels are asked at a revision declaring `edge` auto and `next` manual and bound to `edge`
- **THEN** `edge` is answered auto and bound to no channel, and `next` manual and bound to `edge`
