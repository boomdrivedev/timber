## ADDED Requirements

### Requirement: The fake projection fetches what a test sets

The fake projection SHALL answer fetch, for an upstream and a pin, with
the bytes, address and checksum a test set for that upstream's version,
its metadata naming the pin's ecosystem name and version, and absent
naming the name, the version and the upstream for a version given none;
it reaches nothing outside the process, and records each fetch with the
upstream and the pin it was given (84).

#### Scenario: A version set and a version not set

- **WHEN** a test sets `left-pad` 1.3.0's bytes and checksum at an upstream, and the fake projection is asked to fetch 1.3.0 and 9.9.9 from it
- **THEN** the first answers those bytes, the address set, that checksum and metadata naming `left-pad` 1.3.0, the second is absent naming `left-pad`, 9.9.9 and the upstream, and the fake's calls record both fetches

#### Scenario: Bytes of another checksum set

- **WHEN** a test sets an upstream's version to serve bytes whose digest is not the checksum it gives
- **THEN** fetch answers those bytes and that checksum as set, so the core can refuse naming both

### Requirement: The fake policy answers the policy for upstream packages a test sets

The fake policy SHALL answer policy-for of upstream packages with the
required claims and signers a test set, marked as given or written as
set, and with the given for upstream packages, a fetch by the signers
set that may claim one, where the test set none (C.10).

#### Scenario: No upstream policy set

- **WHEN** a test sets signers of which `box` may claim a fetch, and no policy for upstream packages, and the fake policy is asked for one
- **THEN** it answers a fetch by `box`, marked as given

#### Scenario: An upstream policy set

- **WHEN** a test sets a written policy for upstream packages requiring a fetch by `ci`
- **THEN** the fake policy answers that fetch by `ci`, not marked as given
