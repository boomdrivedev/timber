# Spec Delta

## MODIFIED Requirements

### Requirement: The refusals of a move's run and of a version's build record

A move's refusal SHALL name, besides those a promotion gives: a policy's move
by no key and made in no run on the branch the policy governs, naming its
signer, the branch and where it ran; a version whose build record is wanting,
naming the first artifact, the branch, the version's revision and why, the
signed result or the file that it lacks among them; and a person's move made
in a CI job's run, naming its signer and the run (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names

## ADDED Requirements

### Requirement: A signer says whether a listing names a key

The signer seam SHALL answer, for a signer as a policy lists it, whether the
listing names a key, whose signatures are made in no run. The host key and the
key service SHALL answer yes for a listing of their own form, and every other
profile no. A profile that does not say SHALL be read as no, so a workflow's
signature that names no run is never taken for a key's.

#### Scenario: Each form of listing

- **WHEN** each bound profile is asked of a host key's line, a key service's key ARN, a workflow's identity and a member under a root
- **THEN** the first two are told as keys and the last two are not

#### Scenario: A profile that does not say

- **WHEN** a signer profile gives no answer of its own
- **THEN** no listing is told as a key through it

### Requirement: Landed names the signed results that the landing commit names

With a yes, landed SHALL also answer each signed result that the landing
commit names: its check, its system and the digest of the whole signed result.
It SHALL answer none where the commit names none, and a no SHALL name none.
The answer's JSON SHALL leave the key out where there are none, so an answer
without it reads back as one that names none.

#### Scenario: A result read back

- **WHEN** landed answers yes naming the result `sha256:4be1…` of `site:release` on `darwin-arm64`, and the answer is read back from its JSON
- **THEN** it is the same answer

#### Scenario: An answer that names none

- **WHEN** an answer of landed whose JSON holds no results is read
- **THEN** it reads as one that names none

### Requirement: A provenance and a policy's move state their executor in one form

The body of timber's own form of a provenance, and that of a `ci` promotion,
SHALL state its executor as
`"executor": { "name": <signer>, "confined": <true or false> }`, one type for
both. A provenance in SLSA's layout SHALL hold the same two members as
`timber_executor` in `runDetails.builder`, the form that SLSA asks of an
extension field (`timbers-claims-move-to-the-catalogued-kinds`). A person's
move SHALL state none.

#### Scenario: Both read back

- **WHEN** a provenance and a `ci` promotion that state the executor `studio`, not confined, are each written and read back
- **THEN** each states the same executor, and that it was not confined

#### Scenario: SLSA's layout

- **WHEN** a provenance in SLSA's layout holds `timber_executor` in `runDetails.builder`
- **THEN** it reads as the same statement

#### Scenario: The member under another name or in another place

- **WHEN** a provenance in SLSA's layout holds `executor` in its builder, or among its internal parameters, and no `timber_executor`
- **THEN** it reads as one that states no executor

#### Scenario: A person's move

- **WHEN** `timber promote` answers the statement that a member signs
- **THEN** its body holds no executor

### Requirement: A body that states no executor reads as an open one's

A provenance or a promotion that states no executor SHALL read as made by an
executor that was not confined, naming none, and SHALL be written again in the
form that it had, so its claim keeps its digest
(`a-channels-policy-says-which-executors-it-trusts`).

#### Scenario: A body written before

- **WHEN** a provenance and a `ci` promotion made before the statement was written are read and written again
- **THEN** each reads as an open executor's, and gives the same form
