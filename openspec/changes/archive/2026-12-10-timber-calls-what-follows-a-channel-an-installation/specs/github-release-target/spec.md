## MODIFIED Requirements

### Requirement: The table names the credential and the assets

The profile's table SHALL hold two required keys (C.10, C.12):
`credential`, a non-empty name with no whitespace; and `assets`, a list
of the component's output names, each once, possibly empty. Each name
SHALL be letters, digits, `.`, `-` and `_`, neither beginning nor ending
with `.`, since GitHub renames any other. A missing key or one of
another form SHALL make every operation unreadable naming the
installation and the key, with nothing run.

#### Scenario: An asset GitHub would rename

- **WHEN** the table names `assets = ["flume linux"]`
- **THEN** apply is unreadable naming `assets` and `flume linux`, and `gh` is not run

#### Scenario: An asset named twice

- **WHEN** the table names `assets = ["flume.tar.gz", "flume.tar.gz"]`
- **THEN** apply is unreadable naming `assets`, and `gh` is not run

#### Scenario: A release of notes alone

- **WHEN** the table names `assets = []`
- **THEN** the table reads, and apply attaches no asset

### Requirement: desired is the channel's head

The profile SHALL answer desired with the head the core hands it, once
its table reads, and absent where the core's head is absent (31, 88).

#### Scenario: An empty channel

- **WHEN** desired is asked of an installation whose channel's head the core answers absent
- **THEN** desired is absent, and `gh` is not run

### Requirement: current is the version of the release GitHub marks latest

current SHALL read the release GitHub marks latest in the repository and
SHALL answer the digest the store resolves the installation's component's
version name of its tag to (89, rule core.4).

#### Scenario: After a converged apply

- **WHEN** GitHub marks `v0.31.0`'s release latest and the store resolves the component's version `v0.31.0` to the index `A`
- **THEN** current answers `A`

## REMOVED Requirements

### Requirement: The GitHub release target is a target profile of its own

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The GitHub release target is a target profile an installation names by `github_release`".

## ADDED Requirements

### Requirement: The GitHub release target is a target profile an installation names by `github_release`

The GitHub release target SHALL implement the target seam for the
releases of one repository on GitHub, pushed to from the host that holds
its credential (B.7, C.12). It SHALL be bound under the profile name
`github_release`, among every target profile the binding holds, reached
through the target seam alone, and SHALL name GitHub and `gh` only under
`profiles/target/` (rules core.1, core.2).

#### Scenario: An installation names the GitHub release target

- **WHEN** the installation `github` writes `target.github_release = { credential = "flume-releases", assets = ["flume-x86_64-linux.tar.gz"] }`
- **THEN** apply reaches the GitHub release target with `github`'s settings
