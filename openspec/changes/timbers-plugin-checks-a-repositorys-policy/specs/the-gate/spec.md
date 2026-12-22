# Spec Delta

## ADDED Requirements

### Requirement: timber's own policy passes timber check in a task of its own

`cli:policy` SHALL run `timber check`, built from the tree, over timber's
own `.config/timber.toml`. It SHALL carry the tag `check-timber` and no
other, and no other task SHALL carry that tag. Its key SHALL change with
the policy and with what the program is built from, which is its pin
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`).

#### Scenario: The task

- **WHEN** moon lists the tasks tagged `check-timber`
- **THEN** it lists `cli:policy` alone, whose one tag it is

#### Scenario: A change to the policy

- **WHEN** `.config/timber.toml` changes, and nothing else
- **THEN** `cli:policy` runs again

#### Scenario: A change to the site

- **WHEN** a page under `site/` changes, and nothing else
- **THEN** `cli:policy` replays from moon's cache

### Requirement: root:release fails a gate that does not require timber's check

`root:release` SHALL fail, naming the branch, where `main` or `bolt/*` of
`.config/sluice.toml` does not require `#check-timber`.

#### Scenario: A bolt's gate without it

- **WHEN** `root:release` reads a tree whose `[branches."bolt/*"]` requires no `#check-timber`
- **THEN** it fails, naming `bolt/*` and `#check-timber`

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
- **THEN** it passes, finds `cli:test` and `conformance:test` in `target`, and `cli:tools`, `cli:policy`, each by-hand task of `cli`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`, `plugin-herdr:host` and `conformance:coverage` each build in a folder of their own under `target/`

### Requirement: Every gate requires the static and fast layers and the archives

timber's `.config/sluice.toml` SHALL require of `bolt/*` and of `main`
`#check-static`, `#check-fast`, `#check-timber` and each output's task,
and of `main`
`nix:build` too. No gate SHALL require `#check-tools` or a
live check's tag, which agents and people run by hand
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).
The tasks tagged `check-static` SHALL be the tree's format, lint and
typecheck tasks, `root:commits` and `cli:schema-generated`, each tagged
`check-fast` too (core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` requires `#check-static`, `#check-fast`, `#check-timber`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin` and `site:release` and nothing else, and `[branches.main]` requires `#check-static`, `#check-fast`, `#check-timber`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`, `site:release` and `nix:build` and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:commits`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `root:lint-cargo-deny`, `nix:lint`, `nix:typecheck`, `typecheck` and `lint` of `seams`, `core`, `verify`, `fakes`, `conformance` and `cli`, and `cli:schema-generated`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing
