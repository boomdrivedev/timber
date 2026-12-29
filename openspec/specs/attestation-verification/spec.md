# attestation-verification Specification

## Purpose
What `timber verify` tells of a version: which signer the policy names
made each attestation attached to its index and artifacts, and each
verdict those attestations carry, whether it counts, and that it writes
nothing.

## Requirements

### Requirement: Verify finds the version's index by its record first

Verify SHALL take a version's index's digest from its record, and read
the index and the artifacts it names in the store that the record names,
or where `version-stores` reads a version with no record, and SHALL name
that digest in its answer (3, core.4). A version neither recorded nor
named in the store SHALL be answered absent naming its name.

#### Scenario: A published version

- **WHEN** a published version is verified by its version
- **THEN** the answer names the index's digest that the version's record names, and every artifact digest the index names

#### Scenario: A version never published

- **WHEN** a version that the drive store does not record, and whose name the store does not hold, is verified
- **THEN** the answer is absent naming the version's name, never refused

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

### Requirement: Each attestation is told by the signer that made it

For each attestation attached to the index and to each artifact, and for
each verdict a provenance claim carries, verify SHALL answer which of
the signers the policy names made it, by asking the signer seam with
those signers (80), and the digest it is attached to.

#### Scenario: A provenance and its carried verdicts

- **WHEN** a version whose artifacts each carry a provenance claim holding two verdicts is verified under a policy naming the host's signer and the landing's signer
- **THEN** the answer names, for each artifact, the provenance made by the host's signer and each carried verdict made by the landing's signer

### Requirement: An expired signer is reported as such

A signature by an identity that has expired SHALL be answered as made by
that signer and expired, never as valid and never as absent (81). The
expiry SHALL be reported beside the claim and SHALL not by itself stop
the claim counting (117).

#### Scenario: A signer whose identity expired

- **WHEN** the fake signer marks the landing's signer expired and a version carrying its verdict is verified
- **THEN** the verdict is answered made by the landing's signer, marked expired, and is not reported absent or unsigned

### Requirement: A claim from no named signer is kept and never counted

An attestation that no signer the policy names made, or that its signer
made beyond the kinds and checks the policy lets it claim, SHALL be
listed in the answer as kept and not counted, naming the signers it was
checked against; it SHALL never be removed and never counted (9, 116,
core.7).

#### Scenario: A verdict from a signer the policy does not name

- **WHEN** a provenance carries a verdict signed by a signer the policy names for nothing
- **THEN** the answer lists that verdict as made by no named signer, kept and not counted, names the signers checked, and claims-of the artifact still answers the provenance carrying it

#### Scenario: A signer beyond its reach

- **WHEN** the policy names the host's signer for provenance alone and the host's signer made a claim of another kind
- **THEN** the answer names the host's signer as its maker and that it does not count

#### Scenario: A changed attestation

- **WHEN** an attestation's claim was changed after it was signed
- **THEN** the answer lists it as made by no named signer, not counted

### Requirement: A failed read is not an empty answer

Where the store cannot be read for a digest's claims, or the signer seam
cannot verify, verify SHALL answer unreadable naming what could not be
read with the source's words, never an empty list and never a claim
from no signer (58, 59, core.19).

#### Scenario: The store unreachable for claims

- **WHEN** the fake store's claims-of is unreadable with the words `connection refused`
- **THEN** verify answers unreadable carrying `connection refused` verbatim, and lists no claim

### Requirement: Verify writes nothing

Verify SHALL put, attach, sign, name and record nothing (20, 60).

#### Scenario: Nothing written by a verify

- **WHEN** a published version is verified
- **THEN** the fake store records no put, attach or name, the fake signer records no sign, and the host's record is unchanged

### Requirement: Verify shows the notes the index names

Where the version's index names an artifact of ecosystem `notes`, verify
SHALL read its bytes from the store by the digest the index names and
show them beside the version, with the notes' digest; the notes' claims
are told with every other artifact's. An index that names no notes SHALL
show none, and notes whose bytes are not text SHALL be answered
unreadable naming the digest (3, 58, 134, core.4).

#### Scenario: A published version's notes

- **WHEN** a published version is verified, as text and with `--json`
- **THEN** the answer names the notes' digest and their text, equal to the bytes the store holds, the text answer prints them after the claims, and the notes' provenance claim is told by the host's signer

#### Scenario: A version with no notes

- **WHEN** a version whose index names no `notes` artifact is verified
- **THEN** the answer shows no notes, and every claim is told as before

### Requirement: An acceptance a store holds is named as made and counts for no check

An acceptance claim attached to the index or to an artifact SHALL be
listed in verify's answer as an acceptance, made by the signer the
policy names that made it, or by no named signer, and counted for no
check, whatever the policy names; it SHALL stay attached and never be
removed (verify-answers-a-claim-signed-under-timbers-old-type, 9).

#### Scenario: An old acceptance by a signer the policy names

- **WHEN** a version's index carries an acceptance claim by `ci`, and the policy asked names `ci` as a signer that may claim provenance and a promotion
- **THEN** the answer lists that acceptance made by `ci` and counted for no check, and claims-of the index still answers it

#### Scenario: An old acceptance by a signer the policy no longer names

- **WHEN** a version's index carries an acceptance claim by `gate`, a signer the policy asked names for nothing
- **THEN** the answer lists that acceptance as made by no named signer, counted for no check, naming the signers checked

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

### Requirement: A claim counts alike in either form

verify, each check of a move, each apply and the check of an export
SHALL count a claim under the type that stays and one under timber's type
of before alike, where the kind, the signer and the facts are the same and
each names its repository or was taken before the names, and a policy SHALL
name neither form
(`verify-answers-a-claim-signed-under-timbers-old-type`).

#### Scenario: One version, verified in each form

- **WHEN** two versions carry the same claims by the same required signers, one version's in the form of before and the other's in the form that stays
- **THEN** verify counts each claim of both

#### Scenario: A channel moved back

- **WHEN** a channel whose newest promotion is in the form that stays is moved back to a version whose every claim was signed before
- **THEN** the move is counted, and an apply of that version is counted

#### Scenario: An export of both forms

- **WHEN** an export holds promotions, reports and links of both forms
- **THEN** each is checked under its own signature, and the answer names the kind of each

### Requirement: A carried verdict by a listed computer's key counts

Verify SHALL tell a verdict that a provenance carries as the merge queue's
result, and count it where a signer that the policy names by an `ssh` key
made it and may claim a verdict of its check, as it counts a workflow
signer's.

#### Scenario: A result a computer signed

- **WHEN** the policy lists `box` with its key, `kinds = ["verdict"]` and `checks = ["notes:build"]`, sluice landed a revision on `box`'s pass of `notes:build`, and the published version is verified
- **THEN** the carried verdict is told as made by `box`, and counts

#### Scenario: Another check

- **WHEN** `box`'s `checks` list `image:build` alone
- **THEN** the verdict of `notes:build` is told as made by `box`, and does not count

### Requirement: Verify counts a result as a check of a move does

Verify SHALL count a carried verdict only where a check of a move would
count it: by its signer's entry at the landed head, and by the entry in the
policy that verify read the requirement from. What the result says SHALL be
read from the merge queue's signed statement alone.

#### Scenario: A landing that changes a signer's key

- **WHEN** a landing gives `box` another key, its version carries a result by that new key, and `timber verify` reads the acceptance at the judging revision, which lists the older key
- **THEN** the verdict does not count

#### Scenario: A provenance by no listed signer

- **WHEN** an artifact's only provenance was made by no signer that the policy lists for a provenance, and it carries a result that `box` signed
- **THEN** the verdict does not count, whatever its check

### Requirement: Verify counts a computer's move as an apply does

Verify SHALL count a promotion that a key signed where an apply counts it: the
policy at the governed branch's landed head lists that key among the channel's
promoters (`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A claim counted by a computer's move

- **WHEN** `studio`, one of `beta`'s promoters by a host key, moved `beta` to `0.2.0` counting `laptop`'s provenance, the head then lists no `laptop`, and `timber verify 0.2.0` runs
- **THEN** the provenance is told as made by `laptop`, and counts

#### Scenario: A computer that is no promoter

- **WHEN** the same promotion was signed by a key that the head lists for provenance alone
- **THEN** the promotion is passed over, and changes nothing of what verify tells

### Requirement: Verify says why a claim's names count for nothing

`timber verify` SHALL list a claim that names another repository, another
component or none as not counted, with its signer, and SHALL say what it
names and what it was read for.

#### Scenario: A build record of another project

- **WHEN** a version of `acme/shop` carries a build record by a listed signer that names `https://github.com/acme/site`
- **THEN** verify lists it as made by that signer and not counted, and names both repositories
