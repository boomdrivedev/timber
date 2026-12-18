## MODIFIED Requirements

### Requirement: The workflow identity's check runs in a job dispatched by hand

`cli:keyless`, tagged `check-keyless`, SHALL run the workflow identity
signer's group against Sigstore's public-good instance with the job's
own ID token, in a GitHub Actions job that a person dispatches by hand,
that holds the `id-token: write` permission, and that installs no Nix
(core.38). Run where the job gives no ID token, it SHALL fail naming
the setting it needs, and pass nothing it did not run. No gate SHALL
run it.

#### Scenario: The check in its job

- **WHEN** a person dispatches the workflow `keyless` on timber's repository
- **THEN** its one job takes Rust by rustup from `rust-toolchain.toml` and moon by proto from `.prototools`, installs no Nix, and runs `moon run cli:keyless` with the `id-token: write` permission, and the signer group passes signing as that job's workflow identity

#### Scenario: The check on a host

- **WHEN** `moon run cli:keyless` runs on a host whose environment names no ID token request
- **THEN** it fails naming `ACTIONS_ID_TOKEN_REQUEST_URL`, and passes nothing it did not run

#### Scenario: The gate runs no keyless check

- **WHEN** the gate runs for a landing to `main`
- **THEN** no task tagged `check-keyless` runs
