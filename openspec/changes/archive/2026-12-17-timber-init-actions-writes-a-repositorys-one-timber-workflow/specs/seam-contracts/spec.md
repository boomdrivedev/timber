# Spec Delta

## ADDED Requirements

### Requirement: The channels answer carries the channel patterns apart

The same channels answer SHALL carry, apart from the channels in force
and the held givens, each channel pattern the policy declares, once
each, ordered by name and then component, each with its component and
the branches whose merges move it, written as `patterns`; an empty list
where it declares none, and an answer written before patterns reads as
none (`each-bolt-moves-an-alpha-channel-of-its-own`).

#### Scenario: A pattern written and read back

- **WHEN** the channels answer carries `beta` and `stable` in force and the pattern `alpha/*` naming `bolt/*`
- **THEN** its machine-readable form writes `patterns` holding `alpha/*` with `bolt/*`, and reads back the same answer

#### Scenario: An answer from before patterns

- **WHEN** a channels answer's machine-readable form holds `in_force` and `held` and no `patterns`
- **THEN** it reads with no pattern

### Requirement: A target answers the credentials its installation names

A target SHALL answer, for an installation, the name of each of the
host's credentials that its settings name, once each, in order by name,
read from its own settings alone and opening no credential; none for a
target that takes none; and unreadable naming the key, as desired is,
where it cannot read its settings (`timber-keeps-no-credential`).

#### Scenario: The GitHub release target's credential

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `credential = "gh-release"` and `assets = []`
- **THEN** it answers `gh-release`, and no file is opened

#### Scenario: An adapter's credentials

- **WHEN** a target over a definition that takes credentials is asked those of an installation naming `credentials = { CLOUDFLARE_API_TOKEN = "cf-production", AWS_SHARED_CREDENTIALS_FILE = "aws-staging" }`
- **THEN** it answers `aws-staging` and `cf-production`, in that order

#### Scenario: A cache on Attic

- **WHEN** the Nix cache target is asked the credentials of an installation whose table names `attic = "fleet:site"` and `closures = ["site"]`, and no `credential`
- **THEN** it answers none

#### Scenario: A key the target does not read

- **WHEN** the GitHub release target is asked the credentials of an installation whose table names `token = "ghp_abc"` beside its two keys
- **THEN** it answers unreadable naming `token`, and its words hold no `ghp_abc`
