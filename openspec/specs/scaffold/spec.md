# scaffold Specification

## Purpose
The shape timber's code takes from sluice: the eight crates of its
workspace, each a moon project with a task for each check, the one way
their dependencies run, and CI's public build of the flake and run of
the static and unit layers
(`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

## Requirements

### Requirement: The workspace has eight crates

timber's Cargo workspace SHALL have eight members, each a folder under
`crates/`: the seams, `timber-seams`; the check of a drive's export,
`timber-verify`; the rule of when an apply starts, `timber-starts`;
the core, `timber-core`; the fakes, `timber-fakes`;
the conformance suite, `timber-conformance`; the command line,
`timber-command`, the first surface of the one core; and the program,
`timber` (`the-scaffold-is-sluices-and-the-binary-names-its-revision`).

#### Scenario: The workspace's members

- **WHEN** `cargo metadata --no-deps` reads the workspace
- **THEN** it gives the packages `timber-seams`, `timber-verify`, `timber-starts`, `timber-core`, `timber-fakes`, `timber-conformance`, `timber-command` and `timber`, each from its folder under `crates/`, and no other

### Requirement: The program's crate alone reads the id of its files

The program's crate SHALL hold `main.rs`, `build.rs` and one test, and
its build script alone SHALL read the id of the checkout's files, which
`main.rs` hands the command line as a value. So a commit compiles no
library again
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: A commit of a document alone

- **WHEN** a build has made the binary, a commit changes one file under `design/`, and `cargo build -p timber` runs again
- **THEN** cargo compiles the package `timber` and no other

### Requirement: Each crate is a moon project with a task for each check

`.moon/workspace.yml` SHALL list each crate as a project of its own,
the program's as `cli`, whose moon file declares the language `rust`. Each SHALL have a `lint` task,
Clippy, which is its type check too, tagged `check-static`, and the
one `test` task each Rust project inherits, tagged `check-unit`, and no
`cargo check` task.
`root:format` formats their files with the rest of the tree
(`each-part-is-a-moon-project`, `one-task-per-check`).

#### Scenario: Each crate's project

- **WHEN** moon gives the projects `seams`, `verify`, `starts`, `core`, `fakes`, `conformance`, `command` and `cli`
- **THEN** each one's source is its crate's folder and its language `rust`, and it has `lint`, tagged `check-static`, and `test`, and no `typecheck`
- **AND** `test` is tagged `check-unit`, that of `core`, `conformance` and `command` `check-subcutaneous` too, and that of `cli` `check-e2e` in its place

### Requirement: The crates' dependencies run one way

Each crate's normal dependencies on timber's crates SHALL run one way,
from the program down to the seams. The seams and the rule of
when an apply starts SHALL take none; the
check of a drive's export and the fakes, the seams; the core, the seams
and the check; the conformance suite, the seams, the core and the fakes;
the command line, the seams, the check and the core; and the program,
the command line. No other crate SHALL take the command line, and none
the program.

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
- **THEN** `timber-verify` and `timber-core` take `timber-fakes` as a dev-dependency alone, `timber-command` takes `timber-fakes` and `timber-conformance` as dev-dependencies alone, and `timber` takes neither

### Requirement: No workflow runs a layer of checks

timber's repository SHALL keep no CI workflow of its own: its workflows
are sluice's pool and `timber.yml`. No workflow SHALL run a
layer of checks or a commit check
(`a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins`).

#### Scenario: The workflow

- **WHEN** `.github/workflows/` is listed
- **THEN** it holds `sluice.yml`, `sluice-pr.yml` and `timber.yml`, and no `ci.yml`

#### Scenario: The gate requires no job of CI's

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** each branch it names requires moon's tasks by the tags `#check-static` and `#check-openspec`, `main` by `#check-unit`, `#check-subcutaneous`, `#check-contract` and `#check-e2e` too, and by each output's task once those are on (off since 28 December 2026), and no branch requires a job of a workflow
