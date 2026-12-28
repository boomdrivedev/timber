# Spec Delta

## ADDED Requirements

### Requirement: A landed commit names its signed results

With a yes, landed SHALL answer each result that the landing commit's
`Sluice-Signed-Result` trailers name, read by git's trailer rules in the form
`<check>@<system> sha256:<64 lowercase hex digits>`, and none where the commit
carries no such trailer or the one value `none` or `later-entry`
(`timber-reads-each-landing-from-its-landing-commit-alone`).

#### Scenario: Two results named

- **WHEN** a landing commit carries one trailer for `site:release@darwin-arm64` and one for `cli:dist@linux-x64`, each with a digest
- **THEN** landed answers both, each with its check, its system and its digest

#### Scenario: A commit that names none

- **WHEN** a landing commit carries no such trailer, or `Sluice-Signed-Result: none`, or `Sluice-Signed-Result: later-entry`
- **THEN** landed answers landed, naming no signed result

### Requirement: A signed-result trailer that cannot be read is unreadable

Where a landing commit's `Sluice-Signed-Result` value is of no form that sluice
writes, where `none` or `later-entry` stands beside another value, or where two
values name one check and system with different digests, landed SHALL answer
unreadable, naming the commit and the trailer and saying which, never landed
with no result in its place
(`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: A digest cut short

- **WHEN** a landing commit carries `Sluice-Signed-Result: site:release@darwin-arm64 sha256:4be1`
- **THEN** landed answers unreadable, naming the commit, `Sluice-Signed-Result` and the value

#### Scenario: Two digests for one check and system

- **WHEN** two trailers name `site:release@darwin-arm64` with different digests
- **THEN** landed answers unreadable, naming the commit and both digests

### Requirement: A signed result is known by the digest of its bytes as sluice wrote it

A signed result SHALL be told as the one that a landing commit names only by
the SHA-256 of its whole bytes as sluice wrote them, the signature included:
the envelope's own form for a host's, and the bundle for a pool's. The digest
SHALL come out the same from a provenance that carries the result.

#### Scenario: A host's result and a pool's

- **WHEN** a bare envelope and a bundle that sluice wrote are each read, carried in a provenance and read back
- **THEN** the digest of each is that of the bytes that sluice wrote

#### Scenario: Another signature over the same statement

- **WHEN** the same statement is signed by another key
- **THEN** its digest is another, and the commit's digest does not name it
