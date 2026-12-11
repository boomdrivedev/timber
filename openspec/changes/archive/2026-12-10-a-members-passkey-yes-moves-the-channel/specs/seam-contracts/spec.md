# Spec Delta

## ADDED Requirements

### Requirement: A member's listing carries its root

A signer the policy names SHALL carry, where it lists a member, the name
of the root the member is certified under and that root's bytes as the
repository holds them, so that the signer seam verifies under it and no
profile reads a file. The core SHALL read none of it. A listing with no
root SHALL be written and read in the form it had before (143).

#### Scenario: A member's listing read back

- **WHEN** a signer listing a member under `acme`, carrying `acme`'s root, is written in its machine-readable form and read back
- **THEN** it is the same signer, carrying the same root byte for byte

#### Scenario: A host key's listing written as before

- **WHEN** a signer listed by a host key is written in its machine-readable form
- **THEN** its bytes are those it had before this change

### Requirement: verify names the member a signature was made by

verify SHALL answer, beside the signer and whether it expired, the
member a signature was made by where its signer profile tells one, the
member id its certificate names. A signature by a key or a workflow
identity SHALL be answered with no member
(`a-yes-that-moves-a-channel-is-the-members-signed-ask`).

#### Scenario: A member read back

- **WHEN** verify's answer naming `chuck`, not expired, made by the member `mbr_7Q2`, is written in its machine-readable form and read back
- **THEN** it is the same answer

#### Scenario: A key's signature

- **WHEN** verify tells a signature made with a host key
- **THEN** its answer names the signer and no member

### Requirement: The refusals of a person's move and its member

A move's refusal SHALL name, besides those a promotion gives: a
person's move signed by no member, naming its signer and the channel; a
signed move that is no person's, naming its asker's kind; a signed
person's move whose body names a cause or one who asked, naming each it
names; and a channel no member may sign a person's move of, naming the
channel (58).

#### Scenario: Each refusal read back

- **WHEN** each of the four refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

## MODIFIED Requirements

### Requirement: The promotion claim's body

A promotion claim's body SHALL be one type defined with the ledger seam,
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

### Requirement: The policy for a channel names its promoters, its askers and its binding

The policy for a channel SHALL name its promoters, who may sign the
policy's move of it (a-channel-move-is-signed-by-whoever-makes-it), and
its approvers, the members who may sign a person's move of it; where the
channel names none, it SHALL say so and answer each member the policy
lets claim a promotion as one that may sign a person's move (C.10). The
policy for a channel bound to another SHALL name the channel it is bound
to (83).

#### Scenario: A bound channel's policy

- **WHEN** policy-for is asked for `stable`, bound to `beta`
- **THEN** it names `beta` as the channel it is bound to, its promoters and its approvers

#### Scenario: A channel that names no approvers

- **WHEN** policy-for is asked for `stable`, which names no approvers, and the policy lets `main`, a workflow, and `chuck` and `dana`, members, claim a promotion
- **THEN** it answers that `stable` names no approvers, and `chuck` and `dana` as the signers that may sign a person's move of it
