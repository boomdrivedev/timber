# Spec Delta

## MODIFIED Requirements

### Requirement: Each trade asks a new identity token for the cloud's address

Each trade SHALL ask the job's ID token with the cloud's origin as its
audience, and send it as the bearer of `POST <origin>/ci/v2/sync-token`
with the body `{ "store": "timber_<drive>" }`, taking the answer's token,
store and end as the store's sync token. timber SHALL trade only where
the sync holds no token or the one it holds is due, and SHALL ask a new
identity token for each trade.

#### Scenario: A trade given

- **WHEN** in a job of drive `d1`, the sync of `timber_d1` asks a token, and the cloud answers 200 with a token, `timber_d1` and an end fifteen minutes later
- **THEN** the job's token endpoint was asked once, with the cloud's origin as its audience; the cloud was sent its token as the bearer of `POST /ci/v2/sync-token` and the body `{ "store": "timber_d1" }`; and the sync holds the cloud's token for `timber_d1` until that end

#### Scenario: Two trades

- **WHEN** a job's sync trades, and trades again once its token is due
- **THEN** the job's token endpoint was asked twice, and each trade sent the identity token of its own ask

### Requirement: A job's trade names its drive's registry

A trade's 200 answer SHALL be read for `registry`: an object of the
registry's `name`, the drive's `path` in it and `hosted`, and no other
field, whose `<name>/<path>` is a registry host and a root's path; or
`null` where the drive has none. An answer with no `registry`, or
another value, SHALL be kept as the cloud naming no registry, with the
value. The job SHALL keep the newest answer's, and no answer's registry
SHALL stop the store's sync
(`timber-binds-the-registry-of-the-checkouts-drive`).

#### Scenario: A registry named

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": { "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false }`
- **THEN** the job's registry is `ghcr.io/acme-inc/shop`, not hosted, and the store syncs with the token

#### Scenario: An account that names none

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": null`
- **THEN** the job's drive has no registry, and the store syncs with the token

#### Scenario: A cloud that names nothing

- **WHEN** the stand-in cloud answers a trade 200 with a token and no `registry`
- **THEN** the job's registry is the cloud naming none, and the store syncs with the token

#### Scenario: A registry of no form

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": "registry.timber.dev/acme/shop"`, a string, or an object that lacks `hosted`, holds a field more, or whose `name` is `https://ghcr.io`
- **THEN** the job's registry is the cloud naming none, with that value, and the store syncs with the token

#### Scenario: The cloud's own registry

- **WHEN** the stand-in cloud answers a trade 200 with a token and `"registry": { "name": "registry.timber.dev/acme", "path": "shop", "hosted": true }`
- **THEN** the job's registry is `registry.timber.dev/acme/shop`, hosted, and the store syncs with the token

## ADDED Requirements

### Requirement: A job's publish to its sign-in's registry is proven on staging, by hand

A test tagged `check-sign-in-registry` SHALL push a policy and the
workflow `timber init actions` writes, its job trading at staging's
cloud, to the default branch of a repository registered with a staging
drive. It SHALL pass only where the push's run publishes, the
publish's answer names the store `registry <name>/<path>` that the
drive's account names, and that registry serves the version's index. No
gate task SHALL run it (`no-gate-check-needs-a-persons-sign-in`).

#### Scenario: A push on staging

- **WHEN** `moon run cli:sign-in-registry` runs naming a repository registered with a staging drive whose account names `ghcr.io/acme-inc`, the drive's path `shop`
- **THEN** the push's run concludes success; the publish's answer names the store `registry ghcr.io/acme-inc/shop` and a version's index; `ghcr.io/acme-inc/shop/<owner>/<name>` serves that index; and a commit that removes the files the test added is pushed

#### Scenario: A sign-in that names another registry

- **WHEN** the test runs, and the drive's account names a registry other than the one the test is told
- **THEN** it fails naming both registries, and prints the push's run

### Requirement: The sign-in check refuses to run without its settings

The check SHALL read its settings from the host's `devenv.local.nix`:
`TIMBER_TOOLS_SIGN_IN_REPOSITORY`, the repository; `TIMBER_TOOLS_SIGN_IN_REGISTRY`,
the drive's registry as the sign-in names it, `<name>/<path>`; and
`TIMBER_TOOLS_SIGN_IN_TOKEN`, the file of a token that may push to the
repository and run its actions. It SHALL refuse to run without one,
naming each that is missing, and where the repository sets no
`TIMBER_DRIVE`, naming it.

#### Scenario: Run without the settings

- **WHEN** `moon run cli:sign-in-registry` runs with none of the three settings
- **THEN** it fails naming `TIMBER_TOOLS_SIGN_IN_REPOSITORY`, `TIMBER_TOOLS_SIGN_IN_REGISTRY` and `TIMBER_TOOLS_SIGN_IN_TOKEN`, and nothing reaches GitHub

#### Scenario: A repository with no drive

- **WHEN** the three settings are named, and the repository sets no variable `TIMBER_DRIVE`
- **THEN** it fails naming the repository and `TIMBER_DRIVE`, and pushes nothing
