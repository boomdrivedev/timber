# Spec Delta

## ADDED Requirements

### Requirement: A signature carries the material its profile verifies it by

A signature SHALL carry, beside its signer, its key id and its bytes,
the material its signer profile verifies it by where the policy's
listing alone does not hold it: for a workflow identity's signature,
its certificate and the log's entry, in the form Sigstore's bundle
writes them. The core SHALL read none of it. A signature that carries
none SHALL be written and read in the form it had before (10, 142).

#### Scenario: A workflow identity's signature read back

- **WHEN** an envelope whose signature carries a certificate and a log entry is written in its machine-readable form and read back
- **THEN** it is the same envelope, its signature carrying the same certificate and log entry

#### Scenario: A host key's signature written as before

- **WHEN** an envelope whose signature carries no material is written in its machine-readable form
- **THEN** its bytes are those it had before this change, and its digest is the same

### Requirement: verify names the run a CI job's signature was made in

verify SHALL answer, beside the signer and whether it expired, the run
of a CI job that the signature was made in where its signer profile
tells one: the branch it ran on, or none where it ran on no branch, and
the revision it ran at. A signature made in no run, as a key's is, SHALL
be answered with no run (13,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: A run read back

- **WHEN** verify's answer naming `main`, not expired, made in a run on the branch `main` at revision `4f2a9c1`, is written in its machine-readable form and read back
- **THEN** it is the same answer

#### Scenario: A key's signature

- **WHEN** verify tells a signature made with a host key
- **THEN** its answer names the signer and no run

### Requirement: The refusals of a move's run and of a version's build record

A move's refusal SHALL name, besides those a promotion gives: a policy's
move made in no run, or in a run on another branch than the one the
policy governs, naming its signer, the branch and where it ran; a
version whose build record is wanting, naming the first artifact, the
branch, the version's revision and why; and a person's move made in a
CI job's run, naming its signer and the run (58).

#### Scenario: Each refusal read back

- **WHEN** each of the three refusals is written in its machine-readable form and read back
- **THEN** it is the same refusal, naming what it names
