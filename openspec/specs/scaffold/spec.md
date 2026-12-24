# scaffold Specification

## Purpose
The shape timber's code takes from sluice: the six crates of its
workspace, each a moon project with a task for each check, the one way
their dependencies run, and CI's public build of the flake and run of
the fast layer
(`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

## Requirements

### Requirement: The workspace has six crates

timber's Cargo workspace SHALL have six members, each a folder under
`crates/`: the seams, `timber-seams`; the check of a drive's export,
`timber-verify`; the core, `timber-core`; the fakes, `timber-fakes`;
the conformance suite, `timber-conformance`; and the command line,
`timber`, whose binary is the first surface of the one core
(`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

#### Scenario: The workspace's members

- **WHEN** `cargo metadata --no-deps` reads the workspace
- **THEN** it gives the packages `timber-seams`, `timber-verify`, `timber-core`, `timber-fakes`, `timber-conformance` and `timber`, each from its folder under `crates/`, and no other

### Requirement: Each crate is a moon project with a task for each check

`.moon/workspace.yml` SHALL list each crate as a project of its own,
`seams`, `verify`, `core`, `fakes`, `conformance` and `cli`, whose moon
file declares the language `rust`. Each SHALL have a `lint` task,
Clippy, which is its type check too, tagged `check-static` and
`check-fast`, and the one `test` task each Rust project inherits, tagged
`check-fast`, and no `cargo check` task.
`root:format` formats their files with the rest of the tree
(`each-part-is-a-moon-project`, `one-task-per-check`).

#### Scenario: Each crate's project

- **WHEN** moon gives the projects `seams`, `verify`, `core`, `fakes`, `conformance` and `cli`
- **THEN** each one's source is its crate's folder and its language `rust`, and it has `lint`, tagged `check-static` and `check-fast`, and `test`, tagged `check-fast`, and no `typecheck`

### Requirement: The crates' dependencies run one way

Each crate's normal dependencies on timber's crates SHALL run one way,
from the command line down to the seams. The seams SHALL take none; the
check of a drive's export and the fakes, the seams; the core, the seams
and the check; the conformance suite, the seams, the core and the fakes;
and the command line, the seams, the check and the core. No crate SHALL
take the command line.

#### Scenario: The normal dependencies

- **WHEN** `cargo metadata --no-deps` gives each crate's normal dependencies on timber's crates
- **THEN** they are those this requirement lists, and no other

### Requirement: Only tests take the fakes and the conformance suite

A crate other than the conformance suite SHALL take the fakes for its
tests alone, as a dev-dependency, and a crate SHALL take the
conformance suite for its tests alone. So no build of the seams, the
check of a drive's export, the core or the command line holds a fake.

#### Scenario: The dev-dependencies

- **WHEN** `cargo metadata --no-deps` gives each crate's dependencies on timber's crates
- **THEN** `timber-verify` and `timber-core` take `timber-fakes` as a dev-dependency alone, and `timber` takes `timber-fakes` and `timber-conformance` as dev-dependencies alone

### Requirement: The gate builds the flake, and no workflow runs a layer of checks

timber's repository SHALL keep no CI workflow of its own: its workflows
are sluice's pool and `timber.yml`. Main's gate SHALL require
`nix:build`, which builds the flake on deneb. No workflow SHALL run a
layer of checks or a commit check
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: The workflow

- **WHEN** `.github/workflows/` is listed
- **THEN** it holds `sluice.yml`, `sluice-pr.yml` and `timber.yml`, and no `ci.yml`

#### Scenario: The gate requires no job of CI's

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** each branch it names requires moon's tasks by the tags `#check-static` and `#check-fast`, `main` adds the archives' tasks and `nix:build`, and no branch requires a job of a workflow
