# Spec Delta

## MODIFIED Requirements

### Requirement: The signer's contract

The signer's group SHALL hold a signer to 79 to 81: a claim signed in
the identity at hand and about one digest (7), verify naming which
named signer made an attestation, and the run it was made in where it
was made in one, or that none did, an expired identity told as
expired, and an attestation verified with no service reached where its
profile verifies under a root it is given (142).

#### Scenario: Signed and verified

- **WHEN** a claim about one digest is signed and the envelope verified against signers naming the signing identity
- **THEN** verify names that signer and the run the rig says its identity signs in, or none, and the envelope holds one signature about that one digest

#### Scenario: No identity at hand

- **WHEN** a claim is signed with no identity at hand
- **THEN** the answer is absent naming the identity, and nothing is signed

#### Scenario: An envelope changed after signing

- **WHEN** an envelope's payload is changed and the envelope verified
- **THEN** verify is refused, saying none of the named signers made it

#### Scenario: A signer the policy does not name

- **WHEN** an envelope is verified against signers that do not include the one that signed it
- **THEN** verify is refused naming the signers it checked

#### Scenario: An expired identity

- **WHEN** an envelope signed by an identity the rig then expires is verified
- **THEN** verify names that signer and says it has expired, never valid and never absent

#### Scenario: Verified with no service reached

- **WHEN** an envelope is signed, every service the rig's signer reaches is then taken away, and the envelope verified against signers naming the signing identity
- **THEN** verify names that signer, or the rig names the scenario not applicable where its profile reaches a service to verify, saying which

### Requirement: The policy's move on a publish over the fakes

The policy's move's group, `follow`, SHALL hold the core's `timber
follow` of a version over the fakes, below its marker: a publish that
moves nothing, then the move of `beta` by one of its promoters, playing
S3 (32, 33, 39, 125, 131); and a version wanting a claim each version
requires, which moves nothing and is recorded, playing S5 (9, 28)
(`publish-offers-only-what-the-verdicts-name-and-moves-nothing`).

#### Scenario: Nothing moves before the policy's move

- **WHEN** the suite publishes a version over the fakes and runs no `timber follow`
- **THEN** the fake keeper and the fake store record no promotion, no acceptance and no append, and `beta` is empty (`the-core-starts-nothing-after-an-offer-or-a-landing`)

#### Scenario: S3, a version a publish offered moves beta

- **WHEN** the suite publishes a version whose index carries every claim each version requires and every claim the policy for `beta` requires, each artifact's provenance made by `ci` in a run on the governed branch at the version's revision, then runs `timber follow` of it on a host signing as `ci`, one of `beta`'s promoters, in a run on that branch
- **THEN** the ledger's append comes before every store write, `beta`'s chain holds one promotion signed by `ci`, naming its asker `ci` and its cause the publish, the version's revision and the index its name resolved to, the claim is attached to that index and `beta`'s name resolves to it, every digest is as the publish answered, and no acceptance is attached anywhere

#### Scenario: S5, a version wanting a claim each version requires

- **WHEN** a version whose carried verdict was signed by a signer the policy does not name is published, and `timber follow` of it is run by one of `beta`'s promoters
- **THEN** `beta` does not move, the answer refuses `beta` naming the required verdict and the first artifact, the fake keeper records a refusal of the act `promote` naming `beta`, nothing is signed, appended or attached, and the version reads back by digest as it was offered

## ADDED Requirements

### Requirement: A move's run and the version's build record over the fakes

The checks' group SHALL hold over the fakes, below its marker, a `ci`
move counted only where it was made in a run on the governed branch and
each artifact carries a promoter's provenance made in such a run at the
version's revision, a `person` move made in a run refused, and a move
told before it is appended, nothing appended for one refused (9, 13,
32, `a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A policy's move by a key, or on another branch

- **WHEN** the fake signer scripts `ci` as signing in no run, and a `ci` head of `beta` it signed is checked, then scripts it as signing in a run on `dev` and a second head is checked
- **THEN** each is refused naming `ci`, the governed branch and where the move was made, and nothing is applied

#### Scenario: A version built elsewhere

- **WHEN** `ci` signs in a run on the governed branch, and a version whose notes carry provenance from `box`, a key, is moved by `timber follow`, then a version whose provenance `ci` made at another revision
- **THEN** each move is refused naming the first artifact wanting and why, and nothing is signed or appended

#### Scenario: A person's move by main's CI job

- **WHEN** `stable` names no approvers, `ci` may claim a promotion and signs in a run on the governed branch, and a `person` head of `stable` signed by `ci` is checked
- **THEN** it is refused naming `ci` and the run

#### Scenario: Told before it is appended

- **WHEN** a host signing as `ci` runs `timber follow`, and the fake signer tells the move's own signature as made in a run on `dev`
- **THEN** `beta` is refused once the move is signed, the fake keeper records no append and a refusal of the act `promote`, and the store's name `beta` is not moved

### Requirement: The register after the workflow identity

142 SHALL be cited by the signer's group and SHALL leave the register in
the commit that adds its scenario. 143 SHALL stay in the register,
pending, naming the unit `a-members-passkey-yes-is-the-channels-move`
and why: a policy naming the account's Boomdrive root as a signer comes
with a member's passkey (rule core.33).

#### Scenario: The coverage check after this change

- **WHEN** `moon run conformance:coverage` runs
- **THEN** 142 is cited by the signer's group and is not in the register, 143 is pending naming `a-members-passkey-yes-is-the-channels-move` with its reason, and the check passes
