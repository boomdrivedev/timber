# Spec Delta

## ADDED Requirements

### Requirement: A job's trade names its drive's registry

A trade's 200 answer SHALL be read for `registry`. It is the drive's path
in its account's registry, a registry host followed by a root's path, or
`null` where the account names none. An answer with no `registry`, or
with another value, SHALL be kept as the cloud naming no registry, with
the value. The job SHALL keep the newest answer's registry, and no
answer's registry SHALL stop the store's sync
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A registry named

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": "registry.timber.dev/acme/shop"`
- **THEN** the job's registry is `registry.timber.dev/acme/shop`, and the store syncs with the token

#### Scenario: An account that names none

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": null`
- **THEN** the job's drive has no registry, and the store syncs with the token

#### Scenario: A cloud that names nothing

- **WHEN** the stand-in cloud answers a trade 200 with a token and no `registry`
- **THEN** the job's registry is the cloud naming none, and the store syncs with the token

#### Scenario: A registry of no form

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": "https://ghcr.io"`
- **THEN** the job's registry is the cloud naming none, with that value, and the store syncs with the token
