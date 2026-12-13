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
file declares the language `rust`. Each SHALL have a `typecheck` and a
`lint` task, each tagged `check-static` and `check-fast`, and the one
`test` task each Rust project inherits, tagged `check-fast`.
`root:format` formats their files with the rest of the tree
(`each-part-is-a-moon-project`, `one-task-per-check`).

#### Scenario: Each crate's project

- **WHEN** moon gives the projects `seams`, `verify`, `core`, `fakes`, `conformance` and `cli`
- **THEN** each one's source is its crate's folder and its language `rust`, and it has `typecheck` and `lint`, each tagged `check-static` and `check-fast`, and `test`, tagged `check-fast`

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

### Requirement: CI builds the flake and runs the fast layer

timber's CI, `.github/workflows/ci.yml`, SHALL run on each push to
`main` and on each pull request. On Linux and on macOS it SHALL build
the flake's default package, and run the fast layer,
`moon run ':#check-fast'`, in the devenv shell. CI SHALL be the public
build, which no branch's gate requires, since sluice gates each landing
(`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

#### Scenario: The workflow

- **WHEN** `.github/workflows/ci.yml` is read
- **THEN** it runs on pushes to `main` and on pull requests, its `build` job runs `nix build .#default` and its `fast` job runs `devenv shell -- moon run ':#check-fast'`, each on `ubuntu-latest` and on `macos-latest`

#### Scenario: The gate requires no job of CI's

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** each branch it names requires moon's tasks by the tag `#check-static`, and no check of CI's
