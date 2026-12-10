## MODIFIED Requirements

### Requirement: The table names the API, the dataset, the credential and the dashboards

The profile's table SHALL hold four required keys (C.10, C.12): `api`,
`https://` followed by a host; `dataset`, non-empty with no whitespace,
no `/` and no leading `-`; `credential`, a non-empty name with no
whitespace; and `dashboards`, a non-empty list of the component's output
names, each once. A missing key or one of another form SHALL make every
operation unreadable naming the installation and the key, with nothing
run.

#### Scenario: An address in the clear

- **WHEN** the table names `api = "http://api.us-east-1.aws.dash0.com"`
- **THEN** apply is unreadable naming `api`, and the CLI is not run

#### Scenario: No dashboards named

- **WHEN** the table names `dashboards = []`
- **THEN** apply is unreadable naming `dashboards`, and the CLI is not run

### Requirement: desired is the channel's head

The profile SHALL answer desired with the head the core hands it, once
its table reads, and absent where the core's head is absent (31, 88).

#### Scenario: An empty channel

- **WHEN** desired is asked of an installation whose channel's head the core answers absent
- **THEN** desired is absent, and the CLI is not run

### Requirement: Apply refuses anything but dashboards with identifiers of their own

apply SHALL refuse the version, naming the output and the document,
with no run reaching Dash0's API, where a document is neither a
`Dashboard` nor a `PersesDashboard`, a dashboard has no identifier, two
documents give one identifier, a document gives the installation's
marker's identifier, or an output's file holds no dashboard.

#### Scenario: A check rule among the dashboards

- **WHEN** an output's file holds a dashboard and a `CheckRule`
- **THEN** apply is refused naming the output and `CheckRule`, and no run reaches Dash0's API

#### Scenario: A dashboard with no identifier

- **WHEN** an output's file holds a `PersesDashboard` with no `dash0.com/id` label
- **THEN** apply is refused naming the output and the dashboard, and no run reaches Dash0's API

#### Scenario: One identifier twice

- **WHEN** two outputs' files each hold a dashboard with the identifier `overview`
- **THEN** apply is refused naming `overview` and both outputs, and no run reaches Dash0's API

### Requirement: The marker is a dashboard of timber's own in the dataset

What timber applied to a dataset for an installation SHALL be recorded in
one dashboard of timber's own there, the marker (119): of kind
`Dashboard`, in the folder `/timber`, its display name naming the
repository, component and installation. Its identifier SHALL be
`timber-` followed by the first 32 hexadecimal characters of the
SHA-256 of `<owner>/<name>/<component>/<installation>`, the owner and
name the checkout's repository.

#### Scenario: The marker's identifier

- **WHEN** apply runs for the installation `deneb` of the component `dashboards` in the checkout of `madswan-dev/dashboards`
- **THEN** the marker it writes has the identifier `timber-` and the first 32 hexadecimal characters of the SHA-256 of `madswan-dev/dashboards/dashboards/deneb`

### Requirement: The marker's description is its record

The marker's description SHALL be one JSON object of the form
`timber/dash0/v1`. It names the repository, the component and the
installation; the index and version last applied in full, where there
is one; every identifier timber may have applied there and not
removed; and the index and version of an apply not finished, where
there is one.

#### Scenario: A record read back

- **WHEN** a marker written naming the index of `1.3.0`, `overview` and `sluice` is read back from Dash0
- **THEN** the record names the same index, version and identifiers, and no apply in progress

### Requirement: Apply removes only what the marker names and the version does not hold

Once the files are applied, apply SHALL delete, by `dashboards delete
<id> --force`, each dashboard the marker named before this apply that
the version does not hold, and no other (C.12, rule core.75). A marker
Dash0 holds deleted SHALL still name what timber applied. Where there is
no marker, apply SHALL remove nothing.

#### Scenario: A dashboard taken out of the repository

- **WHEN** the marker names `overview` and `sluice` as applied, and the version holds `overview` alone
- **THEN** apply deletes `sluice` and no other dashboard

#### Scenario: A dashboard made by hand

- **WHEN** the dataset holds `mine`, made in Dash0's UI, and the marker does not name it
- **THEN** no apply deletes `mine`

#### Scenario: No marker

- **WHEN** the dataset holds no marker for the installation, and apply runs
- **THEN** apply deletes no dashboard

### Requirement: current is the version the marker names

current SHALL read the marker and answer the index it names as applied
in full, where the marker is held undeleted, is of the form
`timber/dash0/v1`, names the checkout's repository and the
installation's component and name, and names no apply in progress (89).

#### Scenario: After a converged apply

- **WHEN** the marker names the index `A` as applied in full and no apply in progress
- **THEN** current answers `A`

### Requirement: current is unread where the marker does not say

current SHALL answer unread with the reason, never a digest, where
there is no marker, naming the dataset; where it is deleted, naming
when Dash0 says it was; where it names an apply in progress, naming
its index and the one before or none; and where it is of another form
or names another repository, component or installation, saying what it
holds (119).

#### Scenario: A dataset timber never applied to

- **WHEN** Dash0 answers `dashboard "<marker>" not found` for the marker
- **THEN** current is unread naming the dataset, and is no digest

#### Scenario: An apply that did not finish

- **WHEN** the marker names the index `B` in progress over `A`
- **THEN** current is unread naming `B` and `A`

#### Scenario: A deleted marker

- **WHEN** Dash0 answers the marker with a `dash0.com/deleted-at` annotation
- **THEN** current is unread naming when it was deleted, and the next apply writes the marker back

## REMOVED Requirements

### Requirement: The Dash0 target is a target profile of its own

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The Dash0 target is a target profile an installation names by `dash0`".

## ADDED Requirements

### Requirement: The Dash0 target is a target profile an installation names by `dash0`

The Dash0 target SHALL implement the target seam for one dataset of
Dash0, pushed to from the host that holds its credential (B.7, C.12).
It SHALL be bound under the profile name `dash0`, among every target
profile the binding holds. It SHALL be reached through the target seam
alone, and SHALL name Dash0 and its CLI only under `profiles/target/`
(rules core.1, core.2).

#### Scenario: An installation names the Dash0 target

- **WHEN** the installation `deneb` writes `target.dash0 = { api = "https://api.us-east-1.aws.dash0.com", dataset = "deneb", credential = "dash0-dashboards", dashboards = ["dashboards"] }`
- **THEN** apply reaches the Dash0 target with `deneb`'s settings

### Requirement: A marker written under the key of before reads as made

A marker whose record names its installation under the key of before
SHALL be read as that installation's marker, as written, and the next
apply that writes the marker SHALL write its record naming
`installation`
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).

#### Scenario: A marker of before

- **WHEN** the dataset's marker of `deneb` records its installation under `environment`, naming the index of `1.3.0` as applied in full, and current is asked <!-- boom: allow environment -->
- **THEN** current answers the index of `1.3.0`

#### Scenario: The next apply writes the new form

- **WHEN** `1.4.0` is applied to `deneb` over that marker
- **THEN** the marker's record names `deneb` under `installation`, and `overview` and `sluice` as the marker of before did, less any the version does not hold
