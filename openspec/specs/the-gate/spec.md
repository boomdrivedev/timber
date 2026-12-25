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

- **WHEN** `root:targets` reads a tree where `cli:test` and `cli:policy` set no `CARGO_TARGET_DIR`
- **THEN** it fails and names `cli:test`, `cli:policy` and the folder `target`

#### Scenario: A script that a task runs builds the binary in a subshell

- **WHEN** `root:targets` reads a tree where a task runs a script that runs `(cargo build -p timber)`, and that task and `cli:test` set no `CARGO_TARGET_DIR`
- **THEN** it fails and names the two tasks

#### Scenario: The tree as it is

- **WHEN** `root:targets` reads the tree
- **THEN** it passes, finds `cli:test` and `conformance:test` in `target`, and `cli:policy`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`, `plugin-herdr:host` and `conformance:coverage` each build in a folder of their own under `target/`

### Requirement: Each crate's tests build into two programs

Each crate's `tests` folder SHALL build at most two test programs:
`end_to_end`, which holds each test that runs timber's binary or a real
tool, and compiles to nothing without the crate's `tools` feature; and
one other, whose tests start no process
(logic-is-tested-as-units-and-few-tests-run-the-binary).

#### Scenario: The command line's programs

- **WHEN** `cargo test -p timber-command --features tools --no-run` builds the command line's tests
- **THEN** it builds the test programs `profiles` and `end_to_end`, and no other

#### Scenario: The tests without the feature

- **WHEN** `cargo test -p timber-command` runs
- **THEN** `end_to_end` runs no test, and `profiles` runs the profiles' seam suites over the KMS stand-in, the file and image projections, and the npm projection with no npm

### Requirement: The command line's tests start an example of a fixed id

`end_to_end` SHALL start timber as the example `timber` of
`timber-command`, whose tree id is fixed, so a commit builds no test of
the command line again
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
The program's own crate, `timber`, SHALL hold one test, which runs its
binary once.

#### Scenario: A run narrowed to the program

- **WHEN** `moon run command:tools` runs with no example built
- **THEN** it builds the example `timber` first, and each test that starts timber starts that example

### Requirement: A live run is a module of end_to_end, run by hand alone

Each run against a person's or a vendor's service SHALL be a module of
`end_to_end`'s module `live`, and SHALL run by hand, under a tag of its
own, by a task that runs that module alone
(no-gate-check-needs-a-persons-sign-in).

#### Scenario: A live run by hand

- **WHEN** `moon task command:kms` is read
- **THEN** it runs the `end_to_end` program's tests under `live::kms_account` alone, under the tag `check-kms`

### Requirement: A unit and seam test task reruns only when what its tests read changes

Each Rust project SHALL inherit its one unit and seam test task, `test`,
tagged `check-fast`, from `.moon/tasks/rust.yml`. Its key SHALL change
with the crate's sources and its tests outside `tests/end_to_end`, the
sources of each project it depends on, the workspace's `Cargo.toml` and
`Cargo.lock` and `rust-toolchain.toml`, and with no other file. No
project's moon file SHALL list the paths of another project for it
(a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: A change to a binary test

- **WHEN** a file under `crates/timber-command/tests/end_to_end` changes, and nothing else
- **THEN** `command:test` replays from moon's cache, and `command:tools` runs

#### Scenario: A change to a seam

- **WHEN** a file under `crates/timber-seams/src` changes
- **THEN** the `test` task of each Rust project runs again

#### Scenario: A change to the shell alone

- **WHEN** `devenv.nix` changes, and nothing else
- **THEN** each Rust project's `test` replays from moon's cache

#### Scenario: The bindings files

- **WHEN** a file under `nix/tests/files` changes, and nothing else
- **THEN** `command:test` runs again, and each other Rust project's `test` replays

### Requirement: root:targets reads the tasks a project inherits

`root:targets` SHALL read each project's own tasks and the tasks of
`.moon/tasks/<language>.yml` for a project of that language, a task of
the project's of the same name setting what it sets over them. It SHALL
take a cargo build that names no package as a build of the package
whose folder it runs from.

#### Scenario: An inherited task builds the binary of its crate

- **WHEN** `root:targets` reads a tree where `.moon/tasks/rust.yml` gives each Rust project a `test` that runs `cargo test`, and a task of the root runs `cargo test -p app` with no `CARGO_TARGET_DIR`, `app` being a Rust project with a binary
- **THEN** it fails and names the root's task, `app:test` and the folder `target`

#### Scenario: A project's task of an inherited name

- **WHEN** `root:targets` reads that tree with `app`'s own `test` setting `CARGO_TARGET_DIR` to `target/own` and no command
- **THEN** it passes, `app:test` building `app` in `app/target/own` with the inherited command

### Requirement: Each task that runs end_to_end extends one task that names what it builds

Each task that runs a crate's `end_to_end` program SHALL extend one task
of its project that runs nothing and names what the program builds: the
crate's sources, its tests outside the other program's folder, the
sources of each project it depends on, and the workspace's `Cargo.toml`,
`Cargo.lock` and `rust-toolchain.toml`
(a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: The tasks that run end_to_end

- **WHEN** `moon task command:tools` and `moon task command:kms` are read
- **THEN** each extends `command:end-to-end`, which runs nothing and carries no tag, and neither names a folder of another crate among its inputs

#### Scenario: A change to the seam program's tests

- **WHEN** a file under `crates/timber-command/tests/profiles` changes, and nothing else
- **THEN** `command:tools` replays from moon's cache, and `command:test` runs again

### Requirement: A binary or live test task's key names the files that pin its programs

Each task that runs `end_to_end` SHALL add what its own tests read: the
files of another project through that project's group, `devenv.nix` and
`devenv.lock` where they run a program those files pin, `.prototools`
where they run moon, and the host's settings they read
(a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: A change to the shell

- **WHEN** `devenv.nix` changes, and nothing else
- **THEN** `command:tools` runs again, and `command:kms`'s key stays as it was

#### Scenario: A program's version

- **WHEN** `devenv.lock` moves the nixpkgs that the shell's zot and git are built from, and nothing else
- **THEN** `command:tools` runs again, and `command:kms`'s key stays as it was

#### Scenario: The herdr plugin's documents

- **WHEN** a file under `plugins/herdr/tests/docs` changes, and nothing else
- **THEN** `command:tools` runs again, and `command:test` replays from moon's cache

#### Scenario: A live run's setting

- **WHEN** the host's `TIMBER_TOOLS_KMS_KEY` changes, and nothing else
- **THEN** `command:kms`'s key changes, and `command:tools` replays from moon's cache

### Requirement: No task names a variable that the shell sets from its pins

No task SHALL name among its inputs a variable that the devenv shell
sets from a pin of `devenv.nix` or `devenv.lock`; it SHALL name those
two files in its place. moon counts a task whose input is a variable
that is set as affected by every change, and every task downstream of
it (a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: A change to design text

- **WHEN** a commit changes one file under `design/` and nothing else, and `moon query tasks --affected --downstream deep` is asked in the devenv shell with `MOON_BASE` and `MOON_HEAD` naming the commit's parent and the commit, as sluice asks it
- **THEN** it lists `root:format`, `root:commits` and `root:lint-biome`, and no task of `cli`, `command` or `verify`

#### Scenario: A change to the shell's lock

- **WHEN** a commit changes `devenv.lock` and nothing else, asked the same way
- **THEN** it lists `command:test`, `command:schema-generated`, `command:tools` and `verify:module` among the tasks

### Requirement: The gate holds each git crate's hash to its tree

The flake's package SHALL fetch each git package of `Cargo.lock` by the
hash `nix/git-crates.nix` holds beside its revision. `nix:typecheck`
SHALL run sluice's check, `nix/tests/git-crates.nix` of the sluice
`flake.lock` pins, and fail where a git package has no entry, an entry
names none, or its revision is not the lock's or its hash not its
tree's (`a-tools-flake-takes-each-git-dependency-from-its-lock`).

#### Scenario: The tree as it is

- **WHEN** `nix:typecheck` runs
- **THEN** the case "Each git crate's hash is its tree's" holds over `Cargo.lock`, `nix/git-crates.nix` and the trees `TIMBER_GIT_TREES` names, and builds nothing

#### Scenario: weir moved without its hash

- **WHEN** the case runs over a `Cargo.lock` that moves weir's crates to another revision
- **THEN** it gives one line for each of weir's crates, naming the lock's revision and the one `nix/git-crates.nix` holds

#### Scenario: A hash that is not its tree's

- **WHEN** the case runs over `nix/git-crates.nix` with livestore-contrib's hash for weir's crates
- **THEN** it gives one line for each of weir's crates, naming that hash and `nix hash path` of weir's tree

### Requirement: No dependency binds timber's license

`root:lint-cargo-deny` SHALL read, by the cargo-deny `devenv.nix` pins,
the license of each crate that the workspace's build resolves, for every
target and every feature, against the list and the exceptions that
`deny.toml` holds, and SHALL fail naming each crate with no license or
with only licenses that neither allows. Each license that `deny.toml`
allows SHALL leave timber free to be MIT OR Apache-2.0
(a-tools-dependencies-leave-its-license-free).

#### Scenario: The tree as it is

- **WHEN** `root:lint-cargo-deny` runs over the tree
- **THEN** each crate's license, or one side of an OR in it, is on the list, `option-ext`'s MPL-2.0 is its exception, and it passes

#### Scenario: A crate whose license is off the list

- **WHEN** timber's build takes a crate under GPL-3.0 alone
- **THEN** `root:lint-cargo-deny` fails naming the crate and GPL-3.0

#### Scenario: A crate with no license

- **WHEN** timber's build takes a crate that names no license
- **THEN** `root:lint-cargo-deny` fails naming the crate

#### Scenario: A crate that one side of an OR leaves free

- **WHEN** timber's build takes a crate under MIT OR GPL-3.0
- **THEN** `root:lint-cargo-deny` passes

#### Scenario: A crate that only a feature or another platform takes

- **WHEN** timber's build takes a crate under LGPL-2.1 by a feature alone, or one under AGPL-3.0 for another platform alone
- **THEN** `root:lint-cargo-deny` fails, naming the license

#### Scenario: A crate under MPL-2.0

- **WHEN** timber's build takes `option-ext` under MPL-2.0, and then a crate of another name under MPL-2.0
- **THEN** `root:lint-cargo-deny` passes the first, and fails the second naming MPL-2.0

### Requirement: Every gate requires the static and fast layers and the archives

timber's `.config/sluice.toml` SHALL require of `bolt/*` and of `main`
`#check-static`, `#check-fast` and each output's task, and of `main`
`nix:build` too. No gate SHALL require `#check-timber`, `#check-tools` or
a live check's tag, which agents and people run by hand
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).
The tasks tagged `check-static` SHALL be the format, lint and typecheck
tasks, `root:commits` and `command:schema-generated`, each tagged
`check-fast` too (core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` requires `#check-static`, `#check-fast`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin` and `site:release` and nothing else, and `[branches.main]` requires `#check-static`, `#check-fast`, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`, `site:release` and `nix:build` and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:commits`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `root:lint-cargo-deny`, `nix:lint`, `nix:typecheck`, `lint` of `seams`, `core`, `verify`, `fakes`, `conformance`, `command` and `cli`, and `command:schema-generated`, each tagged `check-fast` too, and no test among them

#### Scenario: The flake's evaluation builds nothing

- **WHEN** `nix:typecheck` runs
- **THEN** it evaluates the flake's packages and modules offline and read-only against a dummy store, and builds nothing

### Requirement: timber check reads timber's own checkout in a task of its own

`cli:policy` SHALL run `timber check --strict-workflows`, built from the
tree, over timber's own checkout. It SHALL be the one task with the tag
`check-timber`, its only tag. Its key SHALL change with the policy,
`.config/sluice.toml`, each workflow and the program's sources, its pin
(`a-plugins-check-is-a-program-that-its-project-pins-and-runs`). No gate
SHALL require it while `timber.yml` hands its credentials through the
action's input, which `timber check` refuses.

#### Scenario: The credentials of timber.yml

- **WHEN** `cli:policy` runs while `timber.yml` gives timber's action the input `credentials`
- **THEN** it fails with one refusal, naming `.github/workflows/timber.yml` and `jobs.timber.env`, and no gate required it

#### Scenario: The task

- **WHEN** moon lists the tasks tagged `check-timber`
- **THEN** it lists `cli:policy` alone, whose one tag it is

#### Scenario: A change to the policy

- **WHEN** `.config/timber.toml` changes, and nothing else
- **THEN** `cli:policy` runs again

#### Scenario: A change to a gate or a workflow

- **WHEN** `.config/sluice.toml` or a file of `.github/workflows/` changes, and nothing else
- **THEN** `cli:policy` runs again

#### Scenario: A change to the site

- **WHEN** a page under `site/` changes, and nothing else
- **THEN** `cli:policy` replays from moon's cache

#### Scenario: A workflow that runs a check

- **WHEN** a workflow `ci.yml` of timber's runs `cargo test`, and `cli:policy` runs
- **THEN** one of its refusals names `.github/workflows/ci.yml` and `cargo test`
