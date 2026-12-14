## MODIFIED Requirements

### Requirement: Prune removes cache entries and nothing else

Prune SHALL ask the store only to list and remove cache entries, and
SHALL ask nothing of the drive store, a signer, a projection or a target.
Every name, digest and claim outside the cache space SHALL read back as
before, and prune SHALL keep nothing (145, 54, 22, 34, 61).

#### Scenario: A released version beside old entries

- **WHEN** a version is published, accepted and promoted, its cache entries are past their time, and prune runs
- **THEN** the entries are removed, every name the store held outside `cache/` resolves to the digest it did, every claim on those digests is listed as before, and the drive store, the signers, the projections and the targets were asked nothing
