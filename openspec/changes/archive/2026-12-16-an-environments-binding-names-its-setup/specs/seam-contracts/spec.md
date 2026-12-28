# Spec Delta

## ADDED Requirements

### Requirement: The policy's installations carry each one's setup

The policy's installations answer SHALL carry, for each installation,
the names of its setup in the order the policy writes them, each as
written, or none where the installation names none
(`an-installation-applied-in-ci-names-its-setup`). The policy SHALL
carry the setup and act on none of it: no apply, publish, check or move
reads or installs an installation's setup.

#### Scenario: An installation applied in CI with its setup

- **WHEN** the policy at a revision declares `staging` of `control-plane`, following `beta`, applied by the CI service `github-actions`, with the setup `mise` and then `proto`
- **THEN** installations answers `staging` of `control-plane`, applied by the CI service `github-actions`, with the setup `mise` and then `proto`

#### Scenario: An installation that names no setup

- **WHEN** the policy at a revision declares `prod`, which names no setup
- **THEN** installations answers `prod` naming no setup

### Requirement: An installation's setup, written and read back

The installations answer's machine-readable form SHALL write an
installation's setup under `setup`, as a list of its names in the order
of their install, and SHALL write no `setup` for an installation that
names none. It SHALL read an installation written with no `setup` as
naming none (57).

#### Scenario: Written and read back

- **WHEN** an installations answer holding `staging`, with the setup `proto`, is written in its machine-readable form and read back
- **THEN** `staging` is written with `setup` `["proto"]`, and reads back the same

#### Scenario: An answer written before setups

- **WHEN** an installations answer whose installations carry no `setup` is read
- **THEN** each installation reads as naming no setup, and writes back with no `setup`
