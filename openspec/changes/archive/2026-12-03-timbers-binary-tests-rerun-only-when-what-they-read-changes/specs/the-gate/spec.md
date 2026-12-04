## ADDED Requirements

### Requirement: Each task that runs end_to_end extends one task that names what it builds

Each task that runs a crate's `end_to_end` program SHALL extend one task
of its project that runs nothing and names what the program builds: the
crate's sources, its tests outside the other program's folder, the
sources of each project it depends on, and the workspace's `Cargo.toml`,
`Cargo.lock` and `rust-toolchain.toml`
(a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: The tasks that run end_to_end

- **WHEN** `moon task cli:tools` and `moon task cli:kms` are read
- **THEN** each extends `cli:end-to-end`, which runs nothing and carries no tag, and neither names a folder of another crate among its inputs

#### Scenario: A change to the seam program's tests

- **WHEN** a file under `crates/timber/tests/profiles` changes, and nothing else
- **THEN** `cli:tools` replays from moon's cache, and `cli:test` runs again

### Requirement: A binary or live test task's key names its programs' versions, not the shell's files

Each task that runs `end_to_end` SHALL add what its own tests read: the
files of another project through that project's group, the store path
of each program of the tree they run, `.prototools` where they run moon,
and the host's settings they read. Its key SHALL change with neither
`devenv.nix` nor `devenv.lock` as files
(a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: A change to the shell that moves no program

- **WHEN** `devenv.nix` changes, and the store path of each program `cli:tools` runs stays as it was
- **THEN** `cli:tools` replays from moon's cache

#### Scenario: A program's version

- **WHEN** the store path the shell names zot by, `TIMBER_TOOLS_ZOT`, changes, and nothing else
- **THEN** `cli:tools` runs again, and each live task's key stays as it was

#### Scenario: The herdr plugin's documents

- **WHEN** a file under `plugins/herdr/tests/docs` changes, and nothing else
- **THEN** `cli:tools` runs again, and `cli:test` replays from moon's cache

#### Scenario: A live run's setting

- **WHEN** the host's `TIMBER_TOOLS_KMS_KEY` changes, and nothing else
- **THEN** `cli:kms`'s key changes, and `cli:tools` replays from moon's cache
