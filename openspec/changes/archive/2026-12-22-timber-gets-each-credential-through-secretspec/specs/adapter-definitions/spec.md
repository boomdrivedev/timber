## ADDED Requirements

### Requirement: A file in memory that cannot be made stops the operation

Under `path`, where the host cannot hold the credential's file in
memory, the operation SHALL answer unreadable naming the credential,
with the system's words. No program SHALL be run, and the credential
SHALL be written to no disk in its place.

#### Scenario: No memory for the file

- **WHEN** a definition hands credentials by path, and the host refuses the file in memory
- **THEN** apply answers unreadable naming the credential with the host's words, no program is run, and no file on a disk holds the credential

## MODIFIED Requirements

### Requirement: The definition says how its credentials are handed

`credentials` SHALL be `path` or `value`. With it, an installation's
`credentials` SHALL map variables to SecretSpec names, or, where the
definition names `credential`, the installation's `credential` SHALL
name one (`installation-credentials`). `path` hands the path of a file
in memory that holds the credential alone, gone when the operation ends.
`value` hands the text, its trailing whitespace trimmed. Each SHALL
reach the operation's own runs alone (`timber-keeps-no-credential`).

#### Scenario: A credential by its path

- **WHEN** a definition names `credentials = "path"`, an installation names `credentials = { AWS_SHARED_CREDENTIALS_FILE = "NETWORK_STAGING" }`, and the installation's store holds `NETWORK_STAGING`
- **THEN** each run is given `AWS_SHARED_CREDENTIALS_FILE` set to the path of a file that holds the credential byte for byte and is on no disk, and no file is at that path once the operation ends

#### Scenario: A credential by its value

- **WHEN** a definition names `credentials = "value"`, an installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`, and the store holds the token and a newline
- **THEN** each run of the operation is given `CLOUDFLARE_API_TOKEN` set to the token without the newline, and the token is in no argument and no answer

#### Scenario: Credentials an adapter does not take

- **WHEN** a definition names no `credentials`, and an installation's table names `credentials`
- **THEN** desired, current and apply answer unreadable naming the installation and `credentials`

### Requirement: A credential's variable is the installation's own

A variable an installation's `credentials` names SHALL NOT be `PATH`,
`HOME` or `TMPDIR`, one the definition's `env` sets, or one beginning
`TIMBER_`. One that is SHALL answer desired, current and apply
unreadable, naming the installation and the variable.

#### Scenario: A credential in PATH

- **WHEN** an installation names `credentials = { PATH = "CF_PRODUCTION" }`
- **THEN** apply answers unreadable naming the installation and `PATH`, and no program is run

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

- **WHEN** a job whose store is `env://` holds `CF_PRODUCTION`, and the installation names `credentials = { CLOUDFLARE_API_TOKEN = "CF_PRODUCTION" }`
- **THEN** each run sees `CLOUDFLARE_API_TOKEN` and no `CF_PRODUCTION`

### Requirement: A definition may name its one credential's variable

A definition that names `credentials` MAY name `credential`, the
variable its one credential is handed in. Its installations SHALL then
name
`credential`, a SecretSpec name, and no `credentials`. A `credential` that is `PATH`, `HOME`
or `TMPDIR`, one `env` sets, or one beginning `TIMBER_` SHALL make the
definition unreadable naming it.

#### Scenario: A token in the definition's variable

- **WHEN** a definition names `credentials = "value"` and `credential = "GH_TOKEN"`, an installation names `credential = "FLUME_RELEASES"`, and the store holds `ghp_abc` for it
- **THEN** each run is given `GH_TOKEN` set to `ghp_abc`, and no argument holds `ghp_abc`

#### Scenario: Credentials where the definition names the variable

- **WHEN** that definition's installation names `credentials = { GH_TOKEN = "FLUME_RELEASES" }`
- **THEN** desired, current and apply answer unreadable naming the installation and `credentials`

#### Scenario: A credential's name with whitespace

- **WHEN** that definition's installation names `credential = "flume releases"`
- **THEN** apply answers unreadable naming the installation and `credential`, and no program is run

#### Scenario: A credential in PATH

- **WHEN** a definition names `credentials = "value"` and `credential = "PATH"`
- **THEN** the definition is unreadable naming `credential` and `PATH`

## REMOVED Requirements

### Requirement: A credential the host cannot give stops the operation

**Reason**: timber reads no `[credentials]`; an unreadable credential stops the apply before the adapter is reached.

**Migration**: `installation-credentials`, "A credential that cannot be read is unreadable, naming it and where timber looked", and `installation-apply`, "Apply reads every credential before the target's tool starts".
