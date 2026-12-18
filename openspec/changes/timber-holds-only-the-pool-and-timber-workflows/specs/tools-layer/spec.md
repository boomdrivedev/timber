## RENAMED Requirements

- FROM: `### Requirement: The workflow identity's check runs in a job dispatched by hand`
- TO: `### Requirement: The workflow identity's check runs by hand in a job that holds an identity token`

## MODIFIED Requirements

### Requirement: The workflow identity's check runs by hand in a job that holds an identity token

`cli:keyless`, tagged `check-keyless`, SHALL run the workflow identity
signer's group against Sigstore's public-good instance with the job's
own ID token, in a GitHub Actions job that holds the `id-token: write`
permission and installs no Nix, which a person runs by hand (core.38).
No workflow of timber's repository SHALL run it: its workflows are
sluice's pool and `timber.yml`. Run where the job gives no ID token, it
SHALL fail naming the setting it needs, and pass nothing it did not run.
No gate SHALL run it.

#### Scenario: The check in its job

- **WHEN** a person runs `moon run cli:keyless` in a GitHub Actions job that holds `id-token: write`, with Rust from `rust-toolchain.toml` and moon from `.prototools`
- **THEN** the signer group passes signing as that job's workflow identity, and `.github/workflows/` of timber's repository holds no workflow that runs it

#### Scenario: The check on a host

- **WHEN** `moon run cli:keyless` runs on a host whose variables name no ID token request
- **THEN** it fails naming `ACTIONS_ID_TOKEN_REQUEST_URL`, and passes nothing it did not run

#### Scenario: The gate runs no keyless check

- **WHEN** the gate runs for a landing to `main`
- **THEN** no task tagged `check-keyless` runs
