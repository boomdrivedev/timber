# the-gate Specification

## Purpose
The checks of the gate on the tree as a whole, which hold how the gate
runs its tasks in one checkout.

## Requirements

### Requirement: Each task that builds a binary builds it in its own folder

Each task that builds a binary of the workspace SHALL build it in a
target folder that no other such task uses. Thus no build of one task
writes the binary that the tests of another task run. `root:targets`
SHALL fail where two tasks build one binary in one folder, and SHALL
name the tasks and the folder (core.25).

#### Scenario: Two tasks build the timber binary in one folder

- **WHEN** `root:targets` reads a tree where `cli:test` and `cli:tools` set no `CARGO_TARGET_DIR`
- **THEN** it fails and names `cli:test`, `cli:tools` and the folder `target`

#### Scenario: A script that a task runs builds the binary in a subshell

- **WHEN** `root:targets` reads a tree where a task runs a script that runs `(cargo build -p timber)`, and that task and `cli:test` set no `CARGO_TARGET_DIR`
- **THEN** it fails and names the two tasks

#### Scenario: The tree as it is

- **WHEN** `root:targets` reads the tree
- **THEN** it passes, and `cli:tools`, each by-hand task of `cli`, `plugin-herdr:host` and `conformance:coverage` each build in a folder of their own under `target/`

### Requirement: Every branch's gate requires check-static alone

timber's `.config/sluice.toml` SHALL require `#check-static` alone of
every branch it names, for the projects a candidate affects, so no test,
and no cargo, nix or site build, runs in any gate. The tasks tagged
`check-static` SHALL be the tree's format, lint and typecheck tasks and
no other, each keeping its layer's tag, so agents and people run every
layer by hand (core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` and `[branches.main]` each require `#check-static` and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `nix:lint`, `nix:typecheck`, and `typecheck` and `lint` of `seams`, `core`, `fakes`, `conformance` and `cli`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing
