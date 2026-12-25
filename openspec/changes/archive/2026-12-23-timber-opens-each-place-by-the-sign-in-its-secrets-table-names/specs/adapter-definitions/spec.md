# Spec Delta

## MODIFIED Requirements

### Requirement: A run sees the host's variables less those the definition drops

Each run SHALL see the host's variables but those `drop` names, each a
variable's name or a prefix ending `*`, and those named as a credential
of the installation; then the definition's `env`; then
the credentials; then, for an apply's run, `TIMBER_INDEX`,
`TIMBER_VERSION`, `TIMBER_TAG`, `TIMBER_FILES` and `TIMBER_AT`, set to
the values of their placeholders (118, `timber-keeps-no-credential`).

#### Scenario: A host's own setting dropped

- **WHEN** a definition names `drop = ["ALCHEMY_*"]` and `env = { ALCHEMY_HOME = "{{scratch}}" }`, and timber runs with `ALCHEMY_PROFILE` and `ALCHEMY_HOME` set
- **THEN** each run sees no `ALCHEMY_PROFILE`, and `ALCHEMY_HOME` is the operation's own empty folder

#### Scenario: The version in an apply's variables

- **WHEN** the version `1.2.0` of the component `web`, at index `i2`, is applied
- **THEN** each run of the apply sees `TIMBER_INDEX` `i2`, `TIMBER_VERSION` `1.2.0` and `TIMBER_TAG` `web-v1.2.0`, and no run of the read sees any of them

#### Scenario: A credential of the job's own variables

- **WHEN** a job's own variables hold `CF_PRODUCTION`, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** each run sees `CLOUDFLARE_API_TOKEN` and no `CF_PRODUCTION`
