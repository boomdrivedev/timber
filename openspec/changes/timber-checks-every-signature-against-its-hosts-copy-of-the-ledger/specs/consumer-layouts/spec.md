# Spec Delta

## ADDED Requirements

### Requirement: A layout counts a person's promotion by the host's copy of the ledger

A layout SHALL count a person's promotion attached to a version by how
its act stands: by its place where the drive's store holds the promotion,
and else by whether its key stands under the ledger's last head taken. It
SHALL count one that waits, since a sync moves no channel, and none that
counts for nothing.

#### Scenario: A key revoked since, its act held

- **WHEN** the drive's store holds `chuck`'s promotion of `0.2.0`, which counts for good, `chuck`'s key was revoked since, and a layout that requires a promotion syncs `0.2.0`
- **THEN** the version is held

#### Scenario: A key revoked since, its act unknown

- **WHEN** the same promotion is attached to `0.2.0`, and the drive's store holds no such promotion
- **THEN** the version is refused naming the promotion as the claim found wanting, its words naming the key's fingerprint and the revocation's entry

### Requirement: A layout that needs a ledger the host lacks is unreadable

A sync that must tell a person's promotion under a domain that the host
holds no ledger of SHALL be unreadable, naming the signer, the root and
the domain, and SHALL hold no version under that policy.

#### Scenario: A consumer attached to no account

- **WHEN** a consumer's file requires a promotion by `chuck` under `acme`, the host is attached to no account, and it syncs a version whose one promotion names `person`
- **THEN** the sync is unreadable naming `chuck`, `acme` and the domain it pins, and the layout is unchanged
