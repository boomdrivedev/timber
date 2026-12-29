# Spec Delta

## ADDED Requirements

### Requirement: The landing answers the results that a landing names

The landing SHALL answer, for a landed revision, one of three: the signed
results that its landing commit names, each a check, a system and the
SHA-256 of the result's bytes, an empty set where the commit says that
there is none; that no landing of the branch up to it says anything of
results; or that it says nothing of them and an earlier one does, naming
that one.

#### Scenario: Two checks named

- **WHEN** a landing names a result of `app:build` and one of `site:release`
- **THEN** the answer holds both, in the landing's order, each with its system and its digest

#### Scenario: No result named

- **WHEN** neither a landing nor any before it says anything of results
- **THEN** the answer is that none does, neither absent nor unreadable

### Requirement: The landing reads a signed result

The landing SHALL read the bytes of a signed result into its envelope, the
system it ran on, and each check that ran in it, with its build identity,
its outcome and the digest of each file it made. It SHALL verify no
signature and name no signer. Bytes in no form of the landing's SHALL be
unreadable, with why.

#### Scenario: A result read

- **WHEN** the bytes of a run in which `app:build` passed and made one file are read
- **THEN** the answer holds that check with its build identity, its pass and the file's digest, and the envelope whole

#### Scenario: Other bytes

- **WHEN** the bytes `not a result` are read
- **THEN** the answer is unreadable

### Requirement: The landing gives the command that makes a result again

The landing SHALL give, for a branch, a landed revision and a check, the
whole command that makes the check's files and signed result again, so a
refusal names a command that runs as written, and the core names no
landing's program.

#### Scenario: The command

- **WHEN** the command is asked for a check of a landed revision
- **THEN** it names the revision and the check

### Requirement: A signed result's store name is spelled once

A signed result's store name SHALL be `cache/runs/sha256-` and the 64 hex
digits of its bytes' SHA-256, made by the seams' one function, which the
core and every store profile call.

#### Scenario: The name of a result

- **WHEN** the seams spell the name of the result whose bytes' digest is `sha256:` and 64 times `a`
- **THEN** it is `cache/runs/sha256-` and 64 times `a`

### Requirement: A cache entry named again where it is gets a new moment

A name under `cache/` that is made at the digest it is at already, with
that digest expected, SHALL stay there and take the moment of that make as
its push moment. No other name of the store SHALL change.

#### Scenario: The same digest again

- **WHEN** a cache entry is made at a digest, and later made at it again from it
- **THEN** the listing answers the entry at that digest with the later moment

### Requirement: A signed result is listed as no build's entry

The listing of the cache entries of a build profile SHALL name no signed
result, whose name bears no build identity.

#### Scenario: A result beside an entry

- **WHEN** a store holds one build's entry and one signed result, and its cache entries are listed
- **THEN** the listing has the build's entry alone

### Requirement: A lost result is a refusal of its own

The refusal for a signed result that the store lacks, or for a file that
the result names for its check, SHALL name the check, the result's digest,
the file's where it is the file that is gone, and the command that makes
both again. It SHALL round-trip through the machine-readable form (57,
58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal of a lost result and the refusal of a lost file are each written as JSON and read back
- **THEN** each reads as the same refusal

#### Scenario: The words

- **WHEN** the refusal is said as text
- **THEN** it names the check, the digest and the whole command, and says that this commit stays without a release, and that the next landing carries it where it comes within 7 days of that command's run

### Requirement: A landing that says nothing of its results is a refusal of its own

The refusal for a landing that says nothing of signed results, where an
earlier landing of the branch does, SHALL name both revisions, and SHALL
round-trip through the machine-readable form (57, 58).

#### Scenario: The refusal round-trips

- **WHEN** the refusal naming a landing and the earlier one is written as JSON and read back
- **THEN** it reads as the same refusal
