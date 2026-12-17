# Spec Delta

## ADDED Requirements

### Requirement: A channel pattern names the branches whose merges move it

A channel table whose name ends in `/*`, such as `[channels."alpha/*"]`,
or `[channels.<component>."alpha/*"]` where components are declared,
SHALL be read as a channel pattern of its component, naming in
`branches` the branches whose merges move it, one pattern `<prefix>/*`
(`each-bolt-moves-an-alpha-channel-of-its-own`,
`a-channel-is-its-component-and-its-name`).

#### Scenario: A pattern for each bolt

- **WHEN** the file declares no component, and `[channels."alpha/*"]` names `branches = "bolt/*"` and `prereleases = true`
- **THEN** the channels answer carries the pattern `alpha/*` naming `bolt/*`, and lists no channel `alpha/*`

#### Scenario: A pattern of a component

- **WHEN** the file declares `site` and `api`, and `[channels.site."alpha/*"]` names `branches = "bolt/*"`
- **THEN** the channels answer carries the pattern `alpha/*` of `site` naming `bolt/*`, and none of `api`

### Requirement: A channel pattern is no channel in force

The channels answer SHALL carry each channel pattern apart from the
channels in force and the held givens, once each, ordered by name and
then component, with its component and its branches, and SHALL list no
channel in force or held by a pattern's name. The profile SHALL read
`branches` alone of a pattern's table.

#### Scenario: beta and stable beside a pattern

- **WHEN** the file writes `[channels."alpha/*"]` naming `branches = "bolt/*"` and no other channel
- **THEN** the channels in force are `beta` and `stable`, the held givens are none, and the patterns are `alpha/*` alone

#### Scenario: No pattern

- **WHEN** the file at the revision declares no channel pattern, or the revision holds no policy file
- **THEN** the channels answer carries no pattern

### Requirement: A channel pattern outside its form is unreadable

A pattern that names no `branches`; `branches` that is not one string
`<prefix>/*` whose prefix is one or more segments of letters, digits,
`-`, `_` and `.`, none `.` or `..`, joined by `/`; or a pattern's name
holding a `*` before its `/*` SHALL make the channels and the
installations unreadable, naming the table and `branches` or the name.

#### Scenario: A pattern with no branches

- **WHEN** `[channels."alpha/*"]` names `prereleases = true` alone
- **THEN** the channels and the installations are unreadable naming `[channels."alpha/*"]` and `branches`

#### Scenario: Branches of another form

- **WHEN** `[channels."alpha/*"]` names `branches = "bolt/**"`, `branches = "bolt"` or `branches = ["bolt/*"]`
- **THEN** the channels and the installations are unreadable naming `[channels."alpha/*"]` and `branches`

#### Scenario: A star inside a pattern's name

- **WHEN** the file writes `[channels."al*ha/*"]` naming `branches = "bolt/*"`
- **THEN** the channels and the installations are unreadable naming `[channels."al*ha/*"]`

### Requirement: Branches on a channel that is no pattern are unreadable

A channel table whose name does not end in `/*` and that names
`branches` SHALL make the channels and the installations unreadable,
naming the table and `branches`, and saying that only a channel pattern,
a table whose name ends in `/*`, names branches.

#### Scenario: Branches under beta

- **WHEN** `[channels.beta]` names `branches = "bolt/*"`
- **THEN** the channels and the installations are unreadable naming `[channels.beta]` and `branches`, and saying only a channel pattern names branches
