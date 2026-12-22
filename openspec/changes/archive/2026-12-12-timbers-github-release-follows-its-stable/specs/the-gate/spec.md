# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Every branch's gate requires check-static alone`
- TO: `### Requirement: A bolt's gate requires check-static alone, and main's adds the archives`

## MODIFIED Requirements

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
- **THEN** it passes, finds `cli:test` and `conformance:test` in `target`, and `cli:tools`, each by-hand task of `cli`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `plugin-herdr:host` and `conformance:coverage` each build in a folder of their own under `target/`

### Requirement: A bolt's gate requires check-static alone, and main's adds the archives

timber's `.config/sluice.toml` SHALL require `#check-static` alone of
`bolt/*`, and of `main` `#check-static` and each Linux archive's
`cli:dist-<system>`, so no test, and no nix or site build, runs in any
gate. The tasks tagged `check-static` SHALL be the tree's format, lint
and typecheck tasks and `cli:schema-generated`, which checks the drive
profile's events against weir's generator, and no other, each keeping
its layer's tag, so agents and people run every layer by hand (core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` requires `#check-static` and nothing else, and `[branches.main]` requires `#check-static`, `cli:dist-x86_64-linux` and `cli:dist-aarch64-linux` and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `root:lint-cargo-deny`, `nix:lint`, `nix:typecheck`, `typecheck` and `lint` of `seams`, `core`, `verify`, `fakes`, `conformance` and `cli`, and `cli:schema-generated`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing
