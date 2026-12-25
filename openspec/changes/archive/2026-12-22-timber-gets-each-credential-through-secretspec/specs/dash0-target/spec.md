## ADDED Requirements

### Requirement: The credential is the installation's, handed by a file in memory

The table's `credential` SHALL name a credential of the installation's
store (`installation-credentials`). current, apply and report SHALL hand
the CLI, as `--auth-token-file`, the path of a file in memory that holds
the token alone and is gone when the operation ends. No argument or
variable of a run SHALL hold the token (64, rule core.21). desired SHALL
be handed none.

#### Scenario: The store lacks the token

- **WHEN** the table names `credential = "DASH0_DASHBOARDS"` and the installation's store holds none
- **THEN** apply is unreadable naming `DASH0_DASHBOARDS` and the store, and the CLI is not run

#### Scenario: The token goes by a file in memory

- **WHEN** the store holds `DASH0_DASHBOARDS`, and apply runs
- **THEN** every run that reaches Dash0's API is handed `--auth-token-file` with that file's path, no argument or variable of any run holds the token, and no file is at the path once apply answers

## MODIFIED Requirements

### Requirement: The table names the API, the dataset, the credential and the dashboards

The profile's table SHALL hold four required keys (C.10, C.12): `api`,
`https://` followed by a host; `dataset`, non-empty with no whitespace,
no `/` and no leading `-`; `credential`, a SecretSpec name; and `dashboards`, a non-empty list of the component's output
names, each once. A missing key or one of another form SHALL make every
operation unreadable naming the installation and the key, with nothing
run.

#### Scenario: An address in the clear

- **WHEN** the table names `api = "http://api.us-east-1.aws.dash0.com"`
- **THEN** apply is unreadable naming `api`, and the CLI is not run

#### Scenario: No dashboards named

- **WHEN** the table names `dashboards = []`
- **THEN** apply is unreadable naming `dashboards`, and the CLI is not run

### Requirement: The Dash0 target is a target profile an installation names by `dash0`

The Dash0 target SHALL implement the target seam for one dataset of
Dash0, pushed to with the installation's credential (B.7, C.12).
It SHALL be bound under the profile name `dash0`, among every target
profile the binding holds. It SHALL be reached through the target seam
alone, and SHALL name Dash0 and its CLI only under `profiles/target/`
(rules core.1, core.2).

#### Scenario: An installation names the Dash0 target

- **WHEN** the installation `deneb` writes `target.dash0 = { api = "https://api.us-east-1.aws.dash0.com", dataset = "deneb", credential = "DASH0_DASHBOARDS", dashboards = ["dashboards"] }`
- **THEN** apply reaches the Dash0 target with `deneb`'s settings

## REMOVED Requirements

### Requirement: The credential is the host's, handed by its path

**Reason**: The credential comes from the installation's store, not a file the host names.

**Migration**: "The credential is the installation's, handed by a file in memory".
