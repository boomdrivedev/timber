# Spec Delta

## ADDED Requirements

### Requirement: A job's hosted registry is signed in to as the job

Where a job's trade answer marks its drive's registry `hosted`, the
binding SHALL sign in as the job, with the job's cloud origin, at the
host of that registry's `name`: in the store it binds, and in each store
that a version's record names at that host. Where the answer's registry
is not hosted, and outside a job, every store's credential SHALL be the
host's Docker configuration's.

#### Scenario: A hosted publish

- **WHEN** a job of the drive `d1` publishes, and its trade answer's `registry` is `{ "name": "registry.timber.dev/acme", "path": "shop", "hosted": true }`
- **THEN** publish binds `registry.timber.dev/acme/shop` and signs in there with the job's identity token for the job's cloud origin

#### Scenario: A record at the hosted registry

- **WHEN** a job's apply of the same drive reads a version whose record names `registry registry.timber.dev/acme/shop`
- **THEN** the store the record names signs in with the job's identity token, as the bound store does

#### Scenario: An outside registry

- **WHEN** a job's trade answer's `registry` is `{ "name": "ghcr.io/acme-inc", "path": "shop", "hosted": false }`
- **THEN** no store of the binding signs in as the job, and each reaches its credential through the Docker configuration
