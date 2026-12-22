# Spec Delta

## ADDED Requirements

### Requirement: Status shows each installation's setup

Status SHALL answer, with each installation it shows, the names of its
setup as the policy's installations answer them at the landed head, in
the order of their install, or none where the installation names none
(`an-installation-applied-in-ci-names-its-setup`). It SHALL read the
setup from the policy alone, and install and reach nothing that it
names.

#### Scenario: An installation applied in CI with its setup

- **WHEN** the policy declares `srv`, on `stable`, applied by the CI service `github-actions`, with the setup `proto`
- **THEN** status answers `srv` with the setup `proto`, and no target is asked anything

#### Scenario: An installation that names no setup

- **WHEN** the policy declares `desk`, which names no setup
- **THEN** status answers `desk` naming no setup, and its state as before

### Requirement: Each setup on the command line

`timber status` SHALL print an installation's setup on its line, after
what runs its apply, as `setup` then its names in the order of their
install, separated by `, `, and nothing of it for an installation that
names none; `--json` SHALL carry it as the installation's `setup`, a
list of its names in that order, and no `setup` for one that names none
(57). timber's action reads the setup from that list.

#### Scenario: Two installations, as text and JSON

- **WHEN** `timber status` is asked as text and with `--json`, and the policy declares `srv` applied by the CI service `github-actions` with the setup `mise` and then `proto`, and `desk` naming no setup
- **THEN** the text prints `applied by ci github-actions; setup mise, proto` at the end of `srv`'s line and nothing of a setup on `desk`'s, and the JSON carries `srv`'s `setup` as `["mise", "proto"]` and no `setup` for `desk`
