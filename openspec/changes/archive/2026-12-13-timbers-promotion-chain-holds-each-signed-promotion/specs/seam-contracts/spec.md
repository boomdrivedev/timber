# Spec Delta

## MODIFIED Requirements

### Requirement: The promotion claim's body

A promotion claim's body SHALL be one type defined with the keeper,
readable by a program and read back the same (57): the channel, the
component, the version and index it moves to and from or none, the
predecessor's digest or none, who asked but for a person's move, whose
member its signature names, the asker's kind, the policy's revision and
the claims that satisfied it, and when, in seconds since the Unix epoch
(33, 39, 105).

#### Scenario: A promotion's body read back

- **WHEN** a promotion claim is made with a body and its envelope is read back
- **THEN** the body read is the body made, value for value, and an acceptance claim's envelope reads as no promotion

#### Scenario: A person's move names no asker

- **WHEN** a promotion's body names the asker's kind `person` and no one who asked, and is written in its machine-readable form and read back
- **THEN** it is the same body, naming no one who asked

#### Scenario: A body that names who asked, written before

- **WHEN** a promotion's body made before this change names `desk` as who asked and the asker's kind `person`
- **THEN** it reads naming `desk`, and written again it gives the same form

### Requirement: A channel's name in the store

A channel's name in the store SHALL be `channel/` and the channel as it
is spelled: `channel/<channel>` where the repository declares no
component, and `channel/<component>/<channel>` where it declares
components; the same for the core and every keeper profile that walks
from it, and never the name of a version or a cache entry (3, 125,
C.14).

#### Scenario: Stable's name

- **WHEN** the store name of the channel `stable` of a repository that declares no component is asked
- **THEN** it is `channel/stable`

#### Scenario: A component's stable

- **WHEN** the store name of the channel `stable` of the component `lib` is asked
- **THEN** it is `channel/lib/stable`

### Requirement: A chain answered from the copy says when it was read

A chain answered from the copy the host last read, because the source
holding the chain did not answer, SHALL say when that copy was read and
carry the source's words of why it did not answer, a channel the copy
holds no claim of answered as a chain of no claims saying so, never as
an absence (60 as amended at boomdrivedev/blueprints b64d367, 61, C.13,
C.14).

#### Scenario: A copy of two claims

- **WHEN** the host last read `stable`'s chain holding two claims, and the source holding it then cannot be reached
- **THEN** chain answers the two claims, with when the copy was read and the source's words

### Requirement: A chain read from its source says so, and no copy holds an append

A chain read from the source itself SHALL say so. An append SHALL never
be held by the copy the host last read alone (60 as amended at
boomdrivedev/blueprints b64d367, 61, C.13, C.14).

#### Scenario: A chain read from its source

- **WHEN** chain is asked while the source holding the chain answers
- **THEN** the answer says it was read from the source

### Requirement: A refusal carries the source's own words

A refusal SHALL name what Part B says that refusal names, and an
unreadable answer SHALL name what could not be read; each SHALL carry
the refusing or failing source's own words verbatim, where it gave
any, beside timber's own (59, core.19).

#### Scenario: The source's words kept

- **WHEN** a store refuses with words of its own
- **THEN** the refusal carries those words unchanged, byte for byte, beside the reason timber gives

#### Scenario: What each refusal names

- **WHEN** a name is refused because it is at another digest (70), an append because its predecessor is not the head (120), an ensure because outputs could not be made (74), or a verify because no signer the policy names made the attestation (80)
- **THEN** the refusal names, in turn, the digest the name is at or that it is at nothing, the claim at the head and the promotion refused, each output not made, and the signers it was checked against

### Requirement: The keeper's contract

The keeper SHALL answer append, given a channel with its component, a
promotion claim and the digest of the promotion it names as its
predecessor, with the claim held at the head of that channel's chain,
or refused naming the claim at the head and the promotion it was given
(120); and chain, given a
channel with its component, with every promotion claim of it in order
from the first, or absent when none is held (121). Two components'
channels of one name SHALL be two chains (125).

#### Scenario: An append whose predecessor is not the head

- **WHEN** append is given a predecessor that is not the head of the channel's chain
- **THEN** it is refused naming the claim at the head and the digest of the promotion it was given, and the chain is unchanged

#### Scenario: A chain read as last read

- **WHEN** the source holding a chain the host has read cannot be reached, and the chain is asked
- **THEN** the answer is the claims as last read, the time of that read and the source's words, and an append is unreadable

#### Scenario: An empty chain read as last read

- **WHEN** the host last read a channel's chain holding no claim, and the source holding it then cannot be reached
- **THEN** the answer is a chain of no claims, the time of that read and the source's words, and not absent

#### Scenario: Two components' chains of one name

- **WHEN** a promotion is appended to `beta` of `lib` and the chain of `beta` of `web` is asked
- **THEN** the chain of `beta` of `web` is absent

#### Scenario: The keeper's one profile

- **WHEN** a host is bound with no bindings file and with one that names every table
- **THEN** the keeper is timber's store for the command's drive in both, and no git ref or store attachment holds a chain
