# Spec Delta

## MODIFIED Requirements

### Requirement: The one judgment over the fakes

The checks' group, `check`, SHALL hold over the fakes, below its marker,
the one judgment that `timber follow`, `timber promote` and apply each
call: the channel's policy read at the landed head (107); the claims,
the landing and the policy alone (29); a version counted or refused
whole (28); each artifact judged by its making against the claims each
version requires, then the channel's (28, 134); and a rebuild counted,
never made (30).

#### Scenario: The policy at the landed head

- **WHEN** a version is published, the branch then lands a policy whose claims for `beta` add a review the version lacks, and a move of `beta` to the version is checked
- **THEN** it is refused naming the review and the later revision as the one it read, and every ask of the fake policy after the publish is at that revision, but the ask for acceptance and the ask for the declarations beside it, which are at the version's own

#### Scenario: Judged by the claims, the landing and the policy alone

- **WHEN** a move of `beta` to a version is checked
- **THEN** the fake store is asked for the index and the claims on each digest and never for an artifact's bytes, the fake drive store is asked for the version's record alone, and no other seam but the landing, the policy and the signer is asked

#### Scenario: One artifact wanting refuses the version

- **WHEN** a version names two artifacts, the second lacking a claim each version requires, and a move to it is checked
- **THEN** it is refused naming the second artifact and that claim, and nothing is signed, appended or attached

#### Scenario: The claims each version requires come before the channel's

- **WHEN** a version lacks one claim each version requires and one the policy for `beta` requires, and a move of `beta` to it is checked, then checked again once the first claim is attached
- **THEN** the first check is refused naming the claim each version requires, and the second naming the claim `beta` requires

#### Scenario: Each artifact by its making

- **WHEN** the claims each version requires ask the landing's verdict of built artifacts alone and the publisher's provenance of every artifact, a version's notes carry that provenance and no verdict, and a move to the version is checked, then checked again where the store that the version's record names answers no claim of the notes' provenance
- **THEN** the first check counts the version, and the second is refused naming the notes and the publisher's provenance

#### Scenario: An independent rebuild

- **WHEN** the policy for `beta` requires a rebuild by a signer other than the offering one, and a move of `beta` is checked with the offering host's rebuild attached, then again once a second signer's matching rebuild is attached
- **THEN** the first check is refused naming the rebuild, the second counts the version, and no check made a rebuild

#### Scenario: One judgment for three callers

- **WHEN** a version lacks one claim the policy for `beta` requires, `beta` is moved to it by `timber follow` and by `timber promote`, and an installation on `beta` is applied with its chain's head naming the version
- **THEN** each is refused naming the same artifact and the same claim, and nothing is signed, appended or applied

### Requirement: Verify's answers over the fakes

The verify group SHALL hold verify to 9, 10, 58, 59, 65, 81, 116 and
117: the policy read at the revision whose gate judged the version's
landing, an expired signer told and still counting, a signer beyond its
reach not counting, a changed attestation from no named signer, and a
store that cannot be read answered as unreadable.

#### Scenario: The policy read at the landed revision

- **WHEN** a version whose landing names no judging revision is verified after the policy file was edited in the checkout and in a later commit
- **THEN** the policy for acceptance is asked once, at the version's revision, which judged its own landing, after the landing said it is landed

#### Scenario: An expired signer

- **WHEN** a version's provenance signer has expired since it signed
- **THEN** verify says the claim was made by that signer and that it has expired, and the claim counts

#### Scenario: A signer beyond its reach

- **WHEN** a signer the policy names for provenance alone signed a verdict
- **THEN** the verdict is listed, made by that signer, and not counted

#### Scenario: A changed attestation

- **WHEN** an attestation attached to an artifact was changed after signing
- **THEN** verify lists it as made by no named signer, not counted, and it stays attached

#### Scenario: Claims that cannot be read

- **WHEN** the store cannot be read for an artifact's claims
- **THEN** verify answers unreadable with the store's words unchanged, never an empty list

## ADDED Requirements

### Requirement: The check group holds acceptance to the judging revision

The checks' group SHALL hold each check of a move, over the fakes and
below its marker, to the claims each version requires at the version's
judging revision, with the declarations there, and to each signer's
entry at the landed head for a new move and at the move's revision for
an apply (`each-check-of-a-move-works-out-the-acceptance`).

#### Scenario: An acceptance landed after the version

- **WHEN** a version whose landing names a judging revision is published, the branch then lands an acceptance that adds a review the version lacks, and a move of `beta` to it is checked
- **THEN** the version is counted, and the policy for acceptance and the declarations are asked at the judging revision

#### Scenario: A signer the head drops

- **WHEN** the signer of the version's provenance is dropped at the landed head, after `beta` moved to the version counting it
- **THEN** a new move of `stable` is refused naming the provenance, and an apply of an installation on `beta` hands its target the version

### Requirement: The verify group holds verify to the judging revision and the counting move

The verify group SHALL hold verify, over the fakes and below its marker,
to the policy for acceptance at the version's judging revision, and to
each claim's signer at the revision of the move that counted it.

#### Scenario: A landing that names its judging revision

- **WHEN** a version whose landing names a judging revision is verified
- **THEN** the policy for acceptance is asked once, at the judging revision, and the answer names it

#### Scenario: A dropped signer's claim a move counted

- **WHEN** `beta` moved to a version counting its provenance, and the landed head drops the provenance's signer
- **THEN** verify counts the provenance

#### Scenario: A dropped signer's claim no move counted

- **WHEN** the landed head drops the signer of a version's provenance, and the one promotion of `beta` to it is by no promoter
- **THEN** verify does not count the provenance

### Requirement: The policy's group holds the signers a revision names

The policy's group SHALL hold each policy to the signers its revision
names, each as the claims that name it carry it, over the fake policy
and over the policy file.

#### Scenario: The signers of two revisions

- **WHEN** a rig holds one revision that names two signers and a later one that names the second alone
- **THEN** each revision answers its own signers, and a signer that a claim names is the entry that the claim carries
