## MODIFIED Requirements

### Requirement: Apply leaves a marker of what it applied

After a converged update, apply SHALL write a marker on the machine
naming the index digest applied, the version, the closure's root and
the time of the switch (119). It SHALL write it in the state directory
of the user the fleet deploys as, under a path naming the publishing
repository, the component and the installation, replacing an earlier
marker whole.

#### Scenario: The marker after a switch

- **WHEN** apply converges `srv` on version `0.4.0` at index `sha256:aa…`
- **THEN** the marker for `srv` names `sha256:aa…`, `0.4.0`, the closure's root and the time of the switch

### Requirement: current is what the machine runs, read through the marker

current SHALL read the closure the machine runs and the marker for the
installation, and answer the marker's digest where the machine runs the
closure the marker names (89, 119, C.12). It SHALL never guess a
digest.

#### Scenario: Running what timber applied

- **WHEN** the marker names root `…-a` at `sha256:aa…`, and the machine runs `…-a`
- **THEN** current answers `sha256:aa…`

### Requirement: current is unread where the marker does not say what runs

Where no marker is held, current SHALL answer unread naming the closure
the machine runs. Where the machine runs another closure than the
marker names, it SHALL answer unread naming both. Where the machine
cannot be reached, it SHALL answer unread with the words of what could
not reach it (89, 119, 58).

#### Scenario: Deployed by hand after timber

- **WHEN** the marker names root `…-a` and the machine runs `…-b`
- **THEN** current is unread naming `…-b` as run and `…-a` as the marker's

#### Scenario: A machine timber never applied

- **WHEN** the machine holds no marker for the installation
- **THEN** current is unread naming the closure it runs and saying no marker of timber's is held

## REMOVED Requirements

### Requirement: The clan push profile is a target profile of its own

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "The clan push profile is a target profile an installation names by `clan`".

## ADDED Requirements

### Requirement: The clan push profile is a target profile an installation names by `clan`

The clan push profile SHALL implement the target seam for one machine
of a clan fleet, pushed to from a host that holds the machine's key
(B.7, C.12). It SHALL be bound under the profile name `clan`, among
every target profile the binding holds. It SHALL be reached through the
target seam alone, and it SHALL name clan, Nix and ssh only under
`profiles/target/` (rules core.1, core.2).

#### Scenario: An installation names the clan profile

- **WHEN** the installation `srv` writes `target.clan = { machine = "swancloud-srv", closure = "swancloud-srv" }`
- **THEN** apply reaches the clan push profile with `srv`'s settings
