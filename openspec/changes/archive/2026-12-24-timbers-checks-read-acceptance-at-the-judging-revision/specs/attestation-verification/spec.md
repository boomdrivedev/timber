# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Verify reads the policy at the version's landed revision`
- TO: `### Requirement: Verify reads each audience's policy at the revision that judges the version`

## MODIFIED Requirements

### Requirement: Verify reads each audience's policy at the revision that judges the version

Verify SHALL read the policy for the audience it is asked for, acceptance
unless another is named, once the landing seam says the branch has
landed the version's revision (65, 82): a channel's at the branch's
landed head, and every other at the version's judging revision, its own
where its landing names none (`each-check-of-a-move-works-out-the-acceptance`).
An audience with no policy declared SHALL be answered absent naming the
audience and the revision.

#### Scenario: The policy read at the tag's revision

- **WHEN** a version is verified, its tag names a revision the branch has landed, and the landing names no judging revision
- **THEN** the fake policy records one ask of an audience's policy, for acceptance at that revision, after the fake landing's yes

#### Scenario: No policy for the audience

- **WHEN** the fake policy declares nothing for the audience asked
- **THEN** the answer is absent naming the audience and the revision, and no claim is reported as counted

## ADDED Requirements

### Requirement: Verify reads acceptance at the judging revision a landing names

Where the version's landing names a judging revision, verify SHALL read
the policy for acceptance, for a layout or for upstream packages at that
revision, and nothing of it at the version's own.

#### Scenario: A landing that changes acceptance

- **WHEN** the landing of `0.2.0` adds a review to `[acceptance]` and names `4f2a9c1` as its judging revision, and `timber verify 0.2.0` runs
- **THEN** the policy for acceptance is asked at `4f2a9c1` alone

#### Scenario: A channel's policy

- **WHEN** `timber verify 0.2.0 --policy channel:stable` runs, and the branch has landed a revision after `0.2.0`'s that changes the policy for `stable`
- **THEN** the policy for `stable` is asked at the branch's landed head

### Requirement: Verify counts a claim through the entry of the move that counted it

Verify SHALL count a claim that a move of the version counted through its
signer's entry at the revision that move names as its policy's, the
newest such move where several did, and every other claim through the
entry at the branch's landed head
(`each-check-of-a-move-works-out-the-acceptance`). The move
SHALL be one of a channel the landed head lists for the component.

#### Scenario: A signer dropped after a move

- **WHEN** `beta` moved to `0.2.0` counting `laptop`'s provenance, the head then lists no `laptop`, and `timber verify 0.2.0` runs
- **THEN** the provenance is told as made by `laptop`, and counts

#### Scenario: A signer dropped before any move

- **WHEN** no channel moved to `0.2.0`, and the head lists no `laptop`
- **THEN** `laptop`'s provenance is listed as made by no named signer, and does not count

#### Scenario: Two moves that counted it

- **WHEN** `beta` and then `stable` moved to `0.2.0`, each counting `laptop`'s provenance under its own revision's policy
- **THEN** the provenance is told through `laptop`'s entry at the revision `stable`'s move names

### Requirement: Verify takes a counting revision only from a move that counts

Verify SHALL take the revision that counted a claim only from a promotion
whose signature counts for its channel as an apply tells it. A promotion
that does not count SHALL be passed over, and SHALL change nothing of
what verify tells (`offering-is-never-trusting`).

#### Scenario: A forged move

- **WHEN** a promotion by a signer that is none of `beta`'s promoters names a revision that still listed `laptop`, and the head lists no `laptop`
- **THEN** `laptop`'s provenance is told as made by no named signer, and does not count

#### Scenario: A drive store that cannot be read

- **WHEN** the drive store cannot be read for a chain of the version's component
- **THEN** verify answers unreadable with the drive store's words
