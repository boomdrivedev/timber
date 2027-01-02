# the-gate Specification

## Purpose
The checks of the gate on the tree as a whole, which hold how the gate
runs its tasks in one checkout.

## Requirements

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
A test SHALL refuse an example that is not built, or that is older than
a file it was built from, naming the command that builds it.
The program's own crate, `timber`, SHALL hold one test, which runs its
binary once.

#### Scenario: A run narrowed to the program

- **WHEN** `moon run command:tools` runs with no example built
- **THEN** it builds the example `timber` first, and each test that starts timber starts that example

#### Scenario: An example of older code

- **WHEN** a source of `timber-command` changes and `cargo test -p timber-command --features tools --test end_to_end` runs with the example built before
- **THEN** each test that starts timber fails, naming the file that changed and the command that builds the example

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
from `.moon/tasks/rust.yml`. Its key SHALL change
with the crate's sources and its tests outside `tests/end_to_end`, the
sources of each project it depends on, the workspace's `Cargo.toml`,
`Cargo.lock` and `rust-toolchain.toml`, and the root certificates' path
alone. No project's moon file SHALL list another project's paths for it
(a-test-tasks-key-changes-only-with-what-its-tests-read).

#### Scenario: A change to a binary test

- **WHEN** a file under `crates/timber-command/tests/end_to_end` changes, and nothing else
- **THEN** `command:test` replays from moon's cache, and `command:tools` runs

#### Scenario: A change to a seam

- **WHEN** a file under `crates/timber-seams/src` changes
- **THEN** the `test` task of each Rust project runs again

#### Scenario: A change to the shell alone

- **WHEN** `devenv.nix` changes, and neither the root certificates nor anything else does
- **THEN** each Rust project's `test` replays from moon's cache

#### Scenario: The bindings files

- **WHEN** a file under `nix/tests/files` changes, and nothing else
- **THEN** `command:test` runs again, and each other Rust project's `test` replays

### Requirement: The tests take their root certificates from the shell

`test`, `test-files` and `command:tools` SHALL give their tests the root
certificates that the shell names, in `SSL_CERT_FILE`, so that none needs
the computer's key store. The shell SHALL leave that variable as the
person has it.

#### Scenario: A key store that is shut

- **WHEN** `moon run command:test` runs where the computer's key store cannot be read
- **THEN** the tests that make the AWS SDK's client find the shell's root certificates, and pass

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
- **THEN** it lists `command:test`, `command:tools` and `verify:module` among the tasks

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

### Requirement: The format check leaves the checkout as it found it

`root:format` SHALL run the tree's formatters in a copy of the tracked
files, as they are on the disk, and SHALL change no file of the checkout.
Where a formatter would change a file, it SHALL print the change that it
wants, with the file's name, and fail
(`a-check-leaves-each-tracked-file-as-it-found-it`).

#### Scenario: A file that is laid out wrongly

- **WHEN** `root:format` runs over a tree with one tracked file that its formatter would change
- **THEN** it fails, prints the file's name and the lines that it wants, and the file on the disk is unchanged

#### Scenario: A change that is not staged

- **WHEN** `root:format` runs over a tree that holds a wrongly laid out file and, in another file, a well laid out change that is not staged
- **THEN** it fails and prints the first file's change alone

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
- **THEN** each crate's license, or one side of an OR in it, is on the list or is that crate's own exception, as `option-ext`'s MPL-2.0 is, and it passes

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

### Requirement: A license off the list passes for one named crate alone

An exception in `deny.toml` SHALL name one crate and the license that it may
have, with its reason beside it. A crate whose manifest names no license SHALL
pass only where `deny.toml` names the crate, its license and the file that the
license is read from
(`a-license-check-passes-a-license-off-its-list-only-for-a-dependency-it-names`).

#### Scenario: A crate whose license is in a file alone

- **WHEN** timber's build takes `livestore`, whose manifest names no license, and `deny.toml` names it with Apache-2.0 and its `LICENSE` file
- **THEN** `root:lint-cargo-deny` passes

### Requirement: Every gate requires the static layer, and main's each test layer and the archives

timber's `.config/sluice.toml` SHALL require `#check-static` and
`#check-openspec` of `bolt/*` and of `main`, and of `main` alone
`#check-unit`, `#check-subcutaneous`, `#check-contract`, `#check-e2e` and
each output's task, the contract and end-to-end layers until GitHub runs
them after each merge.
No gate SHALL require `nix:build`, `#check-timber` or a live check's tag,
which are run by hand. The tasks tagged `check-static` SHALL read
files alone and run no test (core.25).

#### Scenario: timber's policy

- **WHEN** timber's `.config/sluice.toml` is read
- **THEN** `[branches."bolt/*"]` requires `#check-static` and `#check-openspec` and nothing else, and `[branches.main]` requires `#check-static`, `#check-openspec`, `#check-unit`, `#check-subcutaneous`, `#check-contract` and `#check-e2e`, with `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux`, `cli:dist-aarch64-darwin`, `starts:dist-wasm` and `site:release` once those are on (off since 28 December 2026, until GitHub's jobs run again), and nothing else

#### Scenario: The static checks

- **WHEN** moon lists every project's tasks tagged `check-static`
- **THEN** they are `root:format`, `root:commits`, `root:lint-shellcheck`, `root:lint-actionlint`, `root:lint-biome`, `root:lint-cargo-deny`, `root:lint-structure`, `root:openspec`, `root:compile-server`, `root:marketplace`, `root:release`, `nix:lint`, `nix:typecheck`, `site:toolchain`, `site:build`, `plugin-boomdrive:policies`, `plugin-claude-code:skills`, `plugin-claude-code:validate`, `plugin-herdr:manifest`, and `lint` of `seams`, `verify`, `starts`, `core`, `fakes`, `conformance`, `command` and `cli`, and no test among them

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
